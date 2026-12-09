#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod games;
mod ini;
mod tweaks;
mod ui;
mod vdf;

fn main() -> eframe::Result {
    if std::env::args().any(|a| a == "--scan") {
        for game in games::scan_all() {
            let config = games::config_dir(&game);
            println!(
                "{} [{:?}] project={} config={}",
                game.name,
                game.store,
                game.project,
                config.map_or("not created yet".into(), |p| p.display().to_string())
            );
        }
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("UETweak")
            .with_inner_size([980.0, 660.0])
            .with_min_inner_size([760.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native("UETweak", options, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}
