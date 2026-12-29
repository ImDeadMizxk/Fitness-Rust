use crate::models::{AjustesApp, ModoFondo, TemaAcento};
use eframe::egui::{
    self, Color32, ColorImage, FontData, FontDefinitions, FontFamily, FontId, Margin, Mesh, Pos2,
    Rect, Rounding, Sense, Shape, Stroke, TextStyle, TextureHandle, TextureOptions, Vec2,
};
use std::f32::consts::{PI, TAU};

const ROBOTO_REGULAR: &[u8] = include_bytes!("fonts/Roboto-Regular.ttf");
const ROBOTO_MEDIUM: &[u8] = include_bytes!("fonts/Roboto-Medium.ttf");
const ROBOTO_BOLD: &[u8] = include_bytes!("fonts/Roboto-Bold.ttf");
const LOGO_RGBA_256: &[u8] = include_bytes!("app_logo_256.rgba");
const LOGO_DIM: usize = 256;

const FAM_MED: &str = "roboto_medium";
const FAM_BOLD: &str = "roboto_bold";

pub fn configurar_fuentes(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        "roboto_regular".to_owned(),
        FontData::from_static(ROBOTO_REGULAR),
    );
    fonts.font_data.insert(
        FAM_MED.to_owned(),
        FontData::from_static(ROBOTO_MEDIUM),
    );
    fonts.font_data.insert(
        FAM_BOLD.to_owned(),
        FontData::from_static(ROBOTO_BOLD),
    );

    // Mantiene los glifos de respaldo por defecto detrás de Roboto
    let mut prop_fallbacks = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    prop_fallbacks.retain(|n| n != "roboto_regular" && n != FAM_MED && n != FAM_BOLD);

    let mut reg_stack = vec!["roboto_regular".to_owned()];
    reg_stack.extend(prop_fallbacks.iter().cloned());
    fonts.families.insert(FontFamily::Proportional, reg_stack);

    let mut med_stack = vec![FAM_MED.to_owned(), "roboto_regular".to_owned()];
    med_stack.extend(prop_fallbacks.iter().cloned());
    fonts
        .families
        .insert(FontFamily::Name(FAM_MED.into()), med_stack);

    let mut bold_stack = vec![FAM_BOLD.to_owned(), FAM_MED.to_owned(), "roboto_regular".to_owned()];
    bold_stack.extend(prop_fallbacks);
    fonts
        .families
        .insert(FontFamily::Name(FAM_BOLD.into()), bold_stack);

    ctx.set_fonts(fonts);
}

pub fn cargar_textura_logo(ctx: &egui::Context) -> Option<TextureHandle> {
    if LOGO_RGBA_256.len() != LOGO_DIM * LOGO_DIM * 4 {
        return None;
    }
    let img = ColorImage::from_rgba_unmultiplied([LOGO_DIM, LOGO_DIM], LOGO_RGBA_256);
    Some(ctx.load_texture("fitness_glass_logo", img, TextureOptions::LINEAR))
}

#[inline]
pub fn font_reg(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

#[inline]
pub fn font_med(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAM_MED.into()))
}

#[inline]
pub fn font_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAM_BOLD.into()))
}

#[inline]
pub fn rich_reg(text: impl Into<String>, size: f32, color: Color32) -> egui::RichText {
    egui::RichText::new(text).font(font_reg(size)).color(color)
}

#[inline]
pub fn rich_med(text: impl Into<String>, size: f32, color: Color32) -> egui::RichText {
    egui::RichText::new(text).font(font_med(size)).color(color)
}

#[inline]
pub fn rich_bold(text: impl Into<String>, size: f32, color: Color32) -> egui::RichText {
    egui::RichText::new(text).font(font_bold(size)).color(color)
}

fn contrast_on(c: Color32) -> Color32 {
    let lum = 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
    if lum > 158.0 {
        Color32::from_rgb(12, 16, 24)
    } else {
        Color32::from_rgb(248, 250, 255)
    }
}

pub fn accent_swatch(tema: TemaAcento, claro: bool) -> Color32 {
    match (tema, claro) {
        (TemaAcento::TitanioHielo, false) => Color32::from_rgb(138, 194, 242),
        (TemaAcento::TitanioHielo, true) => Color32::from_rgb(38, 108, 178),

        (TemaAcento::ZafiroProfundo, false) => Color32::from_rgb(82, 152, 244),
        (TemaAcento::ZafiroProfundo, true) => Color32::from_rgb(28, 92, 204),

        (TemaAcento::PlatinoPuro, false) => Color32::from_rgb(218, 226, 236),
        (TemaAcento::PlatinoPuro, true) => Color32::from_rgb(56, 68, 86),

        (TemaAcento::VioletaPrisma, false) => Color32::from_rgb(168, 134, 248),
        (TemaAcento::VioletaPrisma, true) => Color32::from_rgb(104, 62, 196),

        (TemaAcento::EsmeraldaCristal, false) => Color32::from_rgb(76, 198, 156),
        (TemaAcento::EsmeraldaCristal, true) => Color32::from_rgb(20, 132, 96),

        (TemaAcento::AmbarDorado, false) => Color32::from_rgb(222, 174, 102),
        (TemaAcento::AmbarDorado, true) => Color32::from_rgb(168, 108, 24),

        (TemaAcento::RubiCristal, false) => Color32::from_rgb(224, 108, 128),
        (TemaAcento::RubiCristal, true) => Color32::from_rgb(176, 46, 74),
    }
}

pub fn fondo_swatch(modo: ModoFondo) -> (Color32, Color32, Color32) {
    // (fondo base, tarjeta, borde)
    match modo {
        ModoFondo::Obsidiana => (
            Color32::from_rgb(8, 11, 17),
            Color32::from_rgb(24, 30, 42),
            Color32::from_rgb(112, 130, 156),
        ),
        ModoFondo::NegroOled => (
            Color32::from_rgb(0, 0, 0),
            Color32::from_rgb(18, 20, 26),
            Color32::from_rgb(92, 104, 124),
        ),
        ModoFondo::BlancoCristal => (
            Color32::from_rgb(236, 241, 248),
            Color32::from_rgb(255, 255, 255),
            Color32::from_rgb(182, 194, 212),
        ),
        ModoFondo::ArenaPerla => (
            Color32::from_rgb(240, 234, 224),
            Color32::from_rgb(252, 249, 243),
            Color32::from_rgb(198, 186, 168),
        ),
        ModoFondo::Grafito => (
            Color32::from_rgb(20, 24, 31),
            Color32::from_rgb(40, 47, 58),
            Color32::from_rgb(126, 138, 158),
        ),
        ModoFondo::ZafiroNocturno => (
            Color32::from_rgb(6, 14, 32),
            Color32::from_rgb(18, 34, 62),
            Color32::from_rgb(94, 138, 202),
        ),
        ModoFondo::EsmeraldaNocturno => (
            Color32::from_rgb(6, 18, 16),
            Color32::from_rgb(16, 38, 34),
            Color32::from_rgb(84, 154, 134),
        ),
        ModoFondo::AmatistaNocturna => (
            Color32::from_rgb(14, 9, 26),
            Color32::from_rgb(32, 22, 52),
            Color32::from_rgb(142, 114, 196),
        ),
    }
}

pub fn avatar_tone(idx: usize, claro: bool) -> (Color32, Color32, Color32) {
    // (borde, relleno, letra)
    if claro {
        const TONES: [(Color32, Color32, Color32); 6] = [
            (Color32::from_rgb(48, 110, 178), Color32::from_rgb(220, 234, 248), Color32::from_rgb(22, 52, 92)),
            (Color32::from_rgb(96, 72, 176), Color32::from_rgb(232, 226, 248), Color32::from_rgb(52, 34, 108)),
            (Color32::from_rgb(166, 112, 42), Color32::from_rgb(248, 236, 218), Color32::from_rgb(96, 62, 16)),
            (Color32::from_rgb(26, 128, 98), Color32::from_rgb(218, 242, 234), Color32::from_rgb(14, 74, 56)),
            (Color32::from_rgb(76, 88, 108), Color32::from_rgb(226, 232, 240), Color32::from_rgb(34, 42, 56)),
            (Color32::from_rgb(168, 56, 82), Color32::from_rgb(248, 224, 230), Color32::from_rgb(104, 26, 46)),
        ];
        TONES[idx % TONES.len()]
    } else {
        const TONES: [(Color32, Color32, Color32); 6] = [
            (Color32::from_rgb(148, 194, 238), Color32::from_rgb(20, 30, 44), Color32::from_rgb(236, 244, 252)),
            (Color32::from_rgb(174, 146, 236), Color32::from_rgb(28, 22, 44), Color32::from_rgb(240, 236, 252)),
            (Color32::from_rgb(218, 176, 118), Color32::from_rgb(34, 28, 20), Color32::from_rgb(248, 242, 232)),
            (Color32::from_rgb(96, 192, 160), Color32::from_rgb(16, 34, 30), Color32::from_rgb(232, 248, 242)),
            (Color32::from_rgb(186, 198, 214), Color32::from_rgb(28, 32, 40), Color32::from_rgb(240, 244, 250)),
            (Color32::from_rgb(218, 122, 142), Color32::from_rgb(38, 20, 28), Color32::from_rgb(250, 236, 240)),
        ];
        TONES[idx % TONES.len()]
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub es_claro: bool,
    pub escala_texto: f32,

    pub bg_top: Color32,
    pub bg_mid: Color32,
    pub bg_bottom: Color32,
    pub caustic_a: Color32,
    pub caustic_b: Color32,
    pub caustic_c: Color32,
    pub dot_grid: Color32,

    pub glass_fill: Color32,
    pub glass_fill_elevated: Color32,
    pub glass_fill_hero: Color32,
    pub glass_surface_subtle: Color32,
    pub dock_fill: Color32,
    pub input_fill: Color32,

    pub glass_rim_top: Color32,
    pub glass_rim_side: Color32,
    pub glass_rim_bottom: Color32,
    pub glass_highlight: Color32,
    pub glass_sheen_top: Color32,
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
        (base * self.escala_texto).clamp(8.5, 56.0)
    }

    pub fn from_ajustes(ajustes: &AjustesApp) -> Self {
        let modo = ajustes.modo_fondo;
        let es_claro = modo.es_claro();
        let inten = ajustes.intensidad_cristal.clamp(0.30, 1.0);
        let escala_texto = ajustes.escala_texto.clamp(0.88, 1.22);

        let accent = accent_swatch(ajustes.acento, es_claro);
        let on_accent = contrast_on(accent);

        let accent_soft = if es_claro {
            Color32::from_rgb(
                (accent.r() as f32 * 0.78) as u8,
                (accent.g() as f32 * 0.78) as u8,
                (accent.b() as f32 * 0.78) as u8,
            )
        } else {
            Color32::from_rgb(
                accent.r().saturating_add(44),
                accent.g().saturating_add(44),
                accent.b().saturating_add(44),
            )
        };

        let (bg_top, bg_mid, bg_bottom, cb, c_aux, c_alpha_mul) = match modo {
            ModoFondo::Obsidiana => (
                Color32::from_rgb(5, 7, 12),
                Color32::from_rgb(10, 14, 22),
                Color32::from_rgb(4, 6, 10),
                (19_u8, 25_u8, 36_u8),
                Color32::from_rgb(76, 94, 134),
                1.0_f32,
            ),
            ModoFondo::NegroOled => (
                Color32::from_rgb(0, 0, 0),
                Color32::from_rgb(3, 4, 7),
                Color32::from_rgb(0, 0, 0),
                (14_u8, 16_u8, 22_u8),
                Color32::from_rgb(48, 58, 78),
                0.50,
            ),
            ModoFondo::BlancoCristal => (
                Color32::from_rgb(232, 238, 247),
                Color32::from_rgb(244, 247, 252),
                Color32::from_rgb(225, 232, 244),
                (255_u8, 255_u8, 255_u8),
                Color32::from_rgb(174, 194, 224),
                0.90,
            ),
            ModoFondo::ArenaPerla => (
                Color32::from_rgb(238, 231, 219),
                Color32::from_rgb(247, 242, 233),
                Color32::from_rgb(229, 221, 207),
                (255_u8, 252_u8, 246_u8),
                Color32::from_rgb(212, 194, 166),
                0.85,
            ),
            ModoFondo::Grafito => (
                Color32::from_rgb(16, 20, 27),
                Color32::from_rgb(25, 31, 41),
                Color32::from_rgb(13, 17, 23),
                (36_u8, 44_u8, 58_u8),
                Color32::from_rgb(92, 108, 134),
                0.95,
            ),
            ModoFondo::ZafiroNocturno => (
                Color32::from_rgb(4, 10, 24),
                Color32::from_rgb(9, 20, 44),
                Color32::from_rgb(3, 7, 18),
                (16_u8, 30_u8, 56_u8),
                Color32::from_rgb(44, 96, 178),
                1.10,
            ),
            ModoFondo::EsmeraldaNocturno => (
                Color32::from_rgb(4, 14, 13),
                Color32::from_rgb(8, 26, 23),
                Color32::from_rgb(3, 10, 9),
                (14_u8, 34_u8, 31_u8),
                Color32::from_rgb(38, 128, 104),
                1.05,
            ),
            ModoFondo::AmatistaNocturna => (
                Color32::from_rgb(11, 7, 21),
                Color32::from_rgb(22, 14, 38),
                Color32::from_rgb(8, 5, 16),
                (28_u8, 20_u8, 46_u8),
                Color32::from_rgb(108, 72, 168),
                1.08,
            ),
        };

        if es_claro {
            let a_card = (158.0 + inten * 74.0) as u8;
            let a_elev = (194.0 + inten * 52.0) as u8;
            let a_hero = (182.0 + inten * 58.0) as u8;

            Self {
                es_claro,
                escala_texto,
                bg_top,
                bg_mid,
                bg_bottom,
                caustic_a: Color32::from_rgba_unmultiplied(
                    accent.r(),
                    accent.g(),
                    accent.b(),
                    (36.0 * c_alpha_mul) as u8,
                ),
                caustic_b: Color32::from_rgba_unmultiplied(
                    c_aux.r(),
                    c_aux.g(),
                    c_aux.b(),
                    (52.0 * c_alpha_mul) as u8,
                ),
                caustic_c: Color32::from_rgba_unmultiplied(
                    152,
                    126,
                    220,
                    (24.0 * c_alpha_mul) as u8,
                ),
                dot_grid: Color32::from_rgba_unmultiplied(40, 56, 82, 14),

                glass_fill: Color32::from_rgba_unmultiplied(cb.0, cb.1, cb.2, a_card),
                glass_fill_elevated: Color32::from_rgba_unmultiplied(cb.0, cb.1, cb.2, a_elev),
                glass_fill_hero: Color32::from_rgba_unmultiplied(cb.0, cb.1, cb.2, a_hero),
                glass_surface_subtle: Color32::from_rgba_unmultiplied(28, 42, 66, 14),
                dock_fill: Color32::from_rgba_unmultiplied(cb.0, cb.1, cb.2, 232),
                input_fill: Color32::from_rgba_unmultiplied(cb.0, cb.1, cb.2, 224),

                glass_rim_top: Color32::from_rgba_unmultiplied(255, 255, 255, 228),
                glass_rim_side: Color32::from_rgba_unmultiplied(36, 52, 78, 30),
                glass_rim_bottom: Color32::from_rgba_unmultiplied(36, 52, 78, 22),
                glass_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 240),
                glass_sheen_top: Color32::from_rgba_unmultiplied(255, 255, 255, 86),
                glass_shadow: Color32::from_rgba_unmultiplied(24, 38, 62, 24),
                glass_shadow_soft: Color32::from_rgba_unmultiplied(24, 38, 62, 14),
                glass_shadow_deep: Color32::from_rgba_unmultiplied(24, 38, 62, 34),

                text_primary: Color32::from_rgb(16, 22, 34),
                text_secondary: Color32::from_rgb(68, 82, 102),
                text_muted: Color32::from_rgb(112, 126, 146),

                accent,
                accent_soft,
                accent_glow: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 30),
                accent_line: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 120),
                on_accent,

                success: Color32::from_rgb(20, 138, 96),
                warning: Color32::from_rgb(184, 118, 24),
                danger: Color32::from_rgb(186, 54, 72),
            }
        } else {
            let a_card = (128.0 + inten * 64.0) as u8;
            let a_elev = (158.0 + inten * 66.0) as u8;
            let a_hero = (142.0 + inten * 64.0) as u8;

            Self {
                es_claro,
                escala_texto,
                bg_top,
                bg_mid,
                bg_bottom,
                caustic_a: Color32::from_rgba_unmultiplied(
                    accent.r(),
                    accent.g(),
                    accent.b(),
                    (40.0 * c_alpha_mul) as u8,
                ),
                caustic_b: Color32::from_rgba_unmultiplied(
                    c_aux.r(),
                    c_aux.g(),
                    c_aux.b(),
                    (44.0 * c_alpha_mul) as u8,
                ),
                caustic_c: Color32::from_rgba_unmultiplied(
                    accent_soft.r(),
                    accent_soft.g(),
                    accent_soft.b(),
                    (24.0 * c_alpha_mul) as u8,
                ),
                dot_grid: Color32::from_rgba_unmultiplied(
                    210,
                    224,
                    244,
                    if modo == ModoFondo::NegroOled { 0 } else { 11 },
                ),

                glass_fill: Color32::from_rgba_unmultiplied(cb.0, cb.1, cb.2, a_card),
                glass_fill_elevated: Color32::from_rgba_unmultiplied(
                    cb.0.saturating_add(12),
                    cb.1.saturating_add(14),
                    cb.2.saturating_add(18),
                    a_elev,
                ),
                glass_fill_hero: Color32::from_rgba_unmultiplied(
                    cb.0.saturating_add(9),
                    cb.1.saturating_add(13),
                    cb.2.saturating_add(20),
                    a_hero,
                ),
                glass_surface_subtle: Color32::from_rgba_unmultiplied(255, 255, 255, 11),
                dock_fill: Color32::from_rgba_unmultiplied(cb.0, cb.1, cb.2, 232),
                input_fill: Color32::from_rgba_unmultiplied(
                    cb.0.saturating_sub(4),
                    cb.1.saturating_sub(4),
                    cb.2.saturating_sub(4),
                    205,
                ),

                glass_rim_top: Color32::from_rgba_unmultiplied(
                    228,
                    238,
                    252,
                    (46.0 + inten * 38.0) as u8,
                ),
                glass_rim_side: Color32::from_rgba_unmultiplied(
                    156,
                    174,
                    202,
                    (24.0 + inten * 22.0) as u8,
                ),
                glass_rim_bottom: Color32::from_rgba_unmultiplied(204, 220, 244, 16),
                glass_highlight: Color32::from_rgba_unmultiplied(
                    245,
                    250,
                    255,
                    (66.0 + inten * 58.0) as u8,
                ),
                glass_sheen_top: Color32::from_rgba_unmultiplied(
                    234,
                    244,
                    255,
                    (9.0 + inten * 11.0) as u8,
                ),
                glass_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 92),
                glass_shadow_soft: Color32::from_rgba_unmultiplied(0, 0, 0, 48),
                glass_shadow_deep: Color32::from_rgba_unmultiplied(0, 0, 0, 134),

                text_primary: Color32::from_rgb(242, 245, 250),
                text_secondary: Color32::from_rgb(168, 180, 198),
                text_muted: Color32::from_rgb(112, 124, 144),

                accent,
                accent_soft,
                accent_glow: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 36),
                accent_line: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 124),
                on_accent,

                success: Color32::from_rgb(80, 188, 146),
                warning: Color32::from_rgb(222, 166, 86),
                danger: Color32::from_rgb(218, 98, 114),
            }
        }
    }
}

pub fn aplicar_estilo_global(ctx: &egui::Context, pal: &Palette) {
    let mut style = (*ctx.style()).clone();
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_width = 3.0;
    style.spacing.scroll.bar_inner_margin = 2.0;

    style
        .text_styles
        .insert(TextStyle::Body, font_reg(pal.fs(13.5)));
    style
        .text_styles
        .insert(TextStyle::Button, font_med(pal.fs(13.0)));
    style
        .text_styles
        .insert(TextStyle::Small, font_reg(pal.fs(11.0)));
    style
        .text_styles
        .insert(TextStyle::Heading, font_bold(pal.fs(22.0)));

    let mut visuals = if pal.es_claro {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = pal.glass_fill_elevated;
    visuals.override_text_color = Some(pal.text_primary);
    visuals.selection.bg_fill = pal.accent_glow;
    visuals.selection.stroke = Stroke::new(1.1, pal.accent);

    visuals.widgets.noninteractive.bg_fill = pal.glass_fill;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(0.8, pal.glass_rim_side);

    visuals.widgets.inactive.bg_fill = pal.input_fill;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.glass_rim_side);
    visuals.widgets.inactive.rounding = Rounding::same(13.0);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text_primary);

    visuals.widgets.hovered.bg_fill = pal.glass_fill_elevated;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.1, pal.accent_line);
    visuals.widgets.hovered.rounding = Rounding::same(13.0);

    visuals.widgets.active.bg_fill = pal.accent_glow;
    visuals.widgets.active.bg_stroke = Stroke::new(1.3, pal.accent);
    visuals.widgets.active.rounding = Rounding::same(13.0);

    visuals.extreme_bg_color = pal.input_fill;

    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn dibujar_glow_radial(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    if color.a() == 0 || radius <= 1.0 {
        return;
    }
    const SEGS: usize = 20;
    let mid_r = radius * 0.50;
    let mid_col = Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        (color.a() as f32 * 0.34) as u8,
    );

    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);

    for i in 0..=SEGS {
        let ang = (i as f32 / SEGS as f32) * TAU;
        let (s, c) = ang.sin_cos();
        mesh.colored_vertex(
            egui::pos2(center.x + c * mid_r, center.y + s * mid_r),
            mid_col,
        );
    }
    let outer_start = mesh.vertices.len() as u32;
    for i in 0..=SEGS {
        let ang = (i as f32 / SEGS as f32) * TAU;
        let (s, c) = ang.sin_cos();
        mesh.colored_vertex(
            egui::pos2(center.x + c * radius, center.y + s * radius),
            Color32::TRANSPARENT,
        );
    }

    for i in 0..SEGS as u32 {
        let m0 = 1 + i;
        let m1 = 1 + i + 1;
        let o0 = outer_start + i;
        let o1 = outer_start + i + 1;
        mesh.add_triangle(0, m0, m1);
        mesh.add_triangle(m0, o0, o1);
        mesh.add_triangle(m0, o1, m1);
    }

    painter.add(Shape::mesh(mesh));
}

pub fn dibujar_fondo_liquid(
    painter: &egui::Painter,
    rect: Rect,
    time: f64,
    pal: &Palette,
    modo: ModoFondo,
    animar: bool,
) {
    let mut bg = Mesh::default();
    bg.colored_vertex(rect.left_top(), pal.bg_top);
    bg.colored_vertex(rect.right_top(), pal.bg_mid);
    bg.colored_vertex(rect.right_bottom(), pal.bg_bottom);
    bg.colored_vertex(rect.left_bottom(), pal.bg_top);
    bg.add_triangle(0, 1, 2);
    bg.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(bg));

    let t = if animar { time as f32 } else { 0.8 };
    let w = rect.width();
    let h = rect.height();
    let r_base = w.max(h) * 0.56;

    // 3 cáusticas suaves (40% menos sobreposición GPU manteniendo el look líquido)
    if !(modo == ModoFondo::NegroOled && !animar) {
        let p1 = egui::pos2(
            rect.left() + w * (0.20 + 0.14 * (t * 0.15).sin()),
            rect.top() + h * (0.14 + 0.08 * (t * 0.12).cos()),
        );
        let p2 = egui::pos2(
            rect.left() + w * (0.84 + 0.11 * (t * 0.13 + 1.8).cos()),
            rect.top() + h * (0.42 + 0.10 * (t * 0.16).sin()),
        );
        let p3 = egui::pos2(
            rect.left() + w * (0.30 + 0.13 * (t * 0.11 + 3.0).sin()),
            rect.top() + h * (0.82 + 0.08 * (t * 0.14).cos()),
        );

        dibujar_glow_radial(painter, p1, r_base, pal.caustic_a);
        dibujar_glow_radial(painter, p2, r_base * 0.90, pal.caustic_b);
        dibujar_glow_radial(painter, p3, r_base * 0.84, pal.caustic_c);
    }

    // Malla ultra ligera con rectángulos 1.6x1.6 px (2 triángulos por punto)
    if pal.dot_grid.a() > 0 {
        let step = 48.0;
        let mut x = rect.left() + 20.0;
        while x < rect.right() {
            let mut y = rect.top() + 20.0;
            while y < rect.bottom() {
                painter.rect_filled(
                    Rect::from_center_size(egui::pos2(x, y), egui::vec2(1.6, 1.6)),
                    Rounding::ZERO,
                    pal.dot_grid,
                );
                y += step;
            }
            x += step;
        }
    }

    // Haz superior suave de estudio sobre vidrio
    let sheen_alpha = if pal.es_claro { 24 } else { 6 };
    let sheen_col = if pal.es_claro {
        Color32::from_rgba_unmultiplied(255, 255, 255, sheen_alpha)
    } else {
        Color32::from_rgba_unmultiplied(220, 232, 250, sheen_alpha)
    };
    painter.line_segment(
        [
            egui::pos2(rect.left() - 40.0, rect.top() + h * 0.22),
            egui::pos2(rect.right() + 40.0, rect.top() - 12.0),
        ],
        Stroke::new(42.0, sheen_col),
    );
}

fn glint_diagonal_shape(rect: Rect, time: f64, alpha: u8, periodo: f32) -> Option<Shape> {
    if rect.width() < 50.0 || rect.height() < 24.0 || alpha == 0 {
        return None;
    }
    let phase = ((time as f32) % periodo) / periodo;
    if phase > 0.34 {
        return None;
    }
    let p = phase / 0.34;
    let ease = p * p * (3.0 - 2.0 * p);
    let margin = 8.0;
    let min_x = rect.left() + margin;
    let max_x = rect.right() - margin;
    if max_x <= min_x + 4.0 {
        return None;
    }
    let span = (max_x - min_x) + 120.0;
    let cx = min_x - 60.0 + span * ease;
    let hw = (rect.width() * 0.085).clamp(16.0, 34.0);
    let slant = (rect.height() * 0.25).min(28.0);

    let tl = (cx - hw + slant).clamp(min_x, max_x);
    let tr = (cx + hw + slant).clamp(min_x, max_x);
    let br = (cx + hw - slant).clamp(min_x, max_x);
    let bl = (cx - hw - slant).clamp(min_x, max_x);
    if (tr - tl) < 1.5 && (br - bl) < 1.5 {
        return None;
    }

    let env = (p * PI).sin().clamp(0.0, 1.0);
    let a = ((alpha as f32) * env) as u8;
    if a == 0 {
        return None;
    }

    let top_y = rect.top() + 2.0;
    let bot_y = rect.bottom() - 2.0;
    Some(Shape::convex_polygon(
        vec![
            egui::pos2(tl, top_y),
            egui::pos2(tr, top_y),
            egui::pos2(br, bot_y),
            egui::pos2(bl, bot_y),
        ],
        Color32::from_rgba_unmultiplied(245, 250, 255, a),
        Stroke::NONE,
    ))
}

pub fn glass_card<R>(
    ui: &mut egui::Ui,
    pal: &Palette,
    rounding: f32,
    pad: Vec2,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    glass_card_custom(
        ui,
        pal,
        pal.glass_fill,
        pal.glass_rim_side,
        rounding,
        pad,
        0.0,
        false,
        add_contents,
    )
}

pub fn glass_card_hero<R>(
    ui: &mut egui::Ui,
    pal: &Palette,
    rounding: f32,
    pad: Vec2,
    time: f64,
    animar: bool,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    glass_card_custom(
        ui,
        pal,
        pal.glass_fill_hero,
        pal.accent_line,
        rounding,
        pad,
        time,
        animar,
        add_contents,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn glass_card_custom<R>(
    ui: &mut egui::Ui,
    pal: &Palette,
    fill: Color32,
    border: Color32,
    rounding: f32,
    pad: Vec2,
    time: f64,
    with_sheen: bool,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let bg_slot = ui.painter().add(Shape::Noop);
    let fg_slot = ui.painter().add(Shape::Noop);

    let frame = egui::Frame::none().inner_margin(Margin::symmetric(pad.x, pad.y));
    let inner = frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        add_contents(ui)
    });

    let rect = inner.response.rect;
    let r = Rounding::same(rounding);

    let mut bg = Vec::with_capacity(6);
    bg.push(Shape::rect_filled(
        rect.translate(egui::vec2(0.0, 8.0)).expand(1.5),
        Rounding::same(rounding + 1.5),
        pal.glass_shadow_soft,
    ));
    bg.push(Shape::rect_filled(
        rect.translate(egui::vec2(0.0, 3.5)),
        r,
        pal.glass_shadow,
    ));
    bg.push(Shape::rect_filled(rect, r, fill));

    let lip_h = (rect.height() * 0.28).min(22.0);
    let top_lip = Rect::from_min_max(
        rect.left_top() + egui::vec2(1.5, 1.2),
        egui::pos2(rect.right() - 1.5, rect.top() + lip_h),
    );
    bg.push(Shape::rect_filled(
        top_lip,
        Rounding {
            nw: (rounding - 1.5).max(0.0),
            ne: (rounding - 1.5).max(0.0),
            sw: 4.0,
            se: 4.0,
        },
        pal.glass_sheen_top,
    ));

    if with_sheen {
        let a = if pal.es_claro { 52 } else { 18 };
        if let Some(glint) = glint_diagonal_shape(rect, time, a, 6.4) {
            bg.push(glint);
        }
    }
    ui.painter().set(bg_slot, Shape::Vec(bg));

    let mut fg = Vec::with_capacity(3);
    fg.push(Shape::rect_stroke(rect, r, Stroke::new(1.0, border)));
    let inset = rounding.max(12.0).min(rect.width() * 0.24);
    fg.push(Shape::line_segment(
        [
            egui::pos2(rect.left() + inset, rect.top() + 0.8),
            egui::pos2(rect.right() - inset, rect.top() + 0.8),
        ],
        Stroke::new(1.25, pal.glass_highlight),
    ));
    fg.push(Shape::line_segment(
        [
            egui::pos2(rect.left() + inset * 1.2, rect.bottom() - 0.8),
            egui::pos2(rect.right() - inset * 1.2, rect.bottom() - 0.8),
        ],
        Stroke::new(0.8, pal.glass_rim_bottom),
    ));
    ui.painter().set(fg_slot, Shape::Vec(fg));

    inner
}

pub fn badge_pill(ui: &mut egui::Ui, pal: &Palette, text: &str, fg: Color32, bg: Color32) {
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(99.0))
        .stroke(Stroke::new(
            0.8,
            Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 90),
        ))
        .inner_margin(Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.label(rich_bold(text, pal.fs(10.0), fg));
        });
}

pub fn boton_cristal(
    ui: &mut egui::Ui,
    pal: &Palette,
    texto: &str,
    alto: f32,
    ancho: f32,
    destacado: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ancho, alto), Sense::click());
    let press_t = ui.ctx().animate_bool_with_time(
        resp.id.with("btn_press"),
        resp.is_pointer_button_down_on(),
        0.09,
    );
    let draw_rect = rect.shrink(press_t * 1.8);
    let painter = ui.painter();
    let r = Rounding::same((alto * 0.36).min(15.0));

    let (fill, border, text_col) = if destacado {
        let base = if press_t > 0.25 {
            pal.accent_soft
        } else {
            pal.accent
        };
        (
            base,
            Color32::from_rgba_unmultiplied(255, 255, 255, if pal.es_claro { 120 } else { 165 }),
            pal.on_accent,
        )
    } else if press_t > 0.2 || resp.hovered() {
        (pal.glass_fill_elevated, pal.accent_line, pal.text_primary)
    } else {
        (pal.glass_fill, pal.glass_rim_side, pal.text_primary)
    };

    if destacado {
        painter.rect_filled(
            draw_rect.expand(2.2),
            Rounding::same((alto * 0.42).min(17.0)),
            Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 34),
        );
    } else {
        painter.rect_filled(
            draw_rect.translate(egui::vec2(0.0, 2.0)),
            r,
            pal.glass_shadow_soft,
        );
    }

    painter.rect_filled(draw_rect, r, fill);

    let sheen_rect = Rect::from_min_max(
        draw_rect.left_top() + egui::vec2(2.0, 1.4),
        egui::pos2(
            draw_rect.right() - 2.0,
            draw_rect.top() + draw_rect.height() * 0.42,
        ),
    );
    painter.rect_filled(
        sheen_rect,
        Rounding {
            nw: ((alto * 0.34).min(14.0) - 1.0).max(0.0),
            ne: ((alto * 0.34).min(14.0) - 1.0).max(0.0),
            sw: 4.0,
            se: 4.0,
        },
        Color32::from_rgba_unmultiplied(
            255,
            255,
            255,
            if destacado { 48 } else if pal.es_claro { 58 } else { 14 },
        ),
    );

    painter.rect_stroke(draw_rect, r, Stroke::new(1.0, border));
    let inset = (draw_rect.width() * 0.14).clamp(8.0, 22.0);
    painter.line_segment(
        [
            egui::pos2(draw_rect.left() + inset, draw_rect.top() + 0.8),
            egui::pos2(draw_rect.right() - inset, draw_rect.top() + 0.8),
        ],
        Stroke::new(
            1.1,
            Color32::from_rgba_unmultiplied(255, 255, 255, if destacado { 150 } else { 80 }),
        ),
    );

    let f_sz = pal.fs((alto * 0.33).clamp(11.5, 14.8));
    let f = if destacado { font_bold(f_sz) } else { font_med(f_sz) };
    painter.text(draw_rect.center(), egui::Align2::CENTER_CENTER, texto, f, text_col);

    resp
}

pub fn boton_peligro(
    ui: &mut egui::Ui,
    pal: &Palette,
    texto: &str,
    alto: f32,
    ancho: f32,
    confirmado: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ancho, alto), Sense::click());
    let press_t = ui.ctx().animate_bool_with_time(
        resp.id.with("dng_press"),
        resp.is_pointer_button_down_on(),
        0.09,
    );
    let draw_rect = rect.shrink(press_t * 1.8);
    let r = Rounding::same((alto * 0.36).min(15.0));

    let (fill, border, fg) = if confirmado {
        (
            pal.danger,
            Color32::from_rgba_unmultiplied(255, 255, 255, 140),
            contrast_on(pal.danger),
        )
    } else {
        (
            Color32::from_rgba_unmultiplied(pal.danger.r(), pal.danger.g(), pal.danger.b(), 26),
            Color32::from_rgba_unmultiplied(pal.danger.r(), pal.danger.g(), pal.danger.b(), 110),
            pal.danger,
        )
    };

    ui.painter().rect_filled(draw_rect, r, fill);
    ui.painter().rect_stroke(draw_rect, r, Stroke::new(1.0, border));
    ui.painter().text(
        draw_rect.center(),
        egui::Align2::CENTER_CENTER,
        texto,
        font_med(pal.fs((alto * 0.32).clamp(11.5, 14.0))),
        fg,
    );
    resp
}

pub fn switch_cristal(
    ui: &mut egui::Ui,
    pal: &Palette,
    activo: &mut bool,
    animar: bool,
) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(egui::vec2(50.0, 28.0), Sense::click());
    if resp.clicked() {
        *activo = !*activo;
        resp.mark_changed();
    }
    let t = if animar {
        ui.ctx().animate_bool_with_time(resp.id, *activo, 0.16)
    } else if *activo {
        1.0
    } else {
        0.0
    };

    let off_col = if pal.es_claro {
        (196.0_f32, 206.0_f32, 222.0_f32, 210.0_f32)
    } else {
        (28.0_f32, 34.0_f32, 46.0_f32, 185.0_f32)
    };

    let track_fill = Color32::from_rgba_unmultiplied(
        (off_col.0 + (pal.accent.r() as f32 - off_col.0) * t) as u8,
        (off_col.1 + (pal.accent.g() as f32 - off_col.1) * t) as u8,
        (off_col.2 + (pal.accent.b() as f32 - off_col.2) * t) as u8,
        (off_col.3 + (235.0 - off_col.3) * t) as u8,
    );
    let track_stroke = if *activo {
        Color32::from_rgba_unmultiplied(255, 255, 255, 130)
    } else {
        pal.glass_rim_side
    };

    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(14.0), track_fill);
    painter.rect_stroke(rect, Rounding::same(14.0), Stroke::new(1.0, track_stroke));

    let x_min = rect.left() + 14.0;
    let x_max = rect.right() - 14.0;
    let knob = egui::pos2(x_min + (x_max - x_min) * t, rect.center().y);
    painter.circle_filled(knob + egui::vec2(0.0, 1.3), 10.2, pal.glass_shadow);
    let knob_col = if *activo {
        pal.on_accent
    } else if pal.es_claro {
        Color32::WHITE
    } else {
        Color32::from_rgb(220, 228, 238)
    };
    painter.circle_filled(knob, 9.8, knob_col);
    painter.circle_stroke(
        knob,
        9.8,
        Stroke::new(0.8, Color32::from_rgba_unmultiplied(255, 255, 255, 140)),
    );

    resp
}

pub fn tarjeta_tema(
    ui: &mut egui::Ui,
    pal: &Palette,
    modo: ModoFondo,
    seleccionado: bool,
    ancho: f32,
) -> egui::Response {
    let alto = 74.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ancho, alto), Sense::click());
    let (bg_sw, card_sw, rim_sw) = fondo_swatch(modo);
    let painter = ui.painter();
    let r = Rounding::same(15.0);

    // Sombra suave
    painter.rect_filled(
        rect.translate(egui::vec2(0.0, 3.0)),
        r,
        pal.glass_shadow_soft,
    );

    // Base del tema
    painter.rect_filled(rect, r, bg_sw);

    // Mini tarjeta interna simulada
    let mini = Rect::from_min_max(
        egui::pos2(rect.left() + 8.0, rect.top() + 8.0),
        egui::pos2(rect.right() - 8.0, rect.top() + 31.0),
    );
    painter.rect_filled(mini, Rounding::same(7.0), card_sw);
    painter.rect_stroke(
        mini,
        Rounding::same(7.0),
        Stroke::new(0.7, Color32::from_rgba_unmultiplied(rim_sw.r(), rim_sw.g(), rim_sw.b(), 120)),
    );
    // Mini barra de acento dentro de la vista previa
    let dot_col = accent_swatch(
        if modo.es_claro() {
            TemaAcento::ZafiroProfundo
        } else {
            TemaAcento::TitanioHielo
        },
        modo.es_claro(),
    );
    painter.rect_filled(
        Rect::from_min_size(mini.left_top() + egui::vec2(7.0, 8.0), egui::vec2(26.0, 6.0)),
        Rounding::same(3.0),
        if seleccionado { pal.accent } else { dot_col },
    );
    painter.circle_filled(
        egui::pos2(mini.right() - 10.0, mini.center().y),
        4.0,
        if modo.es_claro() {
            Color32::from_rgb(138, 152, 174)
        } else {
            Color32::from_rgb(112, 128, 152)
        },
    );

    // Etiquetas con contraste propio del swatch
    let title_col = if modo.es_claro() {
        Color32::from_rgb(20, 26, 38)
    } else {
        Color32::from_rgb(240, 244, 250)
    };
    let sub_col = if modo.es_claro() {
        Color32::from_rgb(90, 102, 120)
    } else {
        Color32::from_rgb(146, 160, 180)
    };

    painter.text(
        egui::pos2(rect.left() + 10.0, rect.top() + 45.0),
        egui::Align2::LEFT_CENTER,
        modo.nombre(),
        font_bold(pal.fs(11.8)),
        title_col,
    );
    painter.text(
        egui::pos2(rect.left() + 10.0, rect.top() + 60.0),
        egui::Align2::LEFT_CENTER,
        modo.subtitulo(),
        font_reg(pal.fs(9.8)),
        sub_col,
    );

    // Borde exterior resaltado si está seleccionado
    let border_col = if seleccionado { pal.accent } else { rim_sw };
    painter.rect_stroke(
        rect,
        r,
        Stroke::new(if seleccionado { 2.0 } else { 0.9 }, border_col),
    );

    if seleccionado {
        let chk = egui::pos2(rect.right() - 15.0, rect.bottom() - 15.0);
        painter.circle_filled(chk, 8.5, pal.accent);
        dibujar_icono(painter, chk, 10.5, Icono::Check, pal.on_accent);
    }

    resp
}

#[allow(clippy::too_many_arguments)]
pub fn dibujar_logo(
    painter: &egui::Painter,
    logo_tex: Option<&TextureHandle>,
    center: Pos2,
    size: f32,
    pal: &Palette,
    time: f64,
    animar: bool,
) {
    let breath = if animar {
        0.5 + 0.5 * ((time as f32) * 1.4).sin()
    } else {
        0.4
    };
    let rect = Rect::from_center_size(center, egui::vec2(size, size));

    // Halo ambiental sutil inspirado en el reflejo prismático del logo
    dibujar_glow_radial(
        painter,
        center - egui::vec2(size * 0.14, size * 0.04),
        size * (0.64 + 0.05 * breath),
        Color32::from_rgba_unmultiplied(
            98,
            174,
            242,
            (if pal.es_claro { 24.0 } else { 30.0 } + 14.0 * breath) as u8,
        ),
    );
    dibujar_glow_radial(
        painter,
        center + egui::vec2(size * 0.14, size * 0.04),
        size * (0.58 + 0.05 * breath),
        Color32::from_rgba_unmultiplied(
            pal.accent.r(),
            pal.accent.g(),
            pal.accent.b(),
            (if pal.es_claro { 18.0 } else { 24.0 } + 12.0 * breath) as u8,
        ),
    );

    if let Some(tex) = logo_tex {
        // Sombra suave flotante bajo el emblema
        let outer_r = Rounding::same(size * 0.24);
        painter.rect_filled(
            rect.translate(egui::vec2(0.0, size * 0.06)).shrink(size * 0.05),
            outer_r,
            pal.glass_shadow,
        );
        painter.image(
            tex.id(),
            rect,
            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        if animar && size >= 60.0 {
            if let Some(glint) = glint_diagonal_shape(rect.shrink(size * 0.08), time, 22, 5.8) {
                painter.add(glint);
            }
        }
        return;
    }

    // Respaldo vectorial minimalista
    let outer_r = Rounding::same(size * 0.26);
    painter.rect_filled(
        rect.translate(egui::vec2(0.0, size * 0.05)),
        outer_r,
        pal.glass_shadow,
    );
    painter.rect_filled(rect, outer_r, Color32::from_rgb(12, 16, 24));
    painter.rect_stroke(rect, outer_r, Stroke::new(1.5, pal.accent));
    dibujar_icono(painter, center, size * 0.52, Icono::Ejercicios, pal.accent_soft);
}

#[derive(Clone, Copy)]
pub enum Icono {
    Inicio,
    Dias,
    Ejercicios,
    Entreno,
    Ajustes,
    Check,
    Plus,
    Flame,
    Play,
    Pause,
    Reset,
    ChevronDown,
}

pub fn dibujar_icono(painter: &egui::Painter, c: Pos2, size: f32, icono: Icono, color: Color32) {
    let s = size * 0.44;
    let st = Stroke::new((size * 0.084).max(1.4), color);
    match icono {
        Icono::Inicio => {
            let roof = vec![
                egui::pos2(c.x - s, c.y + s * 0.04),
                egui::pos2(c.x, c.y - s * 0.85),
                egui::pos2(c.x + s, c.y + s * 0.04),
            ];
            painter.add(Shape::line(roof, st));
            let base = Rect::from_min_max(
                egui::pos2(c.x - s * 0.68, c.y - s * 0.04),
                egui::pos2(c.x + s * 0.68, c.y + s * 0.86),
            );
            painter.rect_stroke(base, Rounding::same(2.0), st);
        }
        Icono::Dias => {
            let box_r = Rect::from_center_size(
                c + egui::vec2(0.0, s * 0.10),
                egui::vec2(s * 1.72, s * 1.52),
            );
            painter.rect_stroke(box_r, Rounding::same(3.0), st);
            painter.line_segment(
                [
                    egui::pos2(box_r.left(), box_r.top() + s * 0.50),
                    egui::pos2(box_r.right(), box_r.top() + s * 0.50),
                ],
                st,
            );
            painter.line_segment(
                [
                    egui::pos2(c.x - s * 0.44, box_r.top() - s * 0.25),
                    egui::pos2(c.x - s * 0.44, box_r.top() + s * 0.14),
                ],
                st,
            );
            painter.line_segment(
                [
                    egui::pos2(c.x + s * 0.44, box_r.top() - s * 0.25),
                    egui::pos2(c.x + s * 0.44, box_r.top() + s * 0.14),
                ],
                st,
            );
            painter.circle_filled(
                egui::pos2(c.x - s * 0.34, c.y + s * 0.36),
                (size * 0.068).max(1.3),
                color,
            );
            painter.circle_filled(
                egui::pos2(c.x + s * 0.34, c.y + s * 0.36),
                (size * 0.068).max(1.3),
                color,
            );
        }
        Icono::Ejercicios => {
            painter.line_segment(
                [egui::pos2(c.x - s * 0.90, c.y), egui::pos2(c.x + s * 0.90, c.y)],
                st,
            );
            painter.line_segment(
                [
                    egui::pos2(c.x - s * 0.54, c.y - s * 0.56),
                    egui::pos2(c.x - s * 0.54, c.y + s * 0.56),
                ],
                Stroke::new(st.width * 1.5, color),
            );
            painter.line_segment(
                [
                    egui::pos2(c.x + s * 0.54, c.y - s * 0.56),
                    egui::pos2(c.x + s * 0.54, c.y + s * 0.56),
                ],
                Stroke::new(st.width * 1.5, color),
            );
            painter.line_segment(
                [
                    egui::pos2(c.x - s * 0.84, c.y - s * 0.32),
                    egui::pos2(c.x - s * 0.84, c.y + s * 0.32),
                ],
                st,
            );
            painter.line_segment(
                [
                    egui::pos2(c.x + s * 0.84, c.y - s * 0.32),
                    egui::pos2(c.x + s * 0.84, c.y + s * 0.32),
                ],
                st,
            );
        }
        Icono::Entreno => {
            painter.circle_stroke(c + egui::vec2(0.0, s * 0.10), s * 0.80, st);
            painter.line_segment(
                [
                    egui::pos2(c.x - s * 0.28, c.y - s * 0.90),
                    egui::pos2(c.x + s * 0.28, c.y - s * 0.90),
                ],
                st,
            );
            painter.line_segment(
                [c + egui::vec2(0.0, s * 0.10), egui::pos2(c.x + s * 0.34, c.y - s * 0.24)],
                st,
            );
        }
        Icono::Ajustes => {
            painter.circle_stroke(c, s * 0.45, st);
            for i in 0..6 {
                let ang = (i as f32) * TAU / 6.0;
                let d = egui::vec2(ang.cos(), ang.sin());
                painter.line_segment(
                    [c + d * (s * 0.62), c + d * (s * 0.94)],
                    Stroke::new(st.width * 1.3, color),
                );
            }
        }
        Icono::Check => {
            let pts = vec![
                egui::pos2(c.x - s * 0.72, c.y + s * 0.05),
                egui::pos2(c.x - s * 0.18, c.y + s * 0.56),
                egui::pos2(c.x + s * 0.74, c.y - s * 0.50),
            ];
            painter.add(Shape::line(pts, Stroke::new(st.width * 1.25, color)));
        }
        Icono::Plus => {
            painter.line_segment([egui::pos2(c.x - s * 0.72, c.y), egui::pos2(c.x + s * 0.72, c.y)], st);
            painter.line_segment([egui::pos2(c.x, c.y - s * 0.72), egui::pos2(c.x, c.y + s * 0.72)], st);
        }
        Icono::Flame => {
            let pts = vec![
                egui::pos2(c.x, c.y - s * 0.9),
                egui::pos2(c.x + s * 0.62, c.y + s * 0.1),
                egui::pos2(c.x + s * 0.36, c.y + s * 0.8),
                egui::pos2(c.x - s * 0.36, c.y + s * 0.8),
                egui::pos2(c.x - s * 0.62, c.y + s * 0.1),
            ];
            painter.add(Shape::closed_line(pts, st));
        }
        Icono::Play => {
            let pts = vec![
                egui::pos2(c.x - s * 0.45, c.y - s * 0.72),
                egui::pos2(c.x + s * 0.72, c.y),
                egui::pos2(c.x - s * 0.45, c.y + s * 0.72),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icono::Pause => {
            let w = s * 0.30;
            let h = s * 1.25;
            painter.rect_filled(
                Rect::from_center_size(egui::pos2(c.x - s * 0.34, c.y), egui::vec2(w, h)),
                Rounding::same(2.0),
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(egui::pos2(c.x + s * 0.34, c.y), egui::vec2(w, h)),
                Rounding::same(2.0),
                color,
            );
        }
        Icono::Reset => {
            let segs = 16;
            let pts: Vec<Pos2> = (0..=segs)
                .map(|i| {
                    let ang = -PI * 0.25 + (i as f32 / segs as f32) * (TAU * 0.78);
                    egui::pos2(c.x + ang.cos() * s * 0.72, c.y + ang.sin() * s * 0.72)
                })
                .collect();
            painter.add(Shape::line(pts, st));
        }
        Icono::ChevronDown => {
            let pts = vec![
                egui::pos2(c.x - s * 0.62, c.y - s * 0.25),
                egui::pos2(c.x, c.y + s * 0.38),
                egui::pos2(c.x + s * 0.62, c.y - s * 0.25),
            ];
            painter.add(Shape::line(pts, st));
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn anillo_temporizador(
    ui: &mut egui::Ui,
    pal: &Palette,
    progreso: f32,
    tiempo_txt: &str,
    etiqueta_txt: &str,
    color_arco: Color32,
    size: f32,
    time: f64,
    activo: bool,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let painter = ui.painter();
    let center = rect.center();
    let radius = size * 0.41;

    let pulse = if activo {
        0.5 + 0.5 * ((time as f32) * 3.0).sin()
    } else {
        0.2
    };

    dibujar_glow_radial(
        painter,
        center,
        size * (0.49 + 0.03 * pulse),
        Color32::from_rgba_unmultiplied(
            color_arco.r(),
            color_arco.g(),
            color_arco.b(),
            (24.0 + 30.0 * pulse) as u8,
        ),
    );

    let disc_fill = if pal.es_claro {
        Color32::from_rgba_unmultiplied(255, 255, 255, 212)
    } else {
        Color32::from_rgba_unmultiplied(10, 14, 22, 198)
    };
    painter.circle_filled(center, radius - 4.0, disc_fill);
    painter.circle_stroke(center, radius - 4.0, Stroke::new(1.0, pal.glass_rim_side));

    // Marcas de cronógrafo optimizadas (60 divisiones)
    let outer_tick = radius + size * 0.052;
    let major_col = if pal.es_claro {
        Color32::from_rgba_unmultiplied(36, 52, 78, 120)
    } else {
        Color32::from_rgba_unmultiplied(210, 224, 244, 100)
    };
    let minor_col = if pal.es_claro {
        Color32::from_rgba_unmultiplied(72, 88, 114, 44)
    } else {
        Color32::from_rgba_unmultiplied(160, 174, 196, 36)
    };
    for i in 0..60 {
        let ang = -PI * 0.5 + (i as f32 / 60.0) * TAU;
        let dir = egui::vec2(ang.cos(), ang.sin());
        let es_mayor = i % 5 == 0;
        let inner = outer_tick - if es_mayor { 7.0 } else { 3.5 };
        painter.line_segment(
            [center + dir * inner, center + dir * outer_tick],
            Stroke::new(if es_mayor { 1.3 } else { 0.8 }, if es_mayor { major_col } else { minor_col }),
        );
    }

    let track_col = if pal.es_claro {
        Color32::from_rgba_unmultiplied(36, 52, 78, 26)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 20)
    };
    painter.circle_stroke(center, radius, Stroke::new(8.0, track_col));

    let p = progreso.clamp(0.0, 1.0);
    if p > 0.004 {
        let segs = ((68.0 * p) as usize).max(2);
        let pts: Vec<Pos2> = (0..=segs)
            .map(|i| {
                let frac = i as f32 / segs as f32;
                let ang = -PI * 0.5 + frac * p * TAU;
                egui::pos2(center.x + ang.cos() * radius, center.y + ang.sin() * radius)
            })
            .collect();
        painter.add(Shape::line(
            pts.clone(),
            Stroke::new(
                14.0,
                Color32::from_rgba_unmultiplied(color_arco.r(), color_arco.g(), color_arco.b(), 44),
            ),
        ));
        if let Some(&fin) = pts.last() {
            painter.add(Shape::line(pts, Stroke::new(7.5, color_arco)));
            dibujar_glow_radial(
                painter,
                fin,
                13.0,
                Color32::from_rgba_unmultiplied(color_arco.r(), color_arco.g(), color_arco.b(), 140),
            );
            painter.circle_filled(fin, 5.0, Color32::WHITE);
        }
    }

    painter.text(
        center - egui::vec2(0.0, size * 0.045),
        egui::Align2::CENTER_CENTER,
        tiempo_txt,
        font_bold(size * 0.23),
        pal.text_primary,
    );
    painter.text(
        center + egui::vec2(0.0, size * 0.145),
        egui::Align2::CENTER_CENTER,
        etiqueta_txt,
        font_bold(size * 0.056),
        color_arco,
    );
}
