// UETweak tasarım kimliği, sürüm 1. kimlik.json'dan üretildi.
// Elle düzenleme: kimlik.json'u değiştir, kimlik.py uret ile yeniden üret.
#![allow(dead_code)]
use egui::Color32;

#[derive(Clone, Copy, Debug)]
pub struct Pal {
    pub bg: Color32,
    pub surface: Color32,
    pub surface_2: Color32,
    pub hover: Color32,
    pub sel: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub text: Color32,
    pub text_weak: Color32,
    pub text_disabled: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub accent_text: Color32,
    pub focus: Color32,
    pub danger: Color32,
    pub on_danger: Color32,
    pub danger_text: Color32,
    pub ok_text: Color32,
    pub warn_text: Color32,
}

pub const DARK: Pal = Pal {
    bg: Color32::from_rgb(0x12, 0x13, 0x15),
    surface: Color32::from_rgb(0x18, 0x19, 0x1C),
    surface_2: Color32::from_rgb(0x21, 0x22, 0x26),
    hover: Color32::from_rgb(0x26, 0x28, 0x2C),
    sel: Color32::from_rgb(0x2E, 0x28, 0x26),
    line: Color32::from_rgb(0x2A, 0x2C, 0x30),
    line_strong: Color32::from_rgb(0x80, 0x83, 0x8A),
    text: Color32::from_rgb(0xEB, 0xE7, 0xE2),
    text_weak: Color32::from_rgb(0xAA, 0xA9, 0xA8),
    text_disabled: Color32::from_rgb(0x5D, 0x5F, 0x63),
    accent: Color32::from_rgb(0xFF, 0x6A, 0x2B),
    on_accent: Color32::from_rgb(0x1A, 0x0D, 0x07),
    accent_text: Color32::from_rgb(0xFF, 0x8A, 0x55),
    focus: Color32::from_rgb(0xFF, 0xB0, 0x8A),
    danger: Color32::from_rgb(0xC2, 0x30, 0x1F),
    on_danger: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    danger_text: Color32::from_rgb(0xFF, 0x8F, 0x86),
    ok_text: Color32::from_rgb(0x8F, 0xD3, 0xA4),
    warn_text: Color32::from_rgb(0xF0, 0xC0, 0x60),
};

pub const LIGHT: Pal = Pal {
    bg: Color32::from_rgb(0xEE, 0xEE, 0xF0),
    surface: Color32::from_rgb(0xF7, 0xF7, 0xF8),
    surface_2: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    hover: Color32::from_rgb(0xE6, 0xE6, 0xE9),
    sel: Color32::from_rgb(0xF7, 0xE3, 0xDA),
    line: Color32::from_rgb(0xDE, 0xDE, 0xE2),
    line_strong: Color32::from_rgb(0x75, 0x77, 0x7D),
    text: Color32::from_rgb(0x18, 0x19, 0x1C),
    text_weak: Color32::from_rgb(0x4F, 0x51, 0x57),
    text_disabled: Color32::from_rgb(0xA0, 0xA2, 0xA8),
    accent: Color32::from_rgb(0xC8, 0x40, 0x1A),
    on_accent: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    accent_text: Color32::from_rgb(0xB0, 0x38, 0x12),
    focus: Color32::from_rgb(0x18, 0x19, 0x1C),
    danger: Color32::from_rgb(0xB3, 0x26, 0x1E),
    on_danger: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    danger_text: Color32::from_rgb(0xA1, 0x22, 0x1B),
    ok_text: Color32::from_rgb(0x1E, 0x6B, 0x34),
    warn_text: Color32::from_rgb(0x7A, 0x52, 0x00),
};

pub const FS_KUCUK: f32 = 12.0;
pub const FS_GOVDE: f32 = 13.0;
pub const FS_ALT_BASLIK: f32 = 15.0;
pub const FS_BASLIK: f32 = 19.0;
pub const FS_BUYUK: f32 = 26.0;
pub const SP_1: f32 = 4.0;
pub const SP_2: f32 = 8.0;
pub const SP_3: f32 = 12.0;
pub const SP_4: f32 = 16.0;
pub const SP_5: f32 = 24.0;
pub const SP_6: f32 = 32.0;
pub const SP_7: f32 = 48.0;
pub const R_KUCUK: f32 = 2.0;
pub const R_ORTA: f32 = 2.0;
pub const R_BUYUK: f32 = 4.0;
pub const DUR_KISA: f32 = 0.1;
pub const DUR_ORTA: f32 = 0.16;
pub const SATIR_YUKSEKLIGI: f32 = 28.0;
pub const DENETIM_YUKSEKLIGI: f32 = 28.0;
pub const UST_CUBUK: f32 = 36.0;
pub const FONT_GOVDE: &str = "IBM Plex Sans";
pub const FONT_BASLIK: &str = "Chakra Petch";
pub const FONT_MONO: &str = "IBM Plex Mono";
