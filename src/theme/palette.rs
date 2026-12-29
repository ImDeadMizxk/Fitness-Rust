use super::typography::{font_bold, font_reg, snap_font_pt};
use crate::models::{AjustesApp, ModoFondo, TemaAcento};
use eframe::egui::{self, Color32, Rounding, Stroke, TextStyle};

#[inline]
fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    let t = t.clamp(0.0, 1.0);
    (a as f32 + (b as f32 - a as f32) * t).round() as u8
}

#[inline]
pub(crate) fn lerp_col(a: Color32, b: Color32, t: f32) -> Color32 {
    Color32::from_rgb(
        lerp_u8(a.r(), b.r(), t),
        lerp_u8(a.g(), b.g(), t),
        lerp_u8(a.b(), b.b(), t),
    )
}

pub(crate) fn contrast_on(c: Color32) -> Color32 {
    let lum = 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
    if lum > 152.0 {
        Color32::from_rgb(20, 22, 27)
    } else {
        Color32::from_rgb(248, 250, 255)
    }
}

pub fn accent_swatch(tema: TemaAcento, claro: bool) -> Color32 {
    match (tema, claro) {
        (TemaAcento::DuraznoCalido, false) => Color32::from_rgb(240, 166, 125),
        (TemaAcento::DuraznoCalido, true) => Color32::from_rgb(204, 108, 62),

        (TemaAcento::TitanioHielo, false) => Color32::from_rgb(126, 189, 245),
        (TemaAcento::TitanioHielo, true) => Color32::from_rgb(30, 102, 182),

        (TemaAcento::ZafiroProfundo, false) => Color32::from_rgb(76, 148, 248),
        (TemaAcento::ZafiroProfundo, true) => Color32::from_rgb(24, 88, 204),

        (TemaAcento::PlatinoPuro, false) => Color32::from_rgb(214, 220, 230),
        (TemaAcento::PlatinoPuro, true) => Color32::from_rgb(62, 74, 94),

        (TemaAcento::VioletaPrisma, false) => Color32::from_rgb(164, 128, 250),
        (TemaAcento::VioletaPrisma, true) => Color32::from_rgb(102, 58, 198),

        (TemaAcento::EsmeraldaCristal, false) => Color32::from_rgb(72, 204, 148),
        (TemaAcento::EsmeraldaCristal, true) => Color32::from_rgb(18, 132, 92),

        (TemaAcento::AmbarDorado, false) => Color32::from_rgb(236, 174, 82),
        (TemaAcento::AmbarDorado, true) => Color32::from_rgb(176, 106, 16),

        (TemaAcento::RubiCristal, false) => Color32::from_rgb(232, 98, 120),
        (TemaAcento::RubiCristal, true) => Color32::from_rgb(178, 42, 68),

        (TemaAcento::CoralVivo, false) => Color32::from_rgb(245, 126, 104),
        (TemaAcento::CoralVivo, true) => Color32::from_rgb(196, 68, 46),

        (TemaAcento::MentaFresca, false) => Color32::from_rgb(94, 216, 186),
        (TemaAcento::MentaFresca, true) => Color32::from_rgb(16, 138, 114),

        (TemaAcento::CobaltoElectrico, false) => Color32::from_rgb(96, 136, 255),
        (TemaAcento::CobaltoElectrico, true) => Color32::from_rgb(40, 74, 214),

        (TemaAcento::RosaCuarzo, false) => Color32::from_rgb(236, 134, 176),
        (TemaAcento::RosaCuarzo, true) => Color32::from_rgb(178, 56, 108),

        (TemaAcento::OroChampan, false) => Color32::from_rgb(222, 192, 116),
        (TemaAcento::OroChampan, true) => Color32::from_rgb(150, 118, 28),

        (TemaAcento::CianGlaciar, false) => Color32::from_rgb(72, 208, 228),
        (TemaAcento::CianGlaciar, true) => Color32::from_rgb(12, 128, 148),

        (TemaAcento::LimaNeo, false) => Color32::from_rgb(156, 218, 92),
        (TemaAcento::LimaNeo, true) => Color32::from_rgb(82, 140, 20),
    }
}

pub fn fondo_swatch(modo: ModoFondo) -> (Color32, Color32, Color32) {
    match modo {
        ModoFondo::GlassOscure => (
            Color32::from_rgb(30, 32, 37),
            Color32::from_rgb(44, 47, 55),
            Color32::from_rgb(66, 70, 80),
        ),
        ModoFondo::Obsidiana => (
            Color32::from_rgb(13, 15, 20),
            Color32::from_rgb(24, 28, 36),
            Color32::from_rgb(48, 55, 70),
        ),
        ModoFondo::NegroOled => (
            Color32::from_rgb(0, 0, 0),
            Color32::from_rgb(19, 21, 26),
            Color32::from_rgb(46, 50, 60),
        ),
        ModoFondo::BlancoCristal => (
            Color32::from_rgb(241, 243, 247),
            Color32::from_rgb(255, 255, 255),
            Color32::from_rgb(212, 218, 229),
        ),
        ModoFondo::ArenaPerla => (
            Color32::from_rgb(239, 232, 220),
            Color32::from_rgb(252, 248, 241),
            Color32::from_rgb(214, 202, 184),
        ),
        ModoFondo::Grafito => (
            Color32::from_rgb(24, 27, 32),
            Color32::from_rgb(38, 42, 50),
            Color32::from_rgb(66, 73, 86),
        ),
        ModoFondo::ZafiroNocturno => (
            Color32::from_rgb(10, 18, 32),
            Color32::from_rgb(19, 31, 52),
            Color32::from_rgb(42, 62, 98),
        ),
        ModoFondo::EsmeraldaNocturno => (
            Color32::from_rgb(10, 21, 18),
            Color32::from_rgb(18, 36, 31),
            Color32::from_rgb(40, 70, 60),
        ),
        ModoFondo::AmatistaNocturna => (
            Color32::from_rgb(20, 14, 29),
            Color32::from_rgb(33, 24, 48),
            Color32::from_rgb(66, 48, 92),
        ),
        ModoFondo::CarmesiNocturno => (
            Color32::from_rgb(27, 13, 18),
            Color32::from_rgb(44, 22, 30),
            Color32::from_rgb(84, 42, 56),
        ),
        ModoFondo::OceanoProfundo => (
            Color32::from_rgb(9, 21, 27),
            Color32::from_rgb(17, 35, 44),
            Color32::from_rgb(39, 69, 84),
        ),
        ModoFondo::CremaSuave => (
            Color32::from_rgb(245, 241, 232),
            Color32::from_rgb(255, 253, 248),
            Color32::from_rgb(222, 213, 196),
        ),
        ModoFondo::PizarraFria => (
            Color32::from_rgb(19, 25, 34),
            Color32::from_rgb(31, 39, 52),
            Color32::from_rgb(56, 70, 90),
        ),
    }
}

pub const AVATAR_TONES_COUNT: usize = 16;

pub fn avatar_tone(idx: usize, claro: bool) -> (Color32, Color32, Color32) {
    if claro {
        const TONES: [(Color32, Color32, Color32); AVATAR_TONES_COUNT] = [
            (Color32::from_rgb(204, 108, 62), Color32::from_rgb(248, 230, 218), Color32::from_rgb(112, 52, 22)),
            (Color32::from_rgb(36, 104, 180), Color32::from_rgb(220, 234, 248), Color32::from_rgb(20, 52, 92)),
            (Color32::from_rgb(96, 68, 180), Color32::from_rgb(232, 226, 248), Color32::from_rgb(52, 34, 108)),
            (Color32::from_rgb(22, 132, 96), Color32::from_rgb(218, 242, 234), Color32::from_rgb(14, 74, 54)),
            (Color32::from_rgb(76, 88, 108), Color32::from_rgb(226, 232, 240), Color32::from_rgb(34, 42, 56)),
            (Color32::from_rgb(176, 48, 76), Color32::from_rgb(248, 224, 230), Color32::from_rgb(104, 26, 46)),
            (Color32::from_rgb(16, 128, 148), Color32::from_rgb(216, 240, 245), Color32::from_rgb(12, 72, 86)),
            (Color32::from_rgb(172, 118, 32), Color32::from_rgb(248, 236, 214), Color32::from_rgb(96, 62, 14)),
            // 8 nuevos tonos de aro
            (Color32::from_rgb(198, 66, 44), Color32::from_rgb(248, 228, 224), Color32::from_rgb(112, 32, 18)),
            (Color32::from_rgb(178, 56, 126), Color32::from_rgb(248, 224, 238), Color32::from_rgb(102, 24, 68)),
            (Color32::from_rgb(48, 76, 206), Color32::from_rgb(224, 230, 250), Color32::from_rgb(22, 40, 120)),
            (Color32::from_rgb(14, 140, 122), Color32::from_rgb(216, 244, 238), Color32::from_rgb(10, 76, 66)),
            (Color32::from_rgb(86, 148, 24), Color32::from_rgb(230, 244, 216), Color32::from_rgb(46, 84, 12)),
            (Color32::from_rgb(148, 116, 26), Color32::from_rgb(246, 240, 218), Color32::from_rgb(84, 64, 12)),
            (Color32::from_rgb(124, 58, 178), Color32::from_rgb(238, 224, 248), Color32::from_rgb(66, 28, 102)),
            (Color32::from_rgb(46, 52, 64), Color32::from_rgb(228, 232, 238), Color32::from_rgb(22, 26, 34)),
        ];
        TONES[idx % TONES.len()]
    } else {
        const TONES: [(Color32, Color32, Color32); AVATAR_TONES_COUNT] = [
            (Color32::from_rgb(240, 166, 125), Color32::from_rgb(52, 42, 38), Color32::from_rgb(252, 242, 236)),
            (Color32::from_rgb(126, 189, 245), Color32::from_rgb(32, 42, 56), Color32::from_rgb(236, 244, 252)),
            (Color32::from_rgb(174, 142, 246), Color32::from_rgb(40, 34, 56), Color32::from_rgb(240, 236, 252)),
            (Color32::from_rgb(84, 202, 154), Color32::from_rgb(26, 44, 38), Color32::from_rgb(232, 248, 242)),
            (Color32::from_rgb(200, 208, 222), Color32::from_rgb(44, 48, 56), Color32::from_rgb(242, 244, 248)),
            (Color32::from_rgb(234, 110, 132), Color32::from_rgb(52, 30, 36), Color32::from_rgb(250, 236, 240)),
            (Color32::from_rgb(86, 204, 224), Color32::from_rgb(26, 44, 50), Color32::from_rgb(232, 248, 252)),
            (Color32::from_rgb(234, 188, 102), Color32::from_rgb(50, 42, 28), Color32::from_rgb(250, 244, 232)),
            // 8 nuevos tonos de aro
            (Color32::from_rgb(246, 122, 98), Color32::from_rgb(54, 34, 30), Color32::from_rgb(252, 238, 234)),
            (Color32::from_rgb(240, 134, 186), Color32::from_rgb(52, 32, 44), Color32::from_rgb(252, 236, 246)),
            (Color32::from_rgb(104, 142, 255), Color32::from_rgb(30, 36, 58), Color32::from_rgb(236, 240, 254)),
            (Color32::from_rgb(92, 218, 192), Color32::from_rgb(24, 46, 42), Color32::from_rgb(232, 250, 246)),
            (Color32::from_rgb(162, 224, 96), Color32::from_rgb(36, 48, 26), Color32::from_rgb(240, 252, 232)),
            (Color32::from_rgb(228, 198, 118), Color32::from_rgb(48, 44, 28), Color32::from_rgb(250, 246, 234)),
            (Color32::from_rgb(198, 126, 246), Color32::from_rgb(44, 30, 56), Color32::from_rgb(246, 236, 252)),
            (Color32::from_rgb(244, 246, 250), Color32::from_rgb(42, 45, 52), Color32::from_rgb(255, 255, 255)),
        ];
        TONES[idx % TONES.len()]
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub es_claro: bool,
    pub escala_texto: f32,

    pub bg_solid: Color32,

    pub glass_fill: Color32,
    pub glass_fill_elevated: Color32,
    pub glass_fill_hero: Color32,
    pub glass_surface_subtle: Color32,
    pub dock_fill: Color32,
    pub input_fill: Color32,

    pub pill_active_bg: Color32,
    pub pill_active_fg: Color32,
    pub pill_idle_bg: Color32,
    pub track_idle: Color32,

    pub glass_rim_top: Color32,
    pub glass_rim_side: Color32,
    pub glass_rim_bottom: Color32,
    pub glass_shadow: Color32,
    pub glass_shadow_soft: Color32,
    pub glass_shadow_deep: Color32,

    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,

    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_glow: Color32,
    pub accent_line: Color32,
    pub on_accent: Color32,

    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
}

impl Palette {
    #[inline]
    pub fn fs(&self, base: f32) -> f32 {
        snap_font_pt(base * self.escala_texto)
    }

    pub fn from_ajustes(ajustes: &AjustesApp) -> Self {
        let modo = ajustes.modo_fondo;
        let es_claro = modo.es_claro();
        let inten = ajustes.intensidad_cristal.clamp(0.30, 1.0);
        let escala_texto = ajustes.escala_texto.clamp(0.88, 1.22);

        let accent = accent_swatch(ajustes.acento, es_claro);
        let on_accent = contrast_on(accent);

        let accent_soft = if es_claro {
            lerp_col(accent, Color32::BLACK, 0.16)
        } else {
            lerp_col(accent, Color32::WHITE, 0.24)
        };

        let (bg_solid, card_base, border_base) = fondo_swatch(modo);
        let card_factor = 0.50 + inten * 0.50;
        let glass_fill = lerp_col(bg_solid, card_base, card_factor);
        let glass_fill_elevated = if es_claro {
            lerp_col(glass_fill, Color32::WHITE, 0.55)
        } else {
            lerp_col(glass_fill, Color32::WHITE, 0.06)
        };
        let glass_fill_hero = lerp_col(glass_fill, accent, if es_claro { 0.06 } else { 0.08 });
        let glass_surface_subtle = if es_claro {
            lerp_col(glass_fill, bg_solid, 0.58)
        } else {
            lerp_col(bg_solid, card_base, 0.58)
        };
        let dock_fill = if es_claro {
            lerp_col(Color32::WHITE, bg_solid, 0.12)
        } else {
            lerp_col(bg_solid, Color32::BLACK, 0.18)
        };
        let input_fill = if es_claro {
            Color32::WHITE
        } else {
            lerp_col(glass_fill, Color32::WHITE, 0.04)
        };

        let pill_active_bg = if es_claro {
            Color32::from_rgb(28, 32, 40)
        } else {
            Color32::from_rgb(242, 243, 246)
        };
        let pill_active_fg = if es_claro {
            Color32::from_rgb(248, 249, 252)
        } else {
            Color32::from_rgb(24, 26, 31)
        };
        let pill_idle_bg = if es_claro {
            lerp_col(bg_solid, border_base, 0.45)
        } else {
            lerp_col(glass_fill, Color32::WHITE, 0.08)
        };
        let track_idle = if es_claro {
            Color32::from_rgb(202, 209, 222)
        } else {
            Color32::from_rgb(70, 74, 84)
        };

        let accent_glow = Color32::from_rgba_unmultiplied(
            accent.r(),
            accent.g(),
            accent.b(),
            if es_claro { 32 } else { 44 },
        );
        let accent_line = Color32::from_rgba_unmultiplied(
            accent.r(),
            accent.g(),
            accent.b(),
            if es_claro { 140 } else { 132 },
        );

        if es_claro {
            Self {
                es_claro,
                escala_texto,
                bg_solid,
                glass_fill,
                glass_fill_elevated,
                glass_fill_hero,
                glass_surface_subtle,
                dock_fill,
                input_fill,
                pill_active_bg,
                pill_active_fg,
                pill_idle_bg,
                track_idle,
                glass_rim_top: border_base,
                glass_rim_side: border_base,
                glass_rim_bottom: border_base,
                glass_shadow: Color32::from_rgba_unmultiplied(24, 30, 42, 18),
                glass_shadow_soft: Color32::from_rgba_unmultiplied(24, 30, 42, 10),
                glass_shadow_deep: Color32::from_rgba_unmultiplied(24, 30, 42, 28),
                text_primary: Color32::from_rgb(22, 25, 32),
                text_secondary: Color32::from_rgb(76, 84, 98),
                text_muted: Color32::from_rgb(116, 124, 140),
                accent,
                accent_soft,
                accent_glow,
                accent_line,
                on_accent,
                success: Color32::from_rgb(22, 140, 96),
                warning: Color32::from_rgb(188, 118, 22),
                danger: Color32::from_rgb(190, 56, 72),
            }
        } else {
            Self {
                es_claro,
                escala_texto,
                bg_solid,
                glass_fill,
                glass_fill_elevated,
                glass_fill_hero,
                glass_surface_subtle,
                dock_fill,
                input_fill,
                pill_active_bg,
                pill_active_fg,
                pill_idle_bg,
                track_idle,
                glass_rim_top: lerp_col(border_base, Color32::WHITE, 0.10),
                glass_rim_side: border_base,
                glass_rim_bottom: lerp_col(border_base, bg_solid, 0.25),
                glass_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 58),
                glass_shadow_soft: Color32::from_rgba_unmultiplied(0, 0, 0, 32),
                glass_shadow_deep: Color32::from_rgba_unmultiplied(0, 0, 0, 92),
                text_primary: Color32::from_rgb(242, 243, 246),
                text_secondary: Color32::from_rgb(174, 179, 190),
                text_muted: Color32::from_rgb(126, 132, 145),
                accent,
                accent_soft,
                accent_glow,
                accent_line,
                on_accent,
                success: Color32::from_rgb(92, 206, 152),
                warning: Color32::from_rgb(238, 178, 92),
                danger: Color32::from_rgb(234, 104, 118),
            }
        }
    }
}

pub fn aplicar_estilo_global(ctx: &egui::Context, pal: &Palette) {
    let mut style = (*ctx.style()).clone();
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_width = 3.0;
    style.spacing.scroll.bar_inner_margin = 2.0;
    style.spacing.slider_rail_height = 4.0;

    style
        .text_styles
        .insert(TextStyle::Body, font_reg(pal.fs(14.0)));
    style
        .text_styles
        .insert(TextStyle::Button, font_reg(pal.fs(12.0)));
    style
        .text_styles
        .insert(TextStyle::Small, font_reg(pal.fs(11.0)));
    style
        .text_styles
        .insert(TextStyle::Heading, font_bold(pal.fs(24.0)));

    let mut visuals = if pal.es_claro {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = pal.glass_fill_elevated;
    visuals.override_text_color = Some(pal.text_primary);
    visuals.selection.bg_fill = pal.accent_glow;
    visuals.selection.stroke = Stroke::new(1.0, pal.accent);

    visuals.widgets.noninteractive.bg_fill = pal.glass_fill;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pal.glass_rim_side);

    visuals.widgets.inactive.bg_fill = pal.input_fill;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.glass_rim_side);
    visuals.widgets.inactive.rounding = Rounding::same(99.0);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text_primary);

    visuals.widgets.hovered.bg_fill = pal.glass_fill_elevated;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, pal.accent_line);
    visuals.widgets.hovered.rounding = Rounding::same(99.0);

    visuals.widgets.active.bg_fill = pal.accent_glow;
    visuals.widgets.active.bg_stroke = Stroke::new(1.2, pal.accent);
    visuals.widgets.active.rounding = Rounding::same(99.0);

    visuals.extreme_bg_color = pal.input_fill;

    style.visuals = visuals;
    ctx.set_style(style);
}
