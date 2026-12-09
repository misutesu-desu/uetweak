pub mod pal;
pub mod widgets;

use std::sync::Arc;

use egui::{CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Theme};

use pal::{Pal, DARK, LIGHT};

pub const FAMILY_HEADING: &str = "heading";
pub const FAMILY_MEDIUM: &str = "medium";

pub fn heading_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_HEADING.into()))
}

pub fn medium_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_MEDIUM.into()))
}

pub fn pal(ctx: &egui::Context) -> &'static Pal {
    match ctx.theme() {
        Theme::Dark => &DARK,
        Theme::Light => &LIGHT,
    }
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let files: [(&str, &'static [u8]); 4] = [
        (pal::FONT_GOVDE, include_bytes!("../../assets/fonts/ibm-plex/IBMPlexSans-Regular.ttf")),
        (FAMILY_MEDIUM, include_bytes!("../../assets/fonts/ibm-plex/IBMPlexSans-Medium.ttf")),
        (pal::FONT_BASLIK, include_bytes!("../../assets/fonts/chakra-petch/ChakraPetch-SemiBold.ttf")),
        (pal::FONT_MONO, include_bytes!("../../assets/fonts/ibm-plex/IBMPlexMono-Regular.ttf")),
    ];
    for (name, bytes) in files {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    // egui's bundled fonts stay as fallback for glyphs the identity fonts lack.
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    let family = |first: &str| std::iter::once(first.to_owned()).chain(fallback.iter().cloned()).collect::<Vec<_>>();
    fonts.families.insert(FontFamily::Proportional, family(pal::FONT_GOVDE));
    fonts.families.insert(FontFamily::Monospace, family(pal::FONT_MONO));
    fonts.families.insert(FontFamily::Name(FAMILY_MEDIUM.into()), family(FAMILY_MEDIUM));
    fonts.families.insert(FontFamily::Name(FAMILY_HEADING.into()), family(pal::FONT_BASLIK));
    ctx.set_fonts(fonts);

    ctx.style_mut_of(Theme::Dark, |s| style(s, &DARK));
    ctx.style_mut_of(Theme::Light, |s| style(s, &LIGHT));
}

fn style(s: &mut egui::Style, p: &Pal) {
    use pal::*;

    s.text_styles = [
        (TextStyle::Small, FontId::proportional(FS_KUCUK)),
        (TextStyle::Body, FontId::proportional(FS_GOVDE)),
        (TextStyle::Button, medium_font(FS_GOVDE)),
        (TextStyle::Monospace, FontId::monospace(FS_KUCUK)),
        (TextStyle::Heading, heading_font(FS_BASLIK)),
    ]
    .into();
    s.animation_time = 0.0;
    s.scroll_animation = egui::style::ScrollAnimation::none();
    s.spacing.item_spacing = egui::vec2(SP_2, SP_2);
    s.spacing.button_padding = egui::vec2(SP_4, SP_1);
    s.spacing.interact_size.y = DENETIM_YUKSEKLIGI;

    let v = &mut s.visuals;
    v.dark_mode = p.bg.r() < 128;
    v.override_text_color = None;
    v.panel_fill = p.surface;
    v.window_fill = p.surface_2;
    v.extreme_bg_color = p.surface_2;
    v.faint_bg_color = p.hover;
    v.window_stroke = Stroke::new(1.0, p.line);
    v.window_shadow = egui::Shadow::NONE;
    v.popup_shadow = egui::Shadow::NONE;
    v.window_corner_radius = CornerRadius::same(R_BUYUK as u8);
    v.menu_corner_radius = CornerRadius::same(R_BUYUK as u8);
    v.hyperlink_color = p.accent_text;
    v.error_fg_color = p.danger_text;
    v.warn_fg_color = p.warn_text;
    v.selection.bg_fill = p.sel;
    v.selection.stroke = Stroke::new(1.0, p.accent_text);

    let r = CornerRadius::same(R_ORTA as u8);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.surface;
    w.noninteractive.weak_bg_fill = p.surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.noninteractive.corner_radius = r;
    for (wv, fill) in [(&mut w.inactive, p.surface_2), (&mut w.hovered, p.hover), (&mut w.active, p.sel), (&mut w.open, p.sel)] {
        wv.bg_fill = fill;
        wv.weak_bg_fill = fill;
        wv.bg_stroke = Stroke::new(1.0, p.line_strong);
        wv.fg_stroke = Stroke::new(1.0, p.text);
        wv.corner_radius = r;
        wv.expansion = 0.0;
    }
}

pub fn focus_ring(ui: &egui::Ui, rect: egui::Rect) {
    let p = pal(ui.ctx());
    ui.painter().rect_stroke(
        rect.expand(2.0),
        CornerRadius::same(pal::R_ORTA as u8),
        Stroke::new(2.0, p.focus),
        egui::StrokeKind::Outside,
    );
}
