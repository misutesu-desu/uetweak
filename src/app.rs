use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::{Frame, Margin, RichText, ThemePreference};

use crate::games::{self, Game, Store};
use crate::tweaks::{self, Group, TWEAKS};
use crate::ui::pal::*;
use crate::ui::widgets::{self, Kind};
use crate::ui::{self, heading_font};
use crate::ini;

struct Entry {
    game: Game,
    config: Option<PathBuf>,
    applied: BTreeSet<&'static str>,
    pending: BTreeSet<&'static str>,
    read_error: Option<String>,
}

impl Entry {
    fn load(game: Game) -> Self {
        let mut e = Entry { game, config: None, applied: BTreeSet::new(), pending: BTreeSet::new(), read_error: None };
        e.reload();
        e
    }

    fn reload(&mut self) {
        self.config = games::config_dir(&self.game);
        self.read_error = None;
        self.applied.clear();
        if let Some(dir) = &self.config {
            match games::read_engine_ini(dir) {
                Ok(text) => self.applied = tweaks::detect(&ini::applied(&text)).into_iter().collect(),
                Err(e) => self.read_error = Some(format!("Could not read Engine.ini: {e}")),
            }
        }
        self.pending = self.applied.clone();
    }
}

enum Status {
    Ok(String, Instant),
    Err(String),
}

pub struct App {
    entries: Vec<Entry>,
    selected: usize,
    status: Option<Status>,
    confirm_revert: bool,
}

fn folders_file() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("UETweak").join("folders.txt"))
}

fn saved_folders() -> Vec<PathBuf> {
    let Some(path) = folders_file() else { return Vec::new() };
    fs::read_to_string(path)
        .map(|s| s.lines().filter(|l| !l.trim().is_empty()).map(PathBuf::from).collect())
        .unwrap_or_default()
}

fn save_folder(dir: &Path) -> std::io::Result<()> {
    let Some(path) = folders_file() else { return Ok(()) };
    let mut list = saved_folders();
    if !list.iter().any(|d| d == dir) {
        list.push(dir.to_path_buf());
    }
    fs::create_dir_all(path.parent().expect("folders file has a parent"))?;
    let text: String = list.iter().map(|d| format!("{}\n", d.display())).collect();
    fs::write(path, text)
}

fn store_label(store: Store) -> &'static str {
    match store {
        Store::Steam => "Steam",
        Store::Epic => "Epic",
        Store::Manual => "Folder",
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        ui::install(&cc.egui_ctx);
        let mut found = games::scan_all();
        for dir in saved_folders() {
            if let Some(g) = games::manual_game(&dir)
                && !found.iter().any(|f| f.install_dir == g.install_dir) {
                    found.push(g);
                }
        }
        App { entries: found.into_iter().map(Entry::load).collect(), selected: 0, status: None, confirm_revert: false }
    }

    fn add_folder(&mut self) {
        let Some(dir) = rfd::FileDialog::new().set_title("Pick the game's install folder").pick_folder() else { return };
        if let Some(i) = self.entries.iter().position(|e| e.game.install_dir == dir) {
            self.selected = i;
            return;
        }
        match games::manual_game(&dir) {
            Some(game) => {
                if let Err(e) = save_folder(&dir) {
                    self.status = Some(Status::Err(format!("Added, but could not remember the folder: {e}")));
                }
                self.entries.push(Entry::load(game));
                self.selected = self.entries.len() - 1;
            }
            None => {
                self.status = Some(Status::Err(
                    "No Unreal Engine game here. Pick the folder that holds the game's .exe.".into(),
                ))
            }
        }
    }

    fn write(&mut self, ids: &BTreeSet<&'static str>) {
        let Some(entry) = self.entries.get_mut(self.selected) else { return };
        let Some(dir) = entry.config.clone() else { return };
        let ids: Vec<&str> = ids.iter().copied().collect();
        let result = games::write_engine_ini(&dir, &tweaks::cvars_for(&ids));
        entry.reload();
        self.status = Some(match result {
            Ok(()) if ids.is_empty() => Status::Ok("Removed all UETweak lines from Engine.ini.".into(), Instant::now()),
            Ok(()) => Status::Ok(format!("Wrote {} tweaks to Engine.ini. Start the game to see them.", ids.len()), Instant::now()),
            Err(e) => Status::Err(format!("Could not write Engine.ini: {e}")),
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let p = ui::pal(ui.ctx());
        let (bar, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), UST_CUBUK), egui::Sense::hover());
        ui.painter().text(
            bar.left_center() + egui::vec2(SP_4, 0.0),
            egui::Align2::LEFT_CENTER,
            "UETweak",
            heading_font(FS_ALT_BASLIK),
            p.text,
        );
        ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, egui::Stroke::new(1.0, p.line));
        ui.add_space(SP_2);

        egui::Panel::bottom("sidebar_footer")
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().inner_margin(Margin { left: SP_4 as i8, right: SP_4 as i8, top: SP_2 as i8, bottom: SP_4 as i8 }))
            .show(ui, |ui| {
                if widgets::button(ui, Kind::Secondary, "Add game folder…", true).clicked() {
                    self.add_folder();
                }
                let pref = ui.ctx().options(|o| o.theme_preference);
                let (label, next) = match pref {
                    ThemePreference::System => ("Theme: system", ThemePreference::Dark),
                    ThemePreference::Dark => ("Theme: dark", ThemePreference::Light),
                    ThemePreference::Light => ("Theme: light", ThemePreference::System),
                };
                if widgets::button(ui, Kind::Secondary, label, true).clicked() {
                    ui.ctx().set_theme(next);
                }
            });

        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if self.entries.is_empty() {
                ui.add_space(SP_2);
                Frame::new().inner_margin(Margin::symmetric(SP_4 as i8, 0)).show(ui, |ui| {
                    ui.label(RichText::new("No Unreal Engine games found in your Steam or Epic libraries.").color(p.text_weak));
                });
            }
            for i in 0..self.entries.len() {
                let g = &self.entries[i].game;
                if widgets::game_row(ui, i == self.selected, &g.name, store_label(g.store)).clicked() {
                    self.selected = i;
                    self.confirm_revert = false;
                }
            }
        });
    }

    fn footer(&mut self, ui: &mut egui::Ui) {
        let p = ui::pal(ui.ctx());
        let Some(entry) = self.entries.get(self.selected) else { return };
        let can_write = entry.config.is_some() && entry.read_error.is_none();
        let dirty = entry.pending != entry.applied;
        let pending = entry.pending.clone();
        let has_applied = !entry.applied.is_empty();

        ui.horizontal_centered(|ui| {
            if self.confirm_revert {
                ui.label("Remove every UETweak line from this game's Engine.ini?");
                if widgets::button(ui, Kind::Danger, "Remove", true).clicked() {
                    self.confirm_revert = false;
                    self.write(&BTreeSet::new());
                }
                if widgets::button(ui, Kind::Secondary, "Cancel", true).clicked() {
                    self.confirm_revert = false;
                }
                return;
            }
            if widgets::button(ui, Kind::Primary, "Apply", can_write && dirty).clicked() {
                self.write(&pending);
            }
            if widgets::button(ui, Kind::Secondary, "Revert all", can_write && has_applied).clicked() {
                self.confirm_revert = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (text, color) = match &self.status {
                    Some(Status::Err(m)) => (m.as_str(), p.danger_text),
                    Some(Status::Ok(m, at)) if at.elapsed() < Duration::from_secs(5) => {
                        ui.ctx().request_repaint_after(Duration::from_millis(500));
                        (m.as_str(), p.ok_text)
                    }
                    _ if dirty => ("Close the game before applying.", p.text_weak),
                    _ => ("", p.text_weak),
                };
                ui.label(RichText::new(text).color(color).size(FS_KUCUK));
            });
        });
    }

    fn details(&mut self, ui: &mut egui::Ui) {
        let p = ui::pal(ui.ctx());
        let Some(entry) = self.entries.get_mut(self.selected) else {
            ui.add_space(SP_6);
            ui.label(RichText::new("Add a game folder to start.").color(p.text_weak));
            return;
        };

        let mut recheck = false;
        let mut open_error = None;
        Frame::new().inner_margin(Margin { left: SP_6 as i8, right: SP_6 as i8, top: SP_5 as i8, bottom: SP_4 as i8 }).show(ui, |ui| {
            ui.horizontal(|ui| {
                let ring_w = 56.0 + SP_5;
                ui.allocate_ui(egui::vec2(ui.available_width() - ring_w, 80.0), |ui| {
                    ui.vertical(|ui| {
                        ui.set_min_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = SP_1;
                        ui.label(RichText::new(&entry.game.name).font(heading_font(FS_BASLIK)).color(p.text));
                        match &entry.config {
                            Some(dir) => {
                                let path = dir.join("Engine.ini");
                                let resp = ui.add(
                                    egui::Label::new(RichText::new(path.display().to_string()).monospace().color(p.text_weak))
                                        .sense(egui::Sense::click()),
                                );
                                if resp.on_hover_text("Open this folder").clicked()
                                    && let Err(e) = std::process::Command::new("explorer").arg(dir).spawn() {
                                        open_error = Some(format!("Could not open the folder: {e}"));
                                    }
                                let (msg, color) = match (&entry.read_error, entry.applied.len()) {
                                    (Some(e), _) => (e.clone(), p.danger_text),
                                    (None, 0) => ("Nothing written yet.".to_owned(), p.text_weak),
                                    (None, n) => (format!("{n} tweaks active."), p.ok_text),
                                };
                                ui.label(RichText::new(msg).color(color).size(FS_KUCUK));
                            }
                            None => {
                                ui.label(
                                    RichText::new("Run the game once so it creates its config folder, then check again.")
                                        .color(p.warn_text),
                                );
                                if widgets::button(ui, Kind::Secondary, "Check again", true).clicked() {
                                    recheck = true;
                                }
                            }
                        }
                    });
                });
                widgets::seal_ring(ui, entry.applied.len(), TWEAKS.len());
            });
        });
        if recheck {
            entry.reload();
        }
        if let Some(e) = open_error {
            self.status = Some(Status::Err(e));
        }
        let Some(entry) = self.entries.get_mut(self.selected) else { return };
        let line_y = ui.cursor().top();
        ui.painter().hline(ui.max_rect().x_range(), line_y, egui::Stroke::new(1.0, p.line));

        let enabled = entry.config.is_some() && entry.read_error.is_none();
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            Frame::new().inner_margin(Margin { left: SP_6 as i8, right: SP_6 as i8, top: SP_2 as i8, bottom: SP_5 as i8 }).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for group in Group::ALL {
                    ui.add_space(SP_5);
                    ui.label(RichText::new(group.title()).font(heading_font(FS_ALT_BASLIK)).color(p.text));
                    ui.add_space(SP_2);
                    for t in TWEAKS.iter().filter(|t| t.group == group) {
                        let mut on = entry.pending.contains(t.id);
                        let cvars = t.cvars.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("  ·  ");
                        widgets::tweak_row(ui, &mut on, enabled, t.title, t.detail, &cvars);
                        if on != entry.pending.contains(t.id) {
                            if on {
                                entry.pending.insert(t.id);
                            } else {
                                entry.pending.remove(t.id);
                            }
                        }
                    }
                }
            });
        });
    }
}

impl App {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let p = ui::pal(ui.ctx());
        egui::Panel::left("games")
            .exact_size(260.0)
            .resizable(false)
            .frame(Frame::new().fill(p.surface))
            .show(ui, |ui| self.sidebar(ui));
        egui::Panel::bottom("footer")
            .exact_size(DENETIM_YUKSEKLIGI + 2.0 * SP_3)
            .resizable(false)
            .frame(Frame::new().fill(p.surface).inner_margin(Margin::symmetric(SP_6 as i8, SP_3 as i8)))
            .show(ui, |ui| self.footer(ui));
        egui::CentralPanel::default().frame(Frame::new().fill(p.bg)).show(ui, |ui| self.details(ui));
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

#[cfg(test)]
mod shots {
    // Renders the main window offscreen to PNG files, no window is opened.
    // cargo test shots -- --ignored, with UETWEAK_SHOT_DIR set to the output folder.
    use super::*;
    use egui_kittest::Harness;

    fn game(name: &str, store: Store) -> Game {
        Game {
            name: name.into(),
            store,
            install_dir: PathBuf::from(format!("C:/Games/{name}")),
            project: name.replace(' ', "_"),
            exe: PathBuf::new(),
        }
    }

    // Nothing is read from this path, it only has to look like a player's config folder.
    const SAMPLE_CONFIG: &str = r"C:\Users\Player\AppData\Local\PUKEY_GODDESS_SHOT_TRICK\Saved\Config\Windows";

    fn sample() -> App {
        let mut ready = Entry {
            game: game("PUKEY GODDESS SHOT TRICK", Store::Steam),
            config: Some(PathBuf::from(SAMPLE_CONFIG)),
            applied: ["film_grain", "chromatic_aberration", "motion_blur", "pso_cache"].into(),
            pending: BTreeSet::new(),
            read_error: None,
        };
        ready.pending = ready.applied.clone();
        ready.pending.insert("vignette");
        let fresh = Entry {
            game: game("KANNAGI USAGI", Store::Steam),
            config: None,
            applied: BTreeSet::new(),
            pending: BTreeSet::new(),
            read_error: None,
        };
        let long = Entry {
            game: game("A game added by folder, with a name too long for the list", Store::Manual),
            config: None,
            applied: BTreeSet::new(),
            pending: BTreeSet::new(),
            read_error: None,
        };
        App { entries: vec![fresh, ready, long], selected: 1, status: None, confirm_revert: false }
    }

    fn shoot(app: App, theme: egui::Theme, name: &str) {
        let Ok(out) = std::env::var("UETWEAK_SHOT_DIR") else { return };
        let mut harness = Harness::builder()
            .with_size(egui::vec2(980.0, 660.0))
            .with_theme(theme)
            .with_context_setup(ui::install)
            .wgpu()
            .build_ui_state(|ui, app: &mut App| app.show(ui), app);
        harness.run_steps(4);
        let img = harness.render().expect("offscreen render");
        img.save(Path::new(&out).join(format!("{name}.png"))).expect("save png");
    }

    #[test]
    #[ignore]
    fn main_window() {
        shoot(sample(), egui::Theme::Dark, "main-dark");
        shoot(sample(), egui::Theme::Light, "main-light");
        let mut empty_cfg = sample();
        empty_cfg.selected = 0;
        shoot(empty_cfg, egui::Theme::Dark, "not-run-yet-dark");
        let mut confirm = sample();
        confirm.confirm_revert = true;
        shoot(confirm, egui::Theme::Dark, "confirm-revert-dark");
    }
}
