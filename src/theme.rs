use crate::models::{AjustesApp, ModoFondo, TemaAcento};
use eframe::egui::{
    self, Color32, ColorImage, FontData, FontDefinitions, FontFamily, FontId, Margin, Mesh, Pos2,
    Rect, Rounding, Sense, Shape, Stroke, TextStyle, TextureHandle, TextureOptions, Vec2,
};
use std::f32::consts::{PI, TAU};
use std::path::Path;

const ROBOTO_REGULAR: &[u8] = include_bytes!("fonts/Roboto-Regular.ttf");
const ROBOTO_BOLD: &[u8] = include_bytes!("fonts/Roboto-Bold.ttf");
const LOGO_RGBA_256: &[u8] = include_bytes!("app_logo_256.rgba");
const LOGO_DIM: usize = 256;

const FAM_BOLD: &str = "roboto_bold";

#[inline]
fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    let t = t.clamp(0.0, 1.0);
    (a as f32 + (b as f32 - a as f32) * t).round() as u8
}

#[inline]
fn lerp_col(a: Color32, b: Color32, t: f32) -> Color32 {
    Color32::from_rgb(
        lerp_u8(a.r(), b.r(), t),
        lerp_u8(a.g(), b.g(), t),
        lerp_u8(a.b(), b.b(), t),
    )
}

#[inline]
fn snap_font_pt(size: f32) -> f32 {
    let s = size.clamp(11.0, 52.0);
    if s <= 11.5 {
        11.0
    } else if s <= 12.8 {
        12.0
    } else if s <= 14.8 {
        14.0
    } else if s <= 17.5 {
        16.0
    } else if s <= 21.5 {
        20.0
    } else if s <= 26.0 {
        24.0
    } else if s <= 34.0 {
        28.0
    } else {
        48.0
    }
}

#[inline]
pub fn snap_pos(painter: &egui::Painter, pos: Pos2) -> Pos2 {
    let ppp = painter.ctx().pixels_per_point().max(1.0);
    egui::pos2((pos.x * ppp).round() / ppp, (pos.y * ppp).round() / ppp)
}

pub fn configurar_fuentes(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::empty();

    fonts.font_data.insert(
        "roboto_regular".to_owned(),
        FontData::from_static(ROBOTO_REGULAR),
    );
    fonts.font_data.insert(
        FAM_BOLD.to_owned(),
        FontData::from_static(ROBOTO_BOLD),
    );

    fonts
        .families
        .insert(FontFamily::Proportional, vec!["roboto_regular".to_owned()]);
    fonts
        .families
        .insert(FontFamily::Monospace, vec!["roboto_regular".to_owned()]);
    fonts.families.insert(
        FontFamily::Name(FAM_BOLD.into()),
        vec![FAM_BOLD.to_owned(), "roboto_regular".to_owned()],
    );

    ctx.set_fonts(fonts);
}

pub fn cargar_textura_logo(ctx: &egui::Context) -> Option<TextureHandle> {
    if LOGO_RGBA_256.len() != LOGO_DIM * LOGO_DIM * 4 {
        return None;
    }
    let img = ColorImage::from_rgba_unmultiplied([LOGO_DIM, LOGO_DIM], LOGO_RGBA_256);
    Some(ctx.load_texture("fitness_glass_logo", img, TextureOptions::LINEAR))
}

fn recortar_cuadrado_rgba(path: &Path, dim: u32) -> Option<Vec<u8>> {
    let img = image::open(path).ok()?;
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return None;
    }
    let side = w.min(h);
    let x0 = (w - side) / 2;
    let y0 = (h - side) / 2;
    let rgba = img
        .crop_imm(x0, y0, side, side)
        .resize_exact(dim, dim, image::imageops::FilterType::Triangle)
        .to_rgba8();
    Some(rgba.into_raw())
}

fn aplicar_mascara_circular(raw: &mut [u8], dim: u32) {
    let center = (dim as f32 - 1.0) * 0.5;
    let max_r = dim as f32 * 0.5 - 0.5;
    for y in 0..dim {
        let dy = y as f32 - center;
        for x in 0..dim {
            let dx = x as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let alpha = if dist <= max_r - 1.0 {
                1.0_f32
            } else if dist >= max_r + 0.5 {
                0.0_f32
            } else {
                (max_r + 0.5 - dist) / 1.5
            };
            let idx = ((y * dim + x) * 4 + 3) as usize;
            raw[idx] = ((raw[idx] as f32) * alpha).round() as u8;
        }
    }
}

fn aplicar_mascara_redondeada(raw: &mut [u8], dim: u32, radius: f32) {
    let half = dim as f32 * 0.5;
    let r = radius.clamp(0.0, half);
    let inner = half - r;
    for y in 0..dim {
        let py = (y as f32 + 0.5 - half).abs();
        for x in 0..dim {
            let px = (x as f32 + 0.5 - half).abs();
            let qx = (px - inner).max(0.0);
            let qy = (py - inner).max(0.0);
            let dist = (qx * qx + qy * qy).sqrt();
            let alpha = if dist <= r - 1.0 {
                1.0_f32
            } else if dist >= r + 0.5 {
                0.0_f32
            } else {
                (r + 0.5 - dist) / 1.5
            };
            let idx = ((y * dim + x) * 4 + 3) as usize;
            raw[idx] = ((raw[idx] as f32) * alpha).round() as u8;
        }
    }
}

pub fn procesar_y_guardar_avatar(origen: &Path, destino: &Path) -> Result<(), String> {
    let img = image::open(origen).map_err(|e| format!("No se pudo leer la imagen: {e}"))?;
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return Err("Imagen vacía o inválida".into());
    }
    let side = w.min(h);
    let x0 = (w - side) / 2;
    let y0 = (h - side) / 2;
    let rgba = img
        .crop_imm(x0, y0, side, side)
        .resize_exact(256, 256, image::imageops::FilterType::Triangle)
        .to_rgba8();
    if let Some(parent) = destino.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    rgba.save_with_format(destino, image::ImageFormat::Png)
        .map_err(|e| format!("No se pudo guardar el avatar: {e}"))
}

pub fn cargar_avatar_circular(
    ctx: &egui::Context,
    cache_key: &str,
    path: &Path,
) -> Option<TextureHandle> {
    const DIM: u32 = 160;
    let mut raw = recortar_cuadrado_rgba(path, DIM)?;
    aplicar_mascara_circular(&mut raw, DIM);
    let ci = ColorImage::from_rgba_unmultiplied([DIM as usize, DIM as usize], &raw);
    Some(ctx.load_texture(cache_key.to_owned(), ci, TextureOptions::LINEAR))
}

pub fn cargar_miniatura_cuadrada(
    ctx: &egui::Context,
    cache_key: &str,
    path: &Path,
    dim: u32,
) -> Option<TextureHandle> {
    let dim = dim.clamp(64, 256);
    let mut raw = recortar_cuadrado_rgba(path, dim)?;
    aplicar_mascara_redondeada(&mut raw, dim, dim as f32 * 0.16);
    let ci = ColorImage::from_rgba_unmultiplied([dim as usize, dim as usize], &raw);
    Some(ctx.load_texture(cache_key.to_owned(), ci, TextureOptions::LINEAR))
}

pub fn dibujar_avatar_perfil(
    painter: &egui::Painter,
    center: Pos2,
    r: f32,
    idx: usize,
    nombre: &str,
    tex: Option<&TextureHandle>,
    claro: bool,
) {
    let (ring, core, letter) = avatar_tone(idx, claro);
    painter.circle_filled(
        center + egui::vec2(0.0, 1.5),
        r + 0.5,
        Color32::from_rgba_unmultiplied(0, 0, 0, if claro { 24 } else { 70 }),
    );
    if let Some(t) = tex {
        let img_rect = Rect::from_center_size(center, egui::vec2(r * 2.0, r * 2.0));
        painter.image(
            t.id(),
            img_rect,
            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        painter.circle_stroke(center, r, Stroke::new(1.8, ring));
    } else {
        painter.circle_filled(center, r, core);
        painter.circle_stroke(center, r, Stroke::new(1.6, ring));
        let ini = nombre
            .chars()
            .next()
            .unwrap_or('U')
            .to_uppercase()
            .to_string();
        painter.text(
            snap_pos(painter, center),
            egui::Align2::CENTER_CENTER,
            ini,
            font_bold(r * 0.86),
            letter,
        );
    }
}

#[inline]
pub fn font_reg(size: f32) -> FontId {
    FontId::new(snap_font_pt(size), FontFamily::Proportional)
}

#[inline]
pub fn font_med(size: f32) -> FontId {
    font_reg(size)
}

#[inline]
pub fn font_bold(size: f32) -> FontId {
    FontId::new(snap_font_pt(size), FontFamily::Name(FAM_BOLD.into()))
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
        (TemaAcento::TitanioHielo, false) => Color32::from_rgb(126, 189, 245),
        (TemaAcento::TitanioHielo, true) => Color32::from_rgb(30, 102, 182),

        (TemaAcento::ZafiroProfundo, false) => Color32::from_rgb(76, 148, 248),
        (TemaAcento::ZafiroProfundo, true) => Color32::from_rgb(24, 88, 204),

        (TemaAcento::PlatinoPuro, false) => Color32::from_rgb(206, 215, 228),
        (TemaAcento::PlatinoPuro, true) => Color32::from_rgb(62, 74, 94),

        (TemaAcento::VioletaPrisma, false) => Color32::from_rgb(164, 128, 250),
        (TemaAcento::VioletaPrisma, true) => Color32::from_rgb(102, 58, 198),

        (TemaAcento::EsmeraldaCristal, false) => Color32::from_rgb(68, 198, 148),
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
        ModoFondo::Obsidiana => (
            Color32::from_rgb(11, 13, 18),
            Color32::from_rgb(22, 26, 35),
            Color32::from_rgb(46, 54, 70),
        ),
        ModoFondo::NegroOled => (
            Color32::from_rgb(0, 0, 0),
            Color32::from_rgb(17, 19, 25),
            Color32::from_rgb(44, 48, 60),
        ),
        ModoFondo::BlancoCristal => (
            Color32::from_rgb(240, 243, 248),
            Color32::from_rgb(255, 255, 255),
            Color32::from_rgb(210, 218, 232),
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
            Color32::from_rgb(8, 16, 31),
            Color32::from_rgb(17, 29, 52),
            Color32::from_rgb(40, 62, 100),
        ),
        ModoFondo::EsmeraldaNocturno => (
            Color32::from_rgb(8, 20, 17),
            Color32::from_rgb(16, 35, 30),
            Color32::from_rgb(38, 70, 60),
        ),
        ModoFondo::AmatistaNocturna => (
            Color32::from_rgb(18, 12, 28),
            Color32::from_rgb(31, 22, 48),
            Color32::from_rgb(66, 48, 94),
        ),
        ModoFondo::CarmesiNocturno => (
            Color32::from_rgb(26, 11, 16),
            Color32::from_rgb(43, 20, 28),
            Color32::from_rgb(84, 42, 56),
        ),
        ModoFondo::OceanoProfundo => (
            Color32::from_rgb(7, 20, 26),
            Color32::from_rgb(15, 34, 43),
            Color32::from_rgb(37, 69, 84),
        ),
        ModoFondo::CremaSuave => (
            Color32::from_rgb(245, 241, 232),
            Color32::from_rgb(255, 253, 248),
            Color32::from_rgb(222, 213, 196),
        ),
        ModoFondo::PizarraFria => (
            Color32::from_rgb(18, 24, 33),
            Color32::from_rgb(30, 38, 51),
            Color32::from_rgb(56, 70, 92),
        ),
    }
}

pub fn avatar_tone(idx: usize, claro: bool) -> (Color32, Color32, Color32) {
    if claro {
        const TONES: [(Color32, Color32, Color32); 8] = [
            (Color32::from_rgb(36, 104, 180), Color32::from_rgb(220, 234, 248), Color32::from_rgb(20, 52, 92)),
            (Color32::from_rgb(96, 68, 180), Color32::from_rgb(232, 226, 248), Color32::from_rgb(52, 34, 108)),
            (Color32::from_rgb(172, 108, 32), Color32::from_rgb(248, 236, 216), Color32::from_rgb(96, 58, 14)),
            (Color32::from_rgb(22, 132, 96), Color32::from_rgb(218, 242, 234), Color32::from_rgb(14, 74, 54)),
            (Color32::from_rgb(76, 88, 108), Color32::from_rgb(226, 232, 240), Color32::from_rgb(34, 42, 56)),
            (Color32::from_rgb(176, 48, 76), Color32::from_rgb(248, 224, 230), Color32::from_rgb(104, 26, 46)),
            (Color32::from_rgb(16, 128, 148), Color32::from_rgb(216, 240, 245), Color32::from_rgb(12, 72, 86)),
            (Color32::from_rgb(196, 76, 52), Color32::from_rgb(248, 226, 220), Color32::from_rgb(112, 36, 22)),
        ];
        TONES[idx % TONES.len()]
    } else {
        const TONES: [(Color32, Color32, Color32); 8] = [
            (Color32::from_rgb(126, 189, 245), Color32::from_rgb(22, 32, 48), Color32::from_rgb(236, 244, 252)),
            (Color32::from_rgb(170, 138, 246), Color32::from_rgb(30, 24, 48), Color32::from_rgb(240, 236, 252)),
            (Color32::from_rgb(230, 178, 96), Color32::from_rgb(38, 30, 20), Color32::from_rgb(248, 242, 232)),
            (Color32::from_rgb(80, 198, 152), Color32::from_rgb(18, 36, 30), Color32::from_rgb(232, 248, 242)),
            (Color32::from_rgb(192, 204, 222), Color32::from_rgb(30, 34, 42), Color32::from_rgb(240, 244, 250)),
            (Color32::from_rgb(230, 108, 130), Color32::from_rgb(42, 22, 28), Color32::from_rgb(250, 236, 240)),
            (Color32::from_rgb(82, 204, 224), Color32::from_rgb(16, 36, 42), Color32::from_rgb(232, 248, 252)),
            (Color32::from_rgb(242, 132, 108), Color32::from_rgb(42, 26, 22), Color32::from_rgb(252, 238, 234)),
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
            lerp_col(accent, Color32::BLACK, 0.18)
        } else {
            lerp_col(accent, Color32::WHITE, 0.22)
        };

        let (bg_solid, card_base, border_base) = fondo_swatch(modo);
        let card_factor = 0.52 + inten * 0.48;
        let glass_fill = lerp_col(bg_solid, card_base, card_factor);
        let glass_fill_elevated = if es_claro {
            lerp_col(glass_fill, Color32::WHITE, 0.50)
        } else {
            lerp_col(glass_fill, Color32::WHITE, 0.05)
        };
        let glass_fill_hero = lerp_col(glass_fill, accent, if es_claro { 0.05 } else { 0.09 });
        let glass_surface_subtle = if es_claro {
            lerp_col(glass_fill, bg_solid, 0.55)
        } else {
            lerp_col(bg_solid, card_base, 0.45)
        };
        let dock_fill = glass_fill_elevated;
        let input_fill = if es_claro {
            Color32::WHITE
        } else {
            lerp_col(bg_solid, card_base, 0.35)
        };

        let accent_glow = Color32::from_rgba_unmultiplied(
            accent.r(),
            accent.g(),
            accent.b(),
            if es_claro { 30 } else { 42 },
        );
        let accent_line = Color32::from_rgba_unmultiplied(
            accent.r(),
            accent.g(),
            accent.b(),
            if es_claro { 140 } else { 150 },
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
                glass_rim_top: border_base,
                glass_rim_side: border_base,
                glass_rim_bottom: border_base,
                glass_shadow: Color32::from_rgba_unmultiplied(24, 34, 52, 20),
                glass_shadow_soft: Color32::from_rgba_unmultiplied(24, 34, 52, 11),
                glass_shadow_deep: Color32::from_rgba_unmultiplied(24, 34, 52, 30),
                text_primary: Color32::from_rgb(18, 23, 34),
                text_secondary: Color32::from_rgb(72, 84, 104),
                text_muted: Color32::from_rgb(112, 124, 144),
                accent,
                accent_soft,
                accent_glow,
                accent_line,
                on_accent,
                success: Color32::from_rgb(20, 138, 96),
                warning: Color32::from_rgb(184, 118, 20),
                danger: Color32::from_rgb(186, 52, 70),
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
                glass_rim_top: lerp_col(border_base, Color32::WHITE, 0.12),
                glass_rim_side: border_base,
                glass_rim_bottom: lerp_col(border_base, bg_solid, 0.28),
                glass_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 62),
                glass_shadow_soft: Color32::from_rgba_unmultiplied(0, 0, 0, 32),
                glass_shadow_deep: Color32::from_rgba_unmultiplied(0, 0, 0, 96),
                text_primary: Color32::from_rgb(242, 245, 250),
                text_secondary: Color32::from_rgb(174, 185, 202),
                text_muted: Color32::from_rgb(122, 134, 154),
                accent,
                accent_soft,
                accent_glow,
                accent_line,
                on_accent,
                success: Color32::from_rgb(80, 198, 152),
                warning: Color32::from_rgb(232, 174, 84),
                danger: Color32::from_rgb(228, 98, 116),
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
    visuals.widgets.inactive.rounding = Rounding::same(12.0);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text_primary);

    visuals.widgets.hovered.bg_fill = pal.glass_fill_elevated;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, pal.accent_line);
    visuals.widgets.hovered.rounding = Rounding::same(12.0);

    visuals.widgets.active.bg_fill = pal.accent_glow;
    visuals.widgets.active.bg_stroke = Stroke::new(1.2, pal.accent);
    visuals.widgets.active.rounding = Rounding::same(12.0);

    visuals.extreme_bg_color = pal.input_fill;

    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn dibujar_glow_radial(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    if color.a() == 0 || radius <= 1.0 {
        return;
    }
    const SEGS: usize = 24;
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

pub fn dibujar_fondo_solido(
    painter: &egui::Painter,
    rect: Rect,
    time: f64,
    pal: &Palette,
    resplandor_sutil: bool,
) {
    painter.rect_filled(rect, Rounding::ZERO, pal.bg_solid);

    if resplandor_sutil {
        let t = time as f32;
        let w = rect.width();
        let h = rect.height();
        let r_base = w.max(h) * 0.48;
        let p1 = egui::pos2(
            rect.left() + w * (0.28 + 0.08 * (t * 0.14).sin()),
            rect.top() + h * (0.16 + 0.05 * (t * 0.11).cos()),
        );
        dibujar_glow_radial(
            painter,
            p1,
            r_base,
            Color32::from_rgba_unmultiplied(
                pal.accent.r(),
                pal.accent.g(),
                pal.accent.b(),
                if pal.es_claro { 16 } else { 22 },
            ),
        );
    }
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
        add_contents,
    )
}

pub fn glass_card_hero<R>(
    ui: &mut egui::Ui,
    pal: &Palette,
    rounding: f32,
    pad: Vec2,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    glass_card_custom(
        ui,
        pal,
        pal.glass_fill_hero,
        pal.accent_line,
        rounding,
        pad,
        add_contents,
    )
}

pub fn glass_card_custom<R>(
    ui: &mut egui::Ui,
    pal: &Palette,
    fill: Color32,
    border: Color32,
    rounding: f32,
    pad: Vec2,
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
    let r = Rounding::same(rounding.min(rect.height() * 0.5).min(rect.width() * 0.5));

    let bg = vec![
        Shape::rect_filled(
            rect.translate(egui::vec2(0.0, 2.5)),
            r,
            if pal.es_claro {
                pal.glass_shadow
            } else {
                pal.glass_shadow_soft
            },
        ),
        Shape::rect_filled(rect, r, fill),
    ];
    ui.painter().set(bg_slot, Shape::Vec(bg));

    ui.painter()
        .set(fg_slot, Shape::rect_stroke(rect, r, Stroke::new(1.0, border)));

    inner
}

pub fn badge_pill(ui: &mut egui::Ui, pal: &Palette, text: &str, fg: Color32, bg: Color32) {
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(99.0))
        .stroke(Stroke::new(
            0.9,
            Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 100),
        ))
        .inner_margin(Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.label(rich_bold(text, pal.fs(11.0), fg));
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
    let draw_rect = rect.shrink(press_t * 1.2);
    let painter = ui.painter();
    let r = Rounding::same((alto * 0.34).min(14.0));

    let (fill, border, text_col) = if destacado {
        let base = if press_t > 0.25 {
            pal.accent_soft
        } else {
            pal.accent
        };
        (base, base, pal.on_accent)
    } else if press_t > 0.2 || resp.hovered() {
        (pal.glass_fill_elevated, pal.accent_line, pal.text_primary)
    } else {
        (pal.glass_surface_subtle, pal.glass_rim_side, pal.text_primary)
    };

    painter.rect_filled(draw_rect, r, fill);
    painter.rect_stroke(draw_rect, r, Stroke::new(1.0, border));

    let f_sz = pal.fs(if alto >= 40.0 { 14.0 } else { 12.0 });
    let f = if destacado { font_bold(f_sz) } else { font_reg(f_sz) };
    painter.text(
        snap_pos(painter, draw_rect.center()),
        egui::Align2::CENTER_CENTER,
        texto,
        f,
        text_col,
    );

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
    let draw_rect = rect.shrink(press_t * 1.2);
    let painter = ui.painter();
    let r = Rounding::same((alto * 0.34).min(14.0));

    let (fill, border, fg) = if confirmado {
        (pal.danger, pal.danger, contrast_on(pal.danger))
    } else {
        (
            Color32::from_rgba_unmultiplied(pal.danger.r(), pal.danger.g(), pal.danger.b(), 26),
            Color32::from_rgba_unmultiplied(pal.danger.r(), pal.danger.g(), pal.danger.b(), 120),
            pal.danger,
        )
    };

    painter.rect_filled(draw_rect, r, fill);
    painter.rect_stroke(draw_rect, r, Stroke::new(1.0, border));
    let f_sz = pal.fs(if alto >= 40.0 { 14.0 } else { 12.0 });
    painter.text(
        snap_pos(painter, draw_rect.center()),
        egui::Align2::CENTER_CENTER,
        texto,
        font_reg(f_sz),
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
        Color32::from_rgb(200, 209, 224)
    } else {
        Color32::from_rgb(44, 52, 66)
    };
    let track_fill = lerp_col(off_col, pal.accent, t);
    let track_stroke = if *activo { pal.accent } else { pal.glass_rim_side };

    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(14.0), track_fill);
    painter.rect_stroke(rect, Rounding::same(14.0), Stroke::new(1.0, track_stroke));

    let x_min = rect.left() + 14.0;
    let x_max = rect.right() - 14.0;
    let knob = egui::pos2(x_min + (x_max - x_min) * t, rect.center().y);
    painter.circle_filled(knob + egui::vec2(0.0, 1.0), 10.0, pal.glass_shadow_soft);
    let knob_col = if *activo {
        pal.on_accent
    } else if pal.es_claro {
        Color32::WHITE
    } else {
        Color32::from_rgb(220, 228, 238)
    };
    painter.circle_filled(knob, 9.6, knob_col);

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
    let r = Rounding::same(14.0);

    painter.rect_filled(rect, r, bg_sw);

    let mini = Rect::from_min_max(
        egui::pos2(rect.left() + 8.0, rect.top() + 8.0),
        egui::pos2(rect.right() - 8.0, rect.top() + 30.0),
    );
    painter.rect_filled(mini, Rounding::same(7.0), card_sw);
    painter.rect_stroke(mini, Rounding::same(7.0), Stroke::new(0.8, rim_sw));

    let dot_col = if seleccionado {
        pal.accent
    } else {
        accent_swatch(
            if modo.es_claro() {
                TemaAcento::ZafiroProfundo
            } else {
                TemaAcento::TitanioHielo
            },
            modo.es_claro(),
        )
    };
    painter.rect_filled(
        Rect::from_min_size(mini.left_top() + egui::vec2(7.0, 8.0), egui::vec2(26.0, 6.0)),
        Rounding::same(3.0),
        dot_col,
    );
    painter.circle_filled(egui::pos2(mini.right() - 10.0, mini.center().y), 3.8, rim_sw);

    let title_col = if modo.es_claro() {
        Color32::from_rgb(20, 26, 38)
    } else {
        Color32::from_rgb(240, 244, 250)
    };
    let sub_col = if modo.es_claro() {
        Color32::from_rgb(90, 102, 120)
    } else {
        Color32::from_rgb(148, 160, 180)
    };

    painter.text(
        snap_pos(painter, egui::pos2(rect.left() + 10.0, rect.top() + 44.0)),
        egui::Align2::LEFT_CENTER,
        modo.nombre(),
        font_bold(pal.fs(12.0)),
        title_col,
    );
    painter.text(
        snap_pos(painter, egui::pos2(rect.left() + 10.0, rect.top() + 59.0)),
        egui::Align2::LEFT_CENTER,
        modo.subtitulo(),
        font_reg(pal.fs(11.0)),
        sub_col,
    );

    let border_col = if seleccionado { pal.accent } else { rim_sw };
    painter.rect_stroke(
        rect,
        r,
        Stroke::new(if seleccionado { 2.0 } else { 1.0 }, border_col),
    );

    if seleccionado {
        let chk = egui::pos2(rect.right() - 14.0, rect.bottom() - 14.0);
        painter.circle_filled(chk, 8.0, pal.accent);
        dibujar_icono(painter, chk, 10.0, Icono::Check, pal.on_accent);
    }

    resp
}

pub fn dibujar_logo(
    painter: &egui::Painter,
    logo_tex: Option<&TextureHandle>,
    center: Pos2,
    size: f32,
    pal: &Palette,
) {
    let rect = Rect::from_center_size(center, egui::vec2(size, size));
    let outer_r = Rounding::same(size * 0.24);

    if let Some(tex) = logo_tex {
        painter.rect_filled(
            rect.translate(egui::vec2(0.0, size * 0.04)).shrink(size * 0.04),
            outer_r,
            pal.glass_shadow_soft,
        );
        painter.image(
            tex.id(),
            rect,
            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        return;
    }

    painter.rect_filled(rect, outer_r, pal.glass_fill_elevated);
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
    ChevronDown,
    Imagen,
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
        Icono::ChevronDown => {
            let pts = vec![
                egui::pos2(c.x - s * 0.62, c.y - s * 0.25),
                egui::pos2(c.x, c.y + s * 0.38),
                egui::pos2(c.x + s * 0.62, c.y - s * 0.25),
            ];
            painter.add(Shape::line(pts, st));
        }
        Icono::Imagen => {
            let box_r = Rect::from_center_size(c, egui::vec2(s * 1.76, s * 1.44));
            painter.rect_stroke(box_r, Rounding::same(2.5), st);
            painter.circle_filled(
                egui::pos2(box_r.left() + s * 0.48, box_r.top() + s * 0.46),
                (size * 0.08).max(1.5),
                color,
            );
            let mtn = vec![
                egui::pos2(box_r.left() + s * 0.22, box_r.bottom() - s * 0.22),
                egui::pos2(box_r.left() + s * 0.78, box_r.top() + s * 0.78),
                egui::pos2(box_r.left() + s * 1.08, box_r.bottom() - s * 0.48),
                egui::pos2(box_r.right() - s * 0.20, box_r.bottom() - s * 0.22),
            ];
            painter.add(Shape::line(mtn, st));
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
        0.15
    };

    if activo {
        dibujar_glow_radial(
            painter,
            center,
            size * (0.47 + 0.02 * pulse),
            Color32::from_rgba_unmultiplied(
                color_arco.r(),
                color_arco.g(),
                color_arco.b(),
                (18.0 + 20.0 * pulse) as u8,
            ),
        );
    }

    painter.circle_filled(center, radius - 4.0, pal.glass_surface_subtle);
    painter.circle_stroke(center, radius - 4.0, Stroke::new(1.0, pal.glass_rim_side));

    let outer_tick = radius + size * 0.05;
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
            Stroke::new(
                if es_mayor { 1.3 } else { 0.8 },
                if es_mayor { major_col } else { minor_col },
            ),
        );
    }

    let track_col = if pal.es_claro {
        Color32::from_rgba_unmultiplied(36, 52, 78, 28)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 22)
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
        if let Some(&fin) = pts.last() {
            painter.add(Shape::line(pts, Stroke::new(7.5, color_arco)));
            painter.circle_filled(fin, 5.0, Color32::WHITE);
        }
    }

    painter.text(
        snap_pos(painter, center - egui::vec2(0.0, size * 0.045)),
        egui::Align2::CENTER_CENTER,
        tiempo_txt,
        font_bold(48.0),
        pal.text_primary,
    );
    painter.text(
        snap_pos(painter, center + egui::vec2(0.0, size * 0.145)),
        egui::Align2::CENTER_CENTER,
        etiqueta_txt,
        font_bold(12.0),
        color_arco,
    );
}
