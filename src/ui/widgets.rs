use std::f32::consts::{FRAC_PI_2, TAU};

use egui::{Align2, CornerRadius, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use super::pal::*;
use super::{focus_ring, heading_font, medium_font, pal};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Primary,
    Secondary,
    Danger,
}

pub fn button(ui: &mut Ui, kind: Kind, label: &str, enabled: bool) -> Response {
    let p = pal(ui.ctx());
    let font = medium_font(FS_GOVDE);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, p.text);
    let size = vec2(galley.size().x + 2.0 * SP_4, DENETIM_YUKSEKLIGI);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let (fill, stroke, text) = match (kind, enabled) {
        (_, false) => (p.surface_2, p.line, p.text_disabled),
        (Kind::Primary, true) => (p.accent, p.accent, p.on_accent),
        (Kind::Danger, true) => (p.danger, p.danger, p.on_danger),
        (Kind::Secondary, true) => {
            let fill = if resp.is_pointer_button_down_on() {
                p.sel
            } else if resp.hovered() {
                p.hover
            } else {
                p.surface_2
            };
            (fill, p.line_strong, p.text)
        }
    };
    let r = CornerRadius::same(R_ORTA as u8);
    let shrink = if enabled && kind != Kind::Secondary && resp.is_pointer_button_down_on() { 1.0 } else { 0.0 };
    ui.painter().rect(rect.shrink(shrink), r, fill, Stroke::new(1.0, stroke), StrokeKind::Inside);
    ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, text);
    if resp.has_focus() {
        focus_ring(ui, rect);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    resp
}

fn check_box(ui: &Ui, rect: Rect, on: bool, enabled: bool) {
    let p = pal(ui.ctx());
    let r = CornerRadius::same(R_KUCUK as u8);
    if on {
        let fill = if enabled { p.accent } else { p.text_disabled };
        ui.painter().rect_filled(rect, r, fill);
        let c = rect.center();
        let tick = vec![pos2(c.x - 4.0, c.y), pos2(c.x - 1.0, c.y + 3.0), pos2(c.x + 4.5, c.y - 3.5)];
        ui.painter().add(Shape::line(tick, Stroke::new(2.0, p.on_accent)));
    } else {
        let edge = if enabled { p.line_strong } else { p.text_disabled };
        ui.painter().rect_stroke(rect, r, Stroke::new(1.5, edge), StrokeKind::Inside);
    }
}

/// A tweak line: box, title, one line of detail, the cvars it writes. The whole line toggles.
pub fn tweak_row(ui: &mut Ui, on: &mut bool, enabled: bool, title: &str, detail: &str, cvars: &str) -> Response {
    let p = pal(ui.ctx());
    let width = ui.available_width().min(720.0);
    let text_x = 18.0 + SP_3;
    let wrap = width - text_x;
    let painter = ui.painter();
    let title_color = if enabled { p.text } else { p.text_disabled };
    let weak_color = if enabled { p.text_weak } else { p.text_disabled };
    let g_title = painter.layout(title.to_owned(), medium_font(FS_GOVDE), title_color, wrap);
    let g_detail = painter.layout(detail.to_owned(), egui::FontId::proportional(FS_GOVDE), weak_color, wrap);
    let g_cvars = painter.layout(cvars.to_owned(), egui::FontId::monospace(FS_KUCUK), weak_color, wrap);
    let text_h = g_title.size().y + g_detail.size().y + g_cvars.size().y + 2.0;
    let height = text_h + 2.0 * SP_2;

    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), sense);
    if resp.clicked() {
        *on = !*on;
    }
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(R_KUCUK as u8), p.hover);
    }
    let box_rect = Rect::from_min_size(rect.min + vec2(0.0, SP_2 + 1.0), Vec2::splat(18.0));
    check_box(ui, box_rect, *on, enabled);

    let mut y = rect.top() + SP_2;
    let x = rect.left() + text_x;
    for g in [g_title, g_detail, g_cvars] {
        let h = g.size().y;
        ui.painter().galley(pos2(x, y), g, p.text);
        y += h + 1.0;
    }
    ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, p.line));
    if resp.has_focus() {
        focus_ring(ui, rect);
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, *on, title));
    resp
}

/// Game list row. Selection is fill plus a 2 px bar so it passes 3:1 without the fill.
pub fn game_row(ui: &mut Ui, selected: bool, name: &str, store: &str) -> Response {
    let p = pal(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), SATIR_YUKSEKLIGI), Sense::click());
    let fill = if selected {
        Some(p.sel)
    } else if resp.hovered() {
        Some(p.hover)
    } else {
        None
    };
    if let Some(fill) = fill {
        ui.painter().rect_filled(rect, CornerRadius::ZERO, fill);
    }
    if selected {
        let bar = Rect::from_min_max(pos2(rect.left(), rect.top() + 6.0), pos2(rect.left() + 2.0, rect.bottom() - 6.0));
        ui.painter().rect_filled(bar, CornerRadius::ZERO, p.accent_text);
    }
    let painter = ui.painter();
    let g_store = painter.layout_no_wrap(store.to_owned(), egui::FontId::proportional(FS_KUCUK), p.text_weak);
    let name_w = rect.width() - 2.0 * SP_4 - g_store.size().x - SP_2;
    let mut job = egui::text::LayoutJob::simple_singleline(name.to_owned(), egui::FontId::proportional(FS_GOVDE), p.text);
    job.wrap = egui::text::TextWrapping::truncate_at_width(name_w);
    let g_name = painter.layout_job(job);
    let truncated = g_name.elided;
    let cy = rect.center().y;
    painter.galley(pos2(rect.left() + SP_4, cy - g_name.size().y / 2.0), g_name, p.text);
    painter.galley(pos2(rect.right() - SP_4 - g_store.size().x, cy - g_store.size().y / 2.0), g_store, p.text_weak);
    if resp.has_focus() {
        focus_ring(ui, rect.shrink(2.0));
    }
    let resp = if truncated { resp.on_hover_text(name) } else { resp };
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, selected, name));
    resp
}

fn arc_points(center: Pos2, radius: f32, from: f32, to: f32) -> Vec<Pos2> {
    let steps = ((to - from).abs() / TAU * 96.0).ceil().max(2.0) as usize;
    (0..=steps)
        .map(|i| {
            let a = from + (to - from) * i as f32 / steps as f32;
            center + radius * Vec2::angled(a)
        })
        .collect()
}

/// The seal ring: how many tweaks are written to Engine.ini. The filled arc eases in on change.
pub fn seal_ring(ui: &mut Ui, active: usize, total: usize) -> Response {
    let p = pal(ui.ctx());
    let size = 56.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let target = if total == 0 { 0.0 } else { active as f32 / total as f32 };
    let frac = ui.ctx().animate_value_with_time(resp.id.with("seal"), target, DUR_ORTA);
    let c = rect.center();
    let painter = ui.painter();

    let dashes = 36;
    for i in 0..dashes {
        let a = i as f32 / dashes as f32 * TAU;
        let pts = arc_points(c, 24.0, a, a + TAU / dashes as f32 * 0.4);
        painter.add(Shape::line(pts, Stroke::new(1.0, p.line_strong)));
    }
    painter.circle_stroke(c, 17.0, Stroke::new(1.0, p.line));
    if frac > 0.001 {
        let start = -FRAC_PI_2;
        painter.add(Shape::line(arc_points(c, 24.0, start, start + frac * TAU), Stroke::new(3.0, p.accent)));
    }
    painter.text(c + vec2(0.0, 1.0), Align2::CENTER_CENTER, format!("{active}/{total}"), heading_font(FS_ALT_BASLIK), p.text);
    resp.on_hover_text(format!("{active} of {total} tweaks written to Engine.ini"))
}
