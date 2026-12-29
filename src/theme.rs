use crate::models::{AjustesApp, ModoFondo, TemaAcento};
use eframe::egui::{
    self, Color32, ColorImage, FontData, FontDefinitions, FontFamily, FontId, Id, Margin, Mesh,
    Pos2, Rect, Rounding, Sense, Shape, Stroke, TextStyle, TextureHandle, TextureOptions, Vec2,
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
fn lerp_col_a(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        lerp_u8(a.r(), b.r(), t),
        lerp_u8(a.g(), b.g(), t),
        lerp_u8(a.b(), b.b(), t),
        lerp_u8(a.a(), b.a(), t),
    )
}

#[inline]
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

#[inline]
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158_f32;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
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

pub fn cargar_preview_foto(
    ctx: &egui::Context,
    cache_key: &str,
    path: &Path,
    max_dim: u32,
) -> Option<(TextureHandle, u32, u32)> {
    let img = image::open(path).ok()?;
    let (orig_w, orig_h) = (img.width(), img.height());
    if orig_w == 0 || orig_h == 0 {
        return None;
    }
    let limit = max_dim.clamp(128, 1024);
    let preview = if orig_w.max(orig_h) > limit {
        img.thumbnail(limit, limit)
    } else {
        img
    };
    let rgba = preview.to_rgba8();
    let (pw, ph) = (rgba.width() as usize, rgba.height() as usize);
    let ci = ColorImage::from_rgba_unmultiplied([pw, ph], rgba.as_raw());
    let tex = ctx.load_texture(cache_key.to_owned(), ci, TextureOptions::LINEAR);
    Some((tex, orig_w, orig_h))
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

pub fn procesar_y_guardar_avatar_encuadre(
    origen: &Path,
    destino: &Path,
    zoom: f32,
    cx: f32,
    cy: f32,
) -> Result<(), String> {
    let img = image::open(origen).map_err(|e| format!("No se pudo leer la imagen: {e}"))?;
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return Err("Imagen vacía o inválida".into());
    }
    let z = zoom.clamp(1.0, 4.0);
    let base_side = w.min(h) as f32;
    let crop_side = (base_side / z).max(1.0);
    let side_u = (crop_side.round() as u32).clamp(1, w.min(h));

    let half_nx = (side_u as f32 * 0.5) / w as f32;
    let half_ny = (side_u as f32 * 0.5) / h as f32;
    let cx_c = if half_nx >= 0.5 {
        0.5
    } else {
        cx.clamp(half_nx, 1.0 - half_nx)
    };
    let cy_c = if half_ny >= 0.5 {
        0.5
    } else {
        cy.clamp(half_ny, 1.0 - half_ny)
    };

    let x0 = (cx_c * w as f32 - side_u as f32 * 0.5)
        .round()
        .clamp(0.0, (w - side_u) as f32) as u32;
    let y0 = (cy_c * h as f32 - side_u as f32 * 0.5)
        .round()
        .clamp(0.0, (h - side_u) as f32) as u32;

    let rgba = img
        .crop_imm(x0, y0, side_u, side_u)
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

pub fn dibujar_mascara_circular_recorte(
    painter: &egui::Painter,
    vp_rect: Rect,
    circle_r: f32,
    overlay_col: Color32,
    ring_col: Color32,
    mostrar_guias: bool,
) {
    let center = vp_rect.center();
    let outer_r = vp_rect.width().max(vp_rect.height()) * 0.95;
    const SEGS: usize = 64;

    let mut mesh = Mesh::default();
    for i in 0..=SEGS {
        let ang = (i as f32 / SEGS as f32) * TAU;
        let (s, c) = ang.sin_cos();
        mesh.colored_vertex(
            egui::pos2(center.x + c * circle_r, center.y + s * circle_r),
            overlay_col,
        );
        mesh.colored_vertex(
            egui::pos2(center.x + c * outer_r, center.y + s * outer_r),
            overlay_col,
        );
    }
    for i in 0..SEGS as u32 {
        let i0 = i * 2;
        let o0 = i0 + 1;
        let i1 = i0 + 2;
        let o1 = i0 + 3;
        mesh.add_triangle(i0, o0, o1);
        mesh.add_triangle(i0, o1, i1);
    }

    let clipped = painter.with_clip_rect(vp_rect);
    clipped.add(Shape::mesh(mesh));

    if mostrar_guias {
        let gcol = Color32::from_rgba_unmultiplied(255, 255, 255, 76);
        let d = circle_r * 0.62;
        clipped.line_segment(
            [
                egui::pos2(center.x - d, center.y),
                egui::pos2(center.x + d, center.y),
            ],
            Stroke::new(0.8, gcol),
        );
        clipped.line_segment(
            [
                egui::pos2(center.x, center.y - d),
                egui::pos2(center.x, center.y + d),
            ],
            Stroke::new(0.8, gcol),
        );
    }

    clipped.circle_stroke(center, circle_r, Stroke::new(2.0, ring_col));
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
        Color32::from_rgba_unmultiplied(0, 0, 0, if claro { 24 } else { 72 }),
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
        painter.circle_stroke(center, r, Stroke::new(1.5, ring));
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
        ModoFondo::GlassOscuro => (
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

pub fn avatar_tone(idx: usize, claro: bool) -> (Color32, Color32, Color32) {
    if claro {
        const TONES: [(Color32, Color32, Color32); 8] = [
            (Color32::from_rgb(204, 108, 62), Color32::from_rgb(248, 230, 218), Color32::from_rgb(112, 52, 22)),
            (Color32::from_rgb(36, 104, 180), Color32::from_rgb(220, 234, 248), Color32::from_rgb(20, 52, 92)),
            (Color32::from_rgb(96, 68, 180), Color32::from_rgb(232, 226, 248), Color32::from_rgb(52, 34, 108)),
            (Color32::from_rgb(22, 132, 96), Color32::from_rgb(218, 242, 234), Color32::from_rgb(14, 74, 54)),
            (Color32::from_rgb(76, 88, 108), Color32::from_rgb(226, 232, 240), Color32::from_rgb(34, 42, 56)),
            (Color32::from_rgb(176, 48, 76), Color32::from_rgb(248, 224, 230), Color32::from_rgb(104, 26, 46)),
            (Color32::from_rgb(16, 128, 148), Color32::from_rgb(216, 240, 245), Color32::from_rgb(12, 72, 86)),
            (Color32::from_rgb(172, 118, 32), Color32::from_rgb(248, 236, 214), Color32::from_rgb(96, 62, 14)),
        ];
        TONES[idx % TONES.len()]
    } else {
        const TONES: [(Color32, Color32, Color32); 8] = [
            (Color32::from_rgb(240, 166, 125), Color32::from_rgb(52, 42, 38), Color32::from_rgb(252, 242, 236)),
            (Color32::from_rgb(126, 189, 245), Color32::from_rgb(32, 42, 56), Color32::from_rgb(236, 244, 252)),
            (Color32::from_rgb(174, 142, 246), Color32::from_rgb(40, 34, 56), Color32::from_rgb(240, 236, 252)),
            (Color32::from_rgb(84, 202, 154), Color32::from_rgb(26, 44, 38), Color32::from_rgb(232, 248, 242)),
            (Color32::from_rgb(200, 208, 222), Color32::from_rgb(44, 48, 56), Color32::from_rgb(242, 244, 248)),
            (Color32::from_rgb(234, 110, 132), Color32::from_rgb(52, 30, 36), Color32::from_rgb(250, 236, 240)),
            (Color32::from_rgb(86, 204, 224), Color32::from_rgb(26, 44, 50), Color32::from_rgb(232, 248, 252)),
            (Color32::from_rgb(234, 188, 102), Color32::from_rgb(50, 42, 28), Color32::from_rgb(250, 244, 232)),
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

pub fn aplicar_visuales(ctx: &egui::Context, p: &Palette) {
    let mut style = (*ctx.style()).clone();

    style.text_styles.insert(TextStyle::Small, font_reg(p.fs(11.5)));
    style.text_styles.insert(TextStyle::Body, font_reg(p.fs(14.0)));
    style.text_styles.insert(TextStyle::Button, font_bold(p.fs(14.0)));
    style.text_styles.insert(TextStyle::Monospace, font_reg(p.fs(13.0)));
    style.text_styles.insert(TextStyle::Heading, font_bold(p.fs(20.0)));

    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    style.spacing.interact_size = egui::vec2(36.0, 36.0);
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    style.spacing.scroll.bar_width = 4.0;
    style.spacing.scroll.floating_width = 4.0;
    style.spacing.scroll.handle_min_length = 26.0;

    let mut vis = if p.es_claro {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };

    vis.panel_fill = Color32::TRANSPARENT;
    vis.window_fill = p.glass_fill_elevated;
    vis.extreme_bg_color = p.input_fill;
    vis.faint_bg_color = p.glass_surface_subtle;
    vis.override_text_color = Some(p.text_primary);
    vis.window_rounding = Rounding::same(22.0);
    vis.menu_rounding = Rounding::same(14.0);
    vis.window_stroke = Stroke::new(1.0, p.glass_rim_top);
    vis.window_shadow = egui::epaint::Shadow::NONE;
    vis.popup_shadow = egui::epaint::Shadow::NONE;

    vis.selection.bg_fill = Color32::from_rgba_unmultiplied(
        p.accent.r(),
        p.accent.g(),
        p.accent.b(),
        if p.es_claro { 64 } else { 88 },
    );
    vis.selection.stroke = Stroke::new(1.0, p.accent);

    vis.widgets.noninteractive.bg_fill = p.glass_fill;
    vis.widgets.noninteractive.weak_bg_fill = p.glass_surface_subtle;
    vis.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.glass_rim_side);
    vis.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_primary);
    vis.widgets.noninteractive.rounding = Rounding::same(16.0);

    vis.widgets.inactive.bg_fill = p.pill_idle_bg;
    vis.widgets.inactive.weak_bg_fill = p.pill_idle_bg;
    vis.widgets.inactive.bg_stroke = Stroke::new(1.0, p.glass_rim_side);
    vis.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);
    vis.widgets.inactive.rounding = Rounding::same(14.0);

    vis.widgets.hovered.bg_fill = lerp_col(p.pill_idle_bg, p.accent, 0.14);
    vis.widgets.hovered.weak_bg_fill = lerp_col(p.pill_idle_bg, p.accent, 0.12);
    vis.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent_line);
    vis.widgets.hovered.fg_stroke = Stroke::new(1.2, p.text_primary);
    vis.widgets.hovered.rounding = Rounding::same(14.0);

    vis.widgets.active.bg_fill = lerp_col(p.pill_idle_bg, p.accent, 0.24);
    vis.widgets.active.weak_bg_fill = lerp_col(p.pill_idle_bg, p.accent, 0.22);
    vis.widgets.active.bg_stroke = Stroke::new(1.2, p.accent);
    vis.widgets.active.fg_stroke = Stroke::new(1.5, p.text_primary);
    vis.widgets.active.rounding = Rounding::same(14.0);

    style.visuals = vis;
    ctx.set_style(style);
}

pub fn dibujar_fondo(painter: &egui::Painter, rect: Rect, p: &Palette, animar: bool, t: f64) {
    painter.rect_filled(rect, Rounding::ZERO, p.bg_solid);

    let (dx1, dy1, dx2, dy2) = if animar {
        let tf = t as f32;
        (
            (tf * 0.42).sin() * 24.0,
            (tf * 0.31).cos() * 18.0,
            (tf * 0.35 + 1.4).cos() * 20.0,
            (tf * 0.29 + 0.7).sin() * 22.0,
        )
    } else {
        (0.0, 0.0, 0.0, 0.0)
    };

    let alpha_main = if p.es_claro { 14 } else { 18 };
    let alpha_sec = if p.es_claro { 9 } else { 11 };

    let c1 = egui::pos2(rect.left() + rect.width() * 0.22 + dx1, rect.top() + 110.0 + dy1);
    let r1 = rect.width().max(320.0) * 0.78;
    painter.circle_filled(
        c1,
        r1,
        Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), alpha_sec),
    );
    painter.circle_filled(
        c1,
        r1 * 0.56,
        Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), alpha_main),
    );

    let cool = if p.es_claro {
        lerp_col(p.accent, Color32::from_rgb(130, 155, 200), 0.60)
    } else {
        lerp_col(p.accent, Color32::from_rgb(80, 108, 162), 0.65)
    };
    let c2 = egui::pos2(
        rect.right() - rect.width() * 0.14 + dx2,
        rect.bottom() - rect.height() * 0.22 + dy2,
    );
    let r2 = rect.width().max(300.0) * 0.68;
    painter.circle_filled(
        c2,
        r2,
        Color32::from_rgba_unmultiplied(cool.r(), cool.g(), cool.b(), alpha_sec),
    );
    painter.circle_filled(
        c2,
        r2 * 0.50,
        Color32::from_rgba_unmultiplied(cool.r(), cool.g(), cool.b(), alpha_main),
    );

    if animar {
        painter.ctx().request_repaint();
    }
}

#[allow(dead_code)]
pub fn pintar_sombra_tarjeta(painter: &egui::Painter, rect: Rect, radius: f32, p: &Palette) {
    painter.rect_filled(
        rect.translate(egui::vec2(0.0, 5.0)),
        Rounding::same(radius + 1.0),
        p.glass_shadow_soft,
    );
    painter.rect_filled(
        rect.translate(egui::vec2(0.0, 2.0)),
        Rounding::same(radius),
        p.glass_shadow,
    );
}

pub fn glass_card(p: &Palette, radius: f32) -> egui::Frame {
    egui::Frame::none()
        .fill(p.glass_fill)
        .stroke(Stroke::new(1.0, p.glass_rim_side))
        .rounding(Rounding::same(radius))
        .inner_margin(Margin::symmetric(14.0, 12.0))
}

pub fn glass_card_hero(p: &Palette, radius: f32) -> egui::Frame {
    egui::Frame::none()
        .fill(p.glass_fill_hero)
        .stroke(Stroke::new(1.1, p.accent_line))
        .rounding(Rounding::same(radius))
        .inner_margin(Margin::symmetric(16.0, 14.0))
}

#[allow(dead_code)]
pub fn glass_card_elevated(p: &Palette, radius: f32) -> egui::Frame {
    egui::Frame::none()
        .fill(p.glass_fill_elevated)
        .stroke(Stroke::new(1.0, p.glass_rim_top))
        .rounding(Rounding::same(radius))
        .inner_margin(Margin::symmetric(15.0, 13.0))
}

pub fn glass_card_subtle(p: &Palette, radius: f32) -> egui::Frame {
    egui::Frame::none()
        .fill(p.glass_surface_subtle)
        .stroke(Stroke::new(1.0, p.glass_rim_bottom))
        .rounding(Rounding::same(radius))
        .inner_margin(Margin::symmetric(12.0, 10.0))
}

pub fn divisor_suave(ui: &mut egui::Ui, p: &Palette) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 8.0), Sense::hover());
    let y = rect.center().y;
    let col = Color32::from_rgba_unmultiplied(
        p.glass_rim_side.r(),
        p.glass_rim_side.g(),
        p.glass_rim_side.b(),
        if p.es_claro { 170 } else { 115 },
    );
    ui.painter().line_segment(
        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
        Stroke::new(1.0, col),
    );
}

pub fn titulo_seccion(ui: &mut egui::Ui, p: &Palette, titulo: &str, subtitulo: Option<&str>) {
    ui.label(rich_bold(titulo, p.fs(16.5), p.text_primary));
    if let Some(sub) = subtitulo {
        ui.add_space(1.0);
        ui.label(rich_reg(sub, p.fs(12.2), p.text_secondary));
    }
    ui.add_space(4.0);
}

pub fn badge_pill(ui: &mut egui::Ui, p: &Palette, texto: &str, fg: Color32, bg: Color32) {
    let font = font_bold(p.fs(11.0));
    let galley = ui.painter().layout_no_wrap(texto.to_owned(), font.clone(), fg);
    let size = egui::vec2(galley.size().x + 16.0, galley.size().y + 7.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter()
        .rect_filled(rect, Rounding::same(rect.height() * 0.5), bg);
    ui.painter().text(
        snap_pos(ui.painter(), rect.center()),
        egui::Align2::CENTER_CENTER,
        texto,
        font,
        fg,
    );
}

fn dibujar_boton_capsula(
    ui: &mut egui::Ui,
    rect: Rect,
    resp: &egui::Response,
    texto: &str,
    bg_base: Color32,
    fg: Color32,
    border_col: Color32,
    alto_font: f32,
    animar: bool,
) {
    let press_t = if animar {
        ease_out_cubic(ui.ctx().animate_bool_with_time(
            resp.id.with("press"),
            resp.is_pointer_button_down_on(),
            0.12,
        ))
    } else if resp.is_pointer_button_down_on() {
        1.0
    } else {
        0.0
    };

    let draw_rect = rect.shrink(press_t * 1.4);
    let bg = lerp_col_a(bg_base, lerp_col(bg_base, Color32::WHITE, 0.14), press_t * 0.55);
    let r = draw_rect.height() * 0.5;
    ui.painter().rect_filled(draw_rect, Rounding::same(r), bg);
    if border_col.a() > 0 {
        ui.painter()
            .rect_stroke(draw_rect, Rounding::same(r), Stroke::new(1.0, border_col));
    }
    ui.painter().text(
        snap_pos(ui.painter(), draw_rect.center()),
        egui::Align2::CENTER_CENTER,
        texto,
        font_bold(alto_font),
        fg,
    );
}

pub fn btn_acento(
    ui: &mut egui::Ui,
    p: &Palette,
    texto: &str,
    alto: f32,
    ancho: f32,
    animar: bool,
) -> egui::Response {
    let w = if ancho <= 0.0 {
        ui.available_width().max(80.0)
    } else {
        ancho
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, alto), Sense::click());
    dibujar_boton_capsula(
        ui,
        rect,
        &resp,
        texto,
        p.accent,
        p.on_accent,
        Color32::TRANSPARENT,
        p.fs(14.0),
        animar,
    );
    resp
}

pub fn btn_suave(
    ui: &mut egui::Ui,
    p: &Palette,
    texto: &str,
    alto: f32,
    ancho: f32,
    animar: bool,
) -> egui::Response {
    let w = if ancho <= 0.0 {
        ui.available_width().max(80.0)
    } else {
        ancho
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, alto), Sense::click());
    dibujar_boton_capsula(
        ui,
        rect,
        &resp,
        texto,
        p.pill_idle_bg,
        p.text_primary,
        p.glass_rim_side,
        p.fs(13.5),
        animar,
    );
    resp
}

pub fn btn_peligro(
    ui: &mut egui::Ui,
    p: &Palette,
    texto: &str,
    alto: f32,
    ancho: f32,
    animar: bool,
) -> egui::Response {
    let w = if ancho <= 0.0 {
        ui.available_width().max(80.0)
    } else {
        ancho
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, alto), Sense::click());
    let bg = Color32::from_rgba_unmultiplied(
        p.danger.r(),
        p.danger.g(),
        p.danger.b(),
        if p.es_claro { 225 } else { 215 },
    );
    let fg = Color32::from_rgb(252, 248, 248);
    dibujar_boton_capsula(
        ui,
        rect,
        &resp,
        texto,
        bg,
        fg,
        Color32::TRANSPARENT,
        p.fs(13.8),
        animar,
    );
    resp
}

pub fn btn_pill_activo(
    ui: &mut egui::Ui,
    p: &Palette,
    texto: &str,
    activo: bool,
    alto: f32,
    ancho: f32,
    animar: bool,
) -> egui::Response {
    let w = if ancho <= 0.0 {
        let g = ui
            .painter()
            .layout_no_wrap(texto.to_owned(), font_bold(p.fs(13.0)), p.text_primary);
        (g.size().x + 26.0).max(58.0)
    } else {
        ancho
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, alto), Sense::click());
    let act_t = if animar {
        ease_in_out(ui.ctx().animate_bool_with_time(resp.id.with("act"), activo, 0.20))
    } else if activo {
        1.0
    } else {
        0.0
    };
    let bg = lerp_col(p.pill_idle_bg, p.pill_active_bg, act_t);
    let fg = lerp_col(p.text_secondary, p.pill_active_fg, act_t);
    let border = lerp_col_a(p.glass_rim_side, Color32::TRANSPARENT, act_t);
    dibujar_boton_capsula(ui, rect, &resp, texto, bg, fg, border, p.fs(13.0), animar);
    resp
}

#[allow(dead_code)]
pub fn btn_fantasma(
    ui: &mut egui::Ui,
    p: &Palette,
    texto: &str,
    color: Color32,
    alto: f32,
) -> egui::Response {
    let font = font_bold(p.fs(13.2));
    let galley = ui
        .painter()
        .layout_no_wrap(texto.to_owned(), font.clone(), color);
    let w = galley.size().x + 18.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, alto), Sense::click());
    if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(
            rect,
            Rounding::same(alto * 0.5),
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28),
        );
    }
    ui.painter().text(
        snap_pos(ui.painter(), rect.center()),
        egui::Align2::CENTER_CENTER,
        texto,
        font,
        color,
    );
    resp
}

pub fn chip_compacto(
    ui: &mut egui::Ui,
    p: &Palette,
    texto: &str,
    activo: bool,
    animar: bool,
) -> egui::Response {
    btn_pill_activo(ui, p, texto, activo, 32.0, 0.0, animar)
}

pub fn toggle_glass(
    ui: &mut egui::Ui,
    p: &Palette,
    id_salt: impl std::hash::Hash,
    valor: &mut bool,
    animar: bool,
) -> bool {
    let id = ui.make_persistent_id(id_salt);
    let size = egui::vec2(48.0, 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let mut changed = false;
    if resp.clicked() {
        *valor = !*valor;
        changed = true;
    }

    let t = if animar {
        ease_in_out(ui.ctx().animate_bool_with_time(id.with("sw"), *valor, 0.20))
    } else if *valor {
        1.0
    } else {
        0.0
    };

    let track_col = lerp_col(p.track_idle, p.accent, t);
    let rim_col = lerp_col_a(p.glass_rim_side, p.accent_soft, t * 0.7);
    let r = rect.height() * 0.5;
    ui.painter()
        .rect_filled(rect, Rounding::same(r), track_col);
    ui.painter()
        .rect_stroke(rect, Rounding::same(r), Stroke::new(1.0, rim_col));

    let knob_r = r - 3.6;
    let kx = rect.left() + r + t * (rect.width() - rect.height());
    let kc = egui::pos2(kx, rect.center().y);
    ui.painter().circle_filled(
        kc + egui::vec2(0.0, 1.2),
        knob_r,
        Color32::from_rgba_unmultiplied(0, 0, 0, 58),
    );
    ui.painter()
        .circle_filled(kc, knob_r, Color32::from_rgb(249, 250, 252));
    changed
}

fn btn_paso_slider(
    ui: &mut egui::Ui,
    p: &Palette,
    icono: Icono,
    habilitado: bool,
    animar: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), Sense::click());
    let press_t = if animar && habilitado {
        ease_out_cubic(ui.ctx().animate_bool_with_time(
            resp.id.with("step_p"),
            resp.is_pointer_button_down_on(),
            0.10,
        ))
    } else {
        0.0
    };
    let dr = rect.shrink(press_t * 1.4);
    let bg = if !habilitado {
        p.glass_surface_subtle
    } else {
        lerp_col(p.pill_idle_bg, p.accent, press_t * 0.35)
    };
    let fg = if habilitado {
        p.text_primary
    } else {
        p.text_muted
    };
    ui.painter()
        .rect_filled(dr, Rounding::same(dr.height() * 0.5), bg);
    ui.painter()
        .rect_stroke(dr, Rounding::same(dr.height() * 0.5), Stroke::new(1.0, p.glass_rim_side));
    dibujar_icono(ui.painter(), icono, dr.center(), 13.0, fg, 2.0);
    resp
}

// Slider táctil seguro: la pista NO reacciona a toques ni scrolls accidentales.
// Solo se mueve pulsando - / + o arrastrando horizontalmente desde la perilla.
pub fn slider_seguro_u32(
    ui: &mut egui::Ui,
    p: &Palette,
    id_salt: impl std::hash::Hash,
    valor: &mut u32,
    min: u32,
    max: u32,
    step: u32,
    sufijo: &str,
    animar: bool,
) -> bool {
    let base_id = ui.make_persistent_id(id_salt);
    let st = step.max(1);
    let total_w = ui.available_width().max(150.0);
    let row_h = 36.0;
    let val_w = if sufijo.is_empty() { 42.0 } else { 58.0 };
    let btn_w = 32.0;
    let gap = 7.0;
    let track_box_w = (total_w - btn_w * 2.0 - val_w - gap * 3.0).max(60.0);

    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;

        let puede_bajar = *valor > min;
        if btn_paso_slider(ui, p, Icono::Menos, puede_bajar, animar).clicked() && puede_bajar {
            *valor = valor.saturating_sub(st).max(min);
            changed = true;
        }

        let (track_area, _) =
            ui.allocate_exact_size(egui::vec2(track_box_w, row_h), Sense::hover());
        let pad_x = 11.0;
        let track_left = track_area.left() + pad_x;
        let track_right = (track_area.right() - pad_x).max(track_left + 12.0);
        let track_w = track_right - track_left;
        let cy = track_area.center().y;

        let span = max.saturating_sub(min) as f32;
        let target_frac = if span <= 0.0 {
            1.0
        } else {
            ((*valor).clamp(min, max) - min) as f32 / span
        };

        let lock_id = base_id.with("lock");
        let origin_id = base_id.with("origin");
        let knob_id = base_id.with("knob");
        let prev_lock = ui.ctx().data(|d| d.get_temp::<u8>(lock_id)).unwrap_or(0);

        let disp_frac = if animar && prev_lock != 1 {
            ui.ctx()
                .animate_value_with_time(base_id.with("frac"), target_frac, 0.14)
        } else {
            target_frac
        };

        let knob_x = track_left + disp_frac.clamp(0.0, 1.0) * track_w;
        let knob_center = egui::pos2(knob_x, cy);
        let knob_hit = Rect::from_center_size(knob_center, egui::vec2(38.0, 38.0));
        let knob_resp = ui.interact(knob_hit, knob_id, Sense::drag());

        let mut lock_state = prev_lock;
        if knob_resp.drag_started() {
            lock_state = 0;
            ui.ctx().data_mut(|d| {
                d.insert_temp(lock_id, 0_u8);
                if let Some(pos) = knob_resp.interact_pointer_pos() {
                    d.insert_temp(origin_id, pos);
                }
            });
        }

        if knob_resp.dragged() {
            if let (Some(origin), Some(curr)) = (
                ui.ctx().data(|d| d.get_temp::<Pos2>(origin_id)),
                knob_resp.interact_pointer_pos(),
            ) {
                let dx = curr.x - origin.x;
                let dy = curr.y - origin.y;
                if lock_state == 0 {
                    if dx.abs() >= 7.0 && dx.abs() > dy.abs() * 1.25 {
                        lock_state = 1;
                    } else if dy.abs() >= 7.0 && dy.abs() >= dx.abs() {
                        lock_state = 2;
                    }
                    ui.ctx().data_mut(|d| d.insert_temp(lock_id, lock_state));
                }
                if lock_state == 1 && span > 0.0 {
                    let nf = ((curr.x - track_left) / track_w).clamp(0.0, 1.0);
                    let raw = min as f32 + nf * span;
                    let steps = ((raw - min as f32) / st as f32).round() as i64;
                    let nuevo = (min as i64 + steps * st as i64).clamp(min as i64, max as i64) as u32;
                    if nuevo != *valor {
                        *valor = nuevo;
                        changed = true;
                    }
                }
            }
        } else if lock_state != 0 {
            lock_state = 0;
            ui.ctx().data_mut(|d| d.insert_temp(lock_id, 0_u8));
        }

        let active_t = if animar {
            ease_out_cubic(
                ui.ctx()
                    .animate_bool_with_time(base_id.with("act_g"), lock_state == 1, 0.12),
            )
        } else if lock_state == 1 {
            1.0
        } else {
            0.0
        };

        let track_h = 5.0;
        let bg_track = Rect::from_min_max(
            egui::pos2(track_left, cy - track_h * 0.5),
            egui::pos2(track_right, cy + track_h * 0.5),
        );
        ui.painter()
            .rect_filled(bg_track, Rounding::same(track_h * 0.5), p.track_idle);

        let cur_kx = track_left + disp_frac.clamp(0.0, 1.0) * track_w;
        if cur_kx > track_left + 1.0 {
            let fill_track = Rect::from_min_max(
                egui::pos2(track_left, cy - track_h * 0.5),
                egui::pos2(cur_kx, cy + track_h * 0.5),
            );
            ui.painter()
                .rect_filled(fill_track, Rounding::same(track_h * 0.5), p.accent);
        }

        let draw_kc = egui::pos2(cur_kx, cy);
        if active_t > 0.01 {
            ui.painter().circle_filled(
                draw_kc,
                16.0 * (0.85 + 0.15 * active_t),
                Color32::from_rgba_unmultiplied(
                    p.accent.r(),
                    p.accent.g(),
                    p.accent.b(),
                    (58.0 * active_t).round() as u8,
                ),
            );
        }
        let kr = 8.6 + active_t * 2.0;
        ui.painter().circle_filled(
            draw_kc + egui::vec2(0.0, 1.4),
            kr,
            Color32::from_rgba_unmultiplied(0, 0, 0, 62),
        );
        ui.painter()
            .circle_filled(draw_kc, kr, Color32::from_rgb(249, 250, 252));
        ui.painter().circle_stroke(
            draw_kc,
            kr,
            Stroke::new(1.2, lerp_col(p.glass_rim_side, p.accent, active_t)),
        );

        let puede_subir = *valor < max;
        if btn_paso_slider(ui, p, Icono::Mas, puede_subir, animar).clicked() && puede_subir {
            *valor = valor.saturating_add(st).min(max);
            changed = true;
        }

        let txt = if sufijo.is_empty() {
            format!("{}", *valor)
        } else {
            format!("{}{}", *valor, sufijo)
        };
        let (vrect, _) = ui.allocate_exact_size(egui::vec2(val_w, row_h), Sense::hover());
        ui.painter().text(
            snap_pos(ui.painter(), vrect.right_center()),
            egui::Align2::RIGHT_CENTER,
            txt,
            font_bold(p.fs(13.2)),
            p.text_primary,
        );
    });
    changed
}

pub fn slider_seguro_f32(
    ui: &mut egui::Ui,
    p: &Palette,
    id_salt: impl std::hash::Hash,
    valor: &mut f32,
    min: f32,
    max: f32,
    step: f32,
    texto_valor: &str,
    animar: bool,
) -> bool {
    let base_id = ui.make_persistent_id(id_salt);
    let st = if step > 0.0001 { step } else { 0.05 };
    let total_w = ui.available_width().max(150.0);
    let row_h = 36.0;
    let val_w = if texto_valor.is_empty() { 0.0 } else { 54.0 };
    let btn_w = 32.0;
    let gap = 7.0;
    let extra_gap = if val_w > 0.0 { gap } else { 0.0 };
    let track_box_w = (total_w - btn_w * 2.0 - val_w - gap * 2.0 - extra_gap).max(60.0);

    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;

        let puede_bajar = *valor > min + 0.0005;
        if btn_paso_slider(ui, p, Icono::Menos, puede_bajar, animar).clicked() && puede_bajar {
            let n = (*valor - st).max(min);
            if (n - *valor).abs() > 0.0001 {
                *valor = n;
                changed = true;
            }
        }

        let (track_area, _) =
            ui.allocate_exact_size(egui::vec2(track_box_w, row_h), Sense::hover());
        let pad_x = 11.0;
        let track_left = track_area.left() + pad_x;
        let track_right = (track_area.right() - pad_x).max(track_left + 12.0);
        let track_w = track_right - track_left;
        let cy = track_area.center().y;

        let span = (max - min).max(0.0);
        let target_frac = if span <= 0.0001 {
            1.0
        } else {
            ((*valor).clamp(min, max) - min) / span
        };

        let lock_id = base_id.with("lock");
        let origin_id = base_id.with("origin");
        let knob_id = base_id.with("knob");
        let prev_lock = ui.ctx().data(|d| d.get_temp::<u8>(lock_id)).unwrap_or(0);

        let disp_frac = if animar && prev_lock != 1 {
            ui.ctx()
                .animate_value_with_time(base_id.with("frac"), target_frac, 0.14)
        } else {
            target_frac
        };

        let knob_x = track_left + disp_frac.clamp(0.0, 1.0) * track_w;
        let knob_center = egui::pos2(knob_x, cy);
        let knob_hit = Rect::from_center_size(knob_center, egui::vec2(38.0, 38.0));
        let knob_resp = ui.interact(knob_hit, knob_id, Sense::drag());

        let mut lock_state = prev_lock;
        if knob_resp.drag_started() {
            lock_state = 0;
            ui.ctx().data_mut(|d| {
                d.insert_temp(lock_id, 0_u8);
                if let Some(pos) = knob_resp.interact_pointer_pos() {
                    d.insert_temp(origin_id, pos);
                }
            });
        }

        if knob_resp.dragged() {
            if let (Some(origin), Some(curr)) = (
                ui.ctx().data(|d| d.get_temp::<Pos2>(origin_id)),
                knob_resp.interact_pointer_pos(),
            ) {
                let dx = curr.x - origin.x;
                let dy = curr.y - origin.y;
                if lock_state == 0 {
                    if dx.abs() >= 7.0 && dx.abs() > dy.abs() * 1.25 {
                        lock_state = 1;
                    } else if dy.abs() >= 7.0 && dy.abs() >= dx.abs() {
                        lock_state = 2;
                    }
                    ui.ctx().data_mut(|d| d.insert_temp(lock_id, lock_state));
                }
                if lock_state == 1 && span > 0.0001 {
                    let nf = ((curr.x - track_left) / track_w).clamp(0.0, 1.0);
                    let raw = min + nf * span;
                    let steps = ((raw - min) / st).round();
                    let nuevo = (min + steps * st).clamp(min, max);
                    if (nuevo - *valor).abs() > 0.0001 {
                        *valor = nuevo;
                        changed = true;
                    }
                }
            }
        } else if lock_state != 0 {
            lock_state = 0;
            ui.ctx().data_mut(|d| d.insert_temp(lock_id, 0_u8));
        }

        let active_t = if animar {
            ease_out_cubic(
                ui.ctx()
                    .animate_bool_with_time(base_id.with("act_g"), lock_state == 1, 0.12),
            )
        } else if lock_state == 1 {
            1.0
        } else {
            0.0
        };

        let track_h = 5.0;
        let bg_track = Rect::from_min_max(
            egui::pos2(track_left, cy - track_h * 0.5),
            egui::pos2(track_right, cy + track_h * 0.5),
        );
        ui.painter()
            .rect_filled(bg_track, Rounding::same(track_h * 0.5), p.track_idle);

        let cur_kx = track_left + disp_frac.clamp(0.0, 1.0) * track_w;
        if cur_kx > track_left + 1.0 {
            let fill_track = Rect::from_min_max(
                egui::pos2(track_left, cy - track_h * 0.5),
                egui::pos2(cur_kx, cy + track_h * 0.5),
            );
            ui.painter()
                .rect_filled(fill_track, Rounding::same(track_h * 0.5), p.accent);
        }

        let draw_kc = egui::pos2(cur_kx, cy);
        if active_t > 0.01 {
            ui.painter().circle_filled(
                draw_kc,
                16.0 * (0.85 + 0.15 * active_t),
                Color32::from_rgba_unmultiplied(
                    p.accent.r(),
                    p.accent.g(),
                    p.accent.b(),
                    (58.0 * active_t).round() as u8,
                ),
            );
        }
        let kr = 8.6 + active_t * 2.0;
        ui.painter().circle_filled(
            draw_kc + egui::vec2(0.0, 1.4),
            kr,
            Color32::from_rgba_unmultiplied(0, 0, 0, 62),
        );
        ui.painter()
            .circle_filled(draw_kc, kr, Color32::from_rgb(249, 250, 252));
        ui.painter().circle_stroke(
            draw_kc,
            kr,
            Stroke::new(1.2, lerp_col(p.glass_rim_side, p.accent, active_t)),
        );

        let puede_subir = *valor < max - 0.0005;
        if btn_paso_slider(ui, p, Icono::Mas, puede_subir, animar).clicked() && puede_subir {
            let n = (*valor + st).min(max);
            if (n - *valor).abs() > 0.0001 {
                *valor = n;
                changed = true;
            }
        }

        if val_w > 0.0 {
            let (vrect, _) = ui.allocate_exact_size(egui::vec2(val_w, row_h), Sense::hover());
            ui.painter().text(
                snap_pos(ui.painter(), vrect.right_center()),
                egui::Align2::RIGHT_CENTER,
                texto_valor,
                font_bold(p.fs(13.0)),
                p.text_primary,
            );
        }
    });
    changed
}

// Campo táctil que abre el teclado real de Android vía MainActivity.solicitarTexto()
pub fn campo_texto_nativo(
    ui: &mut egui::Ui,
    p: &Palette,
    valor: &str,
    placeholder: &str,
    alto: f32,
) -> egui::Response {
    let w = ui.available_width().max(120.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, alto), Sense::click());
    let down = resp.is_pointer_button_down_on();
    let bg = if down {
        lerp_col(p.input_fill, p.accent, 0.08)
    } else {
        p.input_fill
    };
    let border = if down { p.accent } else { p.glass_rim_side };

    ui.painter().rect_filled(rect, Rounding::same(14.0), bg);
    ui.painter()
        .rect_stroke(rect, Rounding::same(14.0), Stroke::new(1.1, border));

    let text_clip = Rect::from_min_max(
        egui::pos2(rect.left() + 14.0, rect.top() + 2.0),
        egui::pos2(rect.right() - 40.0, rect.bottom() - 2.0),
    );
    let vacio = valor.trim().is_empty();
    let mostrado = if vacio { placeholder } else { valor.trim() };
    let tcol = if vacio { p.text_muted } else { p.text_primary };

    ui.painter().with_clip_rect(text_clip).text(
        snap_pos(ui.painter(), egui::pos2(text_clip.left(), rect.center().y)),
        egui::Align2::LEFT_CENTER,
        mostrado,
        font_reg(p.fs(14.5)),
        tcol,
    );

    dibujar_icono(
        ui.painter(),
        Icono::Editar,
        egui::pos2(rect.right() - 21.0, rect.center().y),
        15.0,
        p.accent,
        1.7,
    );
    resp
}

pub fn barra_progreso(
    ui: &mut egui::Ui,
    p: &Palette,
    frac: f32,
    alto: f32,
    color_lleno: Color32,
    id_salt: impl std::hash::Hash,
    animar: bool,
) {
    let w = ui.available_width().max(40.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, alto), Sense::hover());
    let target = frac.clamp(0.0, 1.0);
    let disp = if animar {
        ui.ctx()
            .animate_value_with_time(ui.make_persistent_id(id_salt), target, 0.28)
    } else {
        target
    };
    let r = alto * 0.5;
    ui.painter()
        .rect_filled(rect, Rounding::same(r), p.track_idle);
    if disp > 0.01 {
        let fill_w = (rect.width() * disp).max(alto.min(rect.width()));
        let fill_r = Rect::from_min_size(rect.min, egui::vec2(fill_w, alto));
        ui.painter()
            .rect_filled(fill_r, Rounding::same(r), color_lleno);
    }
}

pub fn anillo_progreso(
    painter: &egui::Painter,
    center: Pos2,
    r: f32,
    grosor: f32,
    frac: f32,
    color_pista: Color32,
    color_arco: Color32,
) {
    painter.circle_stroke(center, r, Stroke::new(grosor, color_pista));
    let f = frac.clamp(0.0, 1.0);
    if f <= 0.004 {
        return;
    }
    let segs = ((f * 72.0).ceil() as usize).max(4);
    let start = -PI * 0.5;
    let sweep = f * TAU;
    let mut pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let ang = start + sweep * (i as f32 / segs as f32);
        let (s, c) = ang.sin_cos();
        pts.push(egui::pos2(center.x + c * r, center.y + s * r));
    }
    painter.add(Shape::line(pts.clone(), Stroke::new(grosor, color_arco)));
    if let (Some(&first), Some(&last)) = (pts.first(), pts.last()) {
        painter.circle_filled(first, grosor * 0.5, color_arco);
        painter.circle_filled(last, grosor * 0.5, color_arco);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Icono {
    Inicio,
    Entrenar,
    Plan,
    Catalogo,
    Perfil,
    Ajustes,
    Play,
    Pause,
    Reset,
    Check,
    Mas,
    Menos,
    Cerrar,
    Editar,
    Camara,
    Basura,
    FlechaDer,
    FlechaIzq,
    Fuego,
    Reloj,
    Trofeo,
    Advertencia,
}

pub fn dibujar_icono(
    painter: &egui::Painter,
    icono: Icono,
    c: Pos2,
    sz: f32,
    col: Color32,
    grosor: f32,
) {
    let r = sz * 0.48;
    let st = Stroke::new(grosor, col);
    match icono {
        Icono::Inicio => {
            let pts = vec![
                egui::pos2(c.x - r, c.y - r * 0.08),
                egui::pos2(c.x, c.y - r * 0.92),
                egui::pos2(c.x + r, c.y - r * 0.08),
            ];
            painter.add(Shape::line(pts, st));
            let body = vec![
                egui::pos2(c.x - r * 0.68, c.y - r * 0.22),
                egui::pos2(c.x - r * 0.68, c.y + r * 0.86),
                egui::pos2(c.x + r * 0.68, c.y + r * 0.86),
                egui::pos2(c.x + r * 0.68, c.y - r * 0.22),
            ];
            painter.add(Shape::line(body, st));
        }
        Icono::Entrenar => {
            painter.line_segment(
                [egui::pos2(c.x - r * 0.68, c.y), egui::pos2(c.x + r * 0.68, c.y)],
                st,
            );
            for sx in [-1.0_f32, 1.0_f32] {
                let x1 = c.x + sx * r * 0.56;
                let x2 = c.x + sx * r * 0.84;
                painter.line_segment(
                    [egui::pos2(x1, c.y - r * 0.56), egui::pos2(x1, c.y + r * 0.56)],
                    Stroke::new(grosor * 1.15, col),
                );
                painter.line_segment(
                    [egui::pos2(x2, c.y - r * 0.36), egui::pos2(x2, c.y + r * 0.36)],
                    st,
                );
            }
        }
        Icono::Plan => {
            let box_r = Rect::from_center_size(
                egui::pos2(c.x, c.y + r * 0.12),
                egui::vec2(r * 1.68, r * 1.44),
            );
            painter.rect_stroke(box_r, Rounding::same(r * 0.26), st);
            painter.line_segment(
                [
                    egui::pos2(box_r.left(), box_r.top() + r * 0.48),
                    egui::pos2(box_r.right(), box_r.top() + r * 0.48),
                ],
                st,
            );
            for sx in [-0.42_f32, 0.42_f32] {
                let x = c.x + sx * r;
                painter.line_segment(
                    [egui::pos2(x, box_r.top() - r * 0.28), egui::pos2(x, box_r.top() + r * 0.12)],
                    st,
                );
            }
        }
        Icono::Catalogo => {
            let d = r * 0.42;
            let sq = r * 0.62;
            for sy in [-1.0_f32, 1.0_f32] {
                for sx in [-1.0_f32, 1.0_f32] {
                    let cr = Rect::from_center_size(
                        egui::pos2(c.x + sx * d, c.y + sy * d),
                        egui::vec2(sq, sq),
                    );
                    painter.rect_stroke(cr, Rounding::same(r * 0.18), st);
                }
            }
        }
        Icono::Perfil => {
            painter.circle_stroke(egui::pos2(c.x, c.y - r * 0.36), r * 0.38, st);
            let mut arc = Vec::with_capacity(13);
            for i in 0..=12 {
                let ang = PI + PI * (i as f32 / 12.0);
                let (s, cs) = ang.sin_cos();
                arc.push(egui::pos2(c.x + cs * r * 0.78, c.y + r * 0.86 + s * r * 0.56));
            }
            painter.add(Shape::line(arc, st));
        }
        Icono::Ajustes => {
            for (idx, py) in [-0.52_f32, 0.0, 0.52].iter().enumerate() {
                let y = c.y + py * r;
                painter.line_segment(
                    [egui::pos2(c.x - r * 0.82, y), egui::pos2(c.x + r * 0.82, y)],
                    st,
                );
                let kx = c.x + [-0.28_f32, 0.32, -0.10][idx] * r;
                painter.circle_filled(egui::pos2(kx, y), r * 0.22, col);
            }
        }
        Icono::Play => {
            let tri = vec![
                egui::pos2(c.x - r * 0.42, c.y - r * 0.68),
                egui::pos2(c.x + r * 0.72, c.y),
                egui::pos2(c.x - r * 0.42, c.y + r * 0.68),
            ];
            painter.add(Shape::convex_polygon(tri, col, Stroke::NONE));
        }
        Icono::Pause => {
            let w = r * 0.34;
            let h = r * 1.24;
            painter.rect_filled(
                Rect::from_center_size(egui::pos2(c.x - r * 0.34, c.y), egui::vec2(w, h)),
                Rounding::same(w * 0.35),
                col,
            );
            painter.rect_filled(
                Rect::from_center_size(egui::pos2(c.x + r * 0.34, c.y), egui::vec2(w, h)),
                Rounding::same(w * 0.35),
                col,
            );
        }
        Icono::Reset => {
            let mut arc = Vec::with_capacity(18);
            for i in 0..=16 {
                let ang = -PI * 0.75 + (TAU * 0.78) * (i as f32 / 16.0);
                let (s, cs) = ang.sin_cos();
                arc.push(egui::pos2(c.x + cs * r * 0.72, c.y + s * r * 0.72));
            }
            if let Some(&tip) = arc.first() {
                painter.line_segment([tip, tip + egui::vec2(r * 0.38, -r * 0.08)], st);
                painter.line_segment([tip, tip + egui::vec2(-r * 0.02, r * 0.38)], st);
            }
            painter.add(Shape::line(arc, st));
        }
        Icono::Check => {
            let pts = vec![
                egui::pos2(c.x - r * 0.70, c.y + r * 0.04),
                egui::pos2(c.x - r * 0.16, c.y + r * 0.58),
                egui::pos2(c.x + r * 0.74, c.y - r * 0.52),
            ];
            painter.add(Shape::line(pts, st));
        }
        Icono::Mas => {
            painter.line_segment(
                [egui::pos2(c.x - r * 0.66, c.y), egui::pos2(c.x + r * 0.66, c.y)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x, c.y - r * 0.66), egui::pos2(c.x, c.y + r * 0.66)],
                st,
            );
        }
        Icono::Menos => {
            painter.line_segment(
                [egui::pos2(c.x - r * 0.66, c.y), egui::pos2(c.x + r * 0.66, c.y)],
                st,
            );
        }
        Icono::Cerrar => {
            let d = r * 0.58;
            painter.line_segment(
                [egui::pos2(c.x - d, c.y - d), egui::pos2(c.x + d, c.y + d)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x + d, c.y - d), egui::pos2(c.x - d, c.y + d)],
                st,
            );
        }
        Icono::Editar => {
            let d = r * 0.62;
            let p1 = egui::pos2(c.x - d, c.y + d);
            let p2 = egui::pos2(c.x + d * 0.90, c.y - d * 0.90);
            painter.line_segment([p1, p2], st);
            painter.line_segment(
                [egui::pos2(c.x - d * 1.02, c.y + d * 1.02), egui::pos2(c.x - d * 0.45, c.y + d * 0.95)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x - d * 1.02, c.y + d * 1.02), egui::pos2(c.x - d * 0.95, c.y + d * 0.45)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x + d * 0.35, c.y - d * 0.95), egui::pos2(c.x + d * 0.98, c.y - d * 0.32)],
                st,
            );
        }
        Icono::Camara => {
            let body = Rect::from_center_size(
                egui::pos2(c.x, c.y + r * 0.08),
                egui::vec2(r * 1.72, r * 1.24),
            );
            painter.rect_stroke(body, Rounding::same(r * 0.24), st);
            painter.circle_stroke(body.center(), r * 0.34, st);
            painter.line_segment(
                [
                    egui::pos2(c.x - r * 0.32, body.top() - r * 0.22),
                    egui::pos2(c.x + r * 0.32, body.top() - r * 0.22),
                ],
                st,
            );
        }
        Icono::Basura => {
            let top_y = c.y - r * 0.46;
            painter.line_segment(
                [egui::pos2(c.x - r * 0.72, top_y), egui::pos2(c.x + r * 0.72, top_y)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x - r * 0.26, top_y - r * 0.28), egui::pos2(c.x + r * 0.26, top_y - r * 0.28)],
                st,
            );
            let pts = vec![
                egui::pos2(c.x - r * 0.56, top_y),
                egui::pos2(c.x - r * 0.44, c.y + r * 0.78),
                egui::pos2(c.x + r * 0.44, c.y + r * 0.78),
                egui::pos2(c.x + r * 0.56, top_y),
            ];
            painter.add(Shape::line(pts, st));
        }
        Icono::FlechaDer => {
            let pts = vec![
                egui::pos2(c.x - r * 0.26, c.y - r * 0.58),
                egui::pos2(c.x + r * 0.34, c.y),
                egui::pos2(c.x - r * 0.26, c.y + r * 0.58),
            ];
            painter.add(Shape::line(pts, st));
        }
        Icono::FlechaIzq => {
            let pts = vec![
                egui::pos2(c.x + r * 0.26, c.y - r * 0.58),
                egui::pos2(c.x - r * 0.34, c.y),
                egui::pos2(c.x + r * 0.26, c.y + r * 0.58),
            ];
            painter.add(Shape::line(pts, st));
        }
        Icono::Fuego => {
            let pts = vec![
                egui::pos2(c.x, c.y - r * 0.88),
                egui::pos2(c.x + r * 0.62, c.y - r * 0.04),
                egui::pos2(c.x + r * 0.42, c.y + r * 0.72),
                egui::pos2(c.x, c.y + r * 0.86),
                egui::pos2(c.x - r * 0.42, c.y + r * 0.72),
                egui::pos2(c.x - r * 0.62, c.y - r * 0.04),
                egui::pos2(c.x, c.y - r * 0.88),
            ];
            painter.add(Shape::line(pts, st));
        }
        Icono::Reloj => {
            painter.circle_stroke(c, r * 0.80, st);
            painter.line_segment([c, egui::pos2(c.x, c.y - r * 0.48)], st);
            painter.line_segment([c, egui::pos2(c.x + r * 0.36, c.y + r * 0.14)], st);
        }
        Icono::Trofeo => {
            let cup = vec![
                egui::pos2(c.x - r * 0.56, c.y - r * 0.64),
                egui::pos2(c.x + r * 0.56, c.y - r * 0.64),
                egui::pos2(c.x + r * 0.34, c.y + r * 0.16),
                egui::pos2(c.x - r * 0.34, c.y + r * 0.16),
                egui::pos2(c.x - r * 0.56, c.y - r * 0.64),
            ];
            painter.add(Shape::line(cup, st));
            painter.line_segment(
                [egui::pos2(c.x, c.y + r * 0.16), egui::pos2(c.x, c.y + r * 0.72)],
                st,
            );
            painter.line_segment(
                [egui::pos2(c.x - r * 0.42, c.y + r * 0.72), egui::pos2(c.x + r * 0.42, c.y + r * 0.72)],
                st,
            );
        }
        Icono::Advertencia => {
            let tri = vec![
                egui::pos2(c.x, c.y - r * 0.78),
                egui::pos2(c.x + r * 0.82, c.y + r * 0.66),
                egui::pos2(c.x - r * 0.82, c.y + r * 0.66),
                egui::pos2(c.x, c.y - r * 0.78),
            ];
            painter.add(Shape::line(tri, st));
            painter.line_segment(
                [egui::pos2(c.x, c.y - r * 0.24), egui::pos2(c.x, c.y + r * 0.22)],
                st,
            );
            painter.circle_filled(egui::pos2(c.x, c.y + r * 0.44), grosor * 0.65, col);
        }
    }
}
