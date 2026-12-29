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
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

#[inline]
pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158_f32;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

#[inline]
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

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
fn lerp_col_rgba(a: Color32, b: Color32, t: f32) -> Color32 {
    let [r1, g1, b1, a1] = a.to_srgba_unmultiplied();
    let [r2, g2, b2, a2] = b.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(
        lerp_u8(r1, r2, t),
        lerp_u8(g1, g2, t),
        lerp_u8(b1, b2, t),
        lerp_u8(a1, a2, t),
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
        let gcol = Color32::from_rgba_unmultiplied(255, 255, 255, 72);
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
        let r_top = w.max(h) * 0.44;
        let p_top = egui::pos2(
            rect.left() + w * (0.28 + 0.08 * (t * 0.22).sin()),
            rect.top() + h * (0.14 + 0.05 * (t * 0.17).cos()),
        );
        dibujar_glow_radial(
            painter,
            p_top,
            r_top,
            Color32::from_rgba_unmultiplied(
                pal.accent.r(),
                pal.accent.g(),
                pal.accent.b(),
                if pal.es_claro { 14 } else { 22 },
            ),
        );
        let p_bot = egui::pos2(
            rect.left() + w * (0.66 - 0.08 * (t * 0.18).cos()),
            rect.bottom() - h * 0.10,
        );
        dibujar_glow_radial(
            painter,
            p_bot,
            w.max(h) * 0.40,
            Color32::from_rgba_unmultiplied(
                pal.accent.r(),
                pal.accent.g(),
                pal.accent.b(),
                if pal.es_claro { 10 } else { 20 },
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
            rect.translate(egui::vec2(0.0, 2.0)),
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
            Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 95),
        ))
        .inner_margin(Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.label(rich_bold(text, pal.fs(11.0), fg));
        });
}

// Botón estilo cápsula Glass: activo = blanco suave con texto oscuro, inactivo = gris humo
pub fn boton_pill(
    ui: &mut egui::Ui,
    pal: &Palette,
    texto: &str,
    alto: f32,
    ancho: f32,
    activo: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ancho, alto), Sense::click());
    let press_t = ui.ctx().animate_bool_with_time(
        resp.id.with("pill_press"),
        resp.is_pointer_button_down_on(),
        0.10,
    );
    let act_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("pill_act"), activo, 0.18);
    let draw_rect = rect.shrink(press_t * 1.6);
    let painter = ui.painter();
    let r = Rounding::same(draw_rect.height() * 0.5);

    let idle_fill = if press_t > 0.2 || resp.hovered() {
        pal.glass_fill_elevated
    } else {
        pal.pill_idle_bg
    };
    let fill = lerp_col_rgba(idle_fill, pal.pill_active_bg, act_t);
    let text_col = lerp_col_rgba(pal.text_primary, pal.pill_active_fg, act_t);

    painter.rect_filled(draw_rect, r, fill);
    if act_t < 0.98 {
        let rim = lerp_col_rgba(
            if press_t > 0.2 || resp.hovered() {
                pal.glass_rim_top
            } else {
                pal.glass_rim_side
            },
            pal.pill_active_bg,
            act_t,
        );
        painter.rect_stroke(draw_rect, r, Stroke::new(1.0, rim));
    }

    let f_sz = pal.fs(if alto >= 40.0 { 14.0 } else { 12.0 });
    let f = if activo { font_bold(f_sz) } else { font_reg(f_sz) };
    painter.text(
        snap_pos(painter, draw_rect.center()),
        egui::Align2::CENTER_CENTER,
        texto,
        f,
        text_col,
    );

    resp
}

// Botón principal estilo cápsula: destacado = color de acento (durazno), secundario = humo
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
        0.10,
    );
    let dest_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("btn_dest"), destacado, 0.18);
    let draw_rect = rect.shrink(press_t * 1.8);
    let painter = ui.painter();
    let r = Rounding::same(draw_rect.height() * 0.5);

    let sec_fill = if press_t > 0.2 || resp.hovered() {
        pal.glass_fill_elevated
    } else {
        pal.pill_idle_bg
    };
    let pri_fill = lerp_col(pal.accent, pal.accent_soft, press_t * 0.7);
    let fill = lerp_col_rgba(sec_fill, pri_fill, dest_t);
    let text_col = lerp_col_rgba(pal.text_primary, pal.on_accent, dest_t);

    if dest_t > 0.2 {
        painter.rect_filled(
            draw_rect.translate(egui::vec2(0.0, 2.0)),
            r,
            Color32::from_rgba_unmultiplied(
                pal.accent.r(),
                pal.accent.g(),
                pal.accent.b(),
                (44.0 * dest_t) as u8,
            ),
        );
    }

    painter.rect_filled(draw_rect, r, fill);
    if dest_t < 0.98 {
        let border = if press_t > 0.2 || resp.hovered() {
            pal.glass_rim_top
        } else {
            pal.glass_rim_side
        };
        painter.rect_stroke(draw_rect, r, Stroke::new(1.0, border));
    }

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
        0.10,
    );
    let conf_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("dng_conf"), confirmado, 0.16);
    let draw_rect = rect.shrink(press_t * 1.6);
    let painter = ui.painter();
    let r = Rounding::same(draw_rect.height() * 0.5);

    let fill_off = Color32::from_rgba_unmultiplied(pal.danger.r(), pal.danger.g(), pal.danger.b(), 28);
    let border_off = Color32::from_rgba_unmultiplied(pal.danger.r(), pal.danger.g(), pal.danger.b(), 120);
    let fill = lerp_col_rgba(fill_off, pal.danger, conf_t);
    let border = lerp_col_rgba(border_off, pal.danger, conf_t);
    let fg = lerp_col_rgba(pal.danger, contrast_on(pal.danger), conf_t);

    painter.rect_filled(draw_rect, r, fill);
    painter.rect_stroke(draw_rect, r, Stroke::new(1.0, border));
    let f_sz = pal.fs(if alto >= 40.0 { 14.0 } else { 12.0 });
    painter.text(
        snap_pos(painter, draw_rect.center()),
        egui::Align2::CENTER_CENTER,
        texto,
        if confirmado {
            font_bold(f_sz)
        } else {
            font_reg(f_sz)
        },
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
    let raw_t = if animar {
        ui.ctx().animate_bool_with_time(resp.id, *activo, 0.19)
    } else if *activo {
        1.0
    } else {
        0.0
    };
    let t = ease_in_out(raw_t);

    let off_col = if pal.es_claro {
        Color32::from_rgb(200, 208, 220)
    } else {
        Color32::from_rgb(56, 60, 70)
    };
    let track_fill = lerp_col(off_col, pal.accent, t);
    let track_stroke = lerp_col(pal.glass_rim_side, pal.accent, t);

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
        Color32::from_rgb(232, 234, 240)
    };
    let knob_r = 9.4 + (1.0 - (t * 2.0 - 1.0).abs()) * 0.9;
    painter.circle_filled(knob, knob_r, knob_col);

    resp
}

#[derive(Clone, Copy)]
struct SliderDragState {
    acc_x: f32,
    acc_y: f32,
    near_knob: bool,
    locked: Option<bool>,
}

fn slider_inner(
    ui: &mut egui::Ui,
    pal: &Palette,
    value: &mut f32,
    min: f32,
    max: f32,
    use_accent: bool,
    seguro: bool,
) -> egui::Response {
    let w = ui.available_width().max(60.0);
    let sense = if seguro {
        Sense::drag()
    } else {
        Sense::click_and_drag()
    };
    let alto = if seguro { 32.0 } else { 26.0 };
    let (rect, mut resp) = ui.allocate_exact_size(egui::vec2(w, alto), sense);
    let span = (max - min).max(f32::EPSILON);
    let x0 = rect.left() + 11.0;
    let x1 = rect.right() - 11.0;
    let rail_w = (x1 - x0).max(1.0);

    let frac_actual = ((*value - min) / span).clamp(0.0, 1.0);
    let knob_x_actual = x0 + frac_actual * rail_w;
    let mut esta_bloqueado = false;

    if seguro {
        let st_id = resp.id.with("safe_sl_st");
        let mut st = ui
            .ctx()
            .data(|d| d.get_temp::<SliderDragState>(st_id))
            .unwrap_or(SliderDragState {
                acc_x: 0.0,
                acc_y: 0.0,
                near_knob: false,
                locked: None,
            });

        if resp.drag_started() {
            let origin = ui
                .input(|i| i.pointer.press_origin())
                .or_else(|| resp.interact_pointer_pos());
            let near = origin.map_or(false, |p| (p.x - knob_x_actual).abs() <= 34.0);
            st = SliderDragState {
                acc_x: 0.0,
                acc_y: 0.0,
                near_knob: near,
                locked: None,
            };
        }

        if resp.dragged() {
            let delta = resp.drag_delta();
            st.acc_x += delta.x;
            st.acc_y += delta.y;

            if st.locked.is_none() {
                if !st.near_knob {
                    st.locked = Some(false);
                } else if st.acc_y.abs() > 6.0 && st.acc_y.abs() >= st.acc_x.abs() {
                    st.locked = Some(false);
                } else if st.acc_x.abs() > 5.0 && st.acc_x.abs() > st.acc_y.abs() * 1.2 {
                    st.locked = Some(true);
                }
            }

            match st.locked {
                Some(true) => {
                    esta_bloqueado = true;
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let nf = ((pos.x - x0) / rail_w).clamp(0.0, 1.0);
                        let nuevo = min + nf * span;
                        if (nuevo - *value).abs() > 1e-4 {
                            *value = nuevo;
                            resp.mark_changed();
                        }
                    }
                }
                Some(false) => {
                    if delta.y.abs() > 0.1 {
                        ui.scroll_with_delta(egui::vec2(0.0, delta.y));
                    }
                }
                None => {}
            }
            ui.ctx().data_mut(|d| d.insert_temp(st_id, st));
        } else if resp.drag_stopped() || st.locked.is_some() || st.acc_x != 0.0 || st.acc_y != 0.0 {
            ui.ctx().data_mut(|d| d.remove::<SliderDragState>(st_id));
        }
    } else if resp.clicked() || resp.dragged() {
        esta_bloqueado = resp.dragged();
        if let Some(pos) = resp.interact_pointer_pos() {
            let nf = ((pos.x - x0) / rail_w).clamp(0.0, 1.0);
            let nuevo = min + nf * span;
            if (nuevo - *value).abs() > 1e-4 {
                *value = nuevo;
                resp.mark_changed();
            }
        }
    }

    let frac_target = ((*value - min) / span).clamp(0.0, 1.0);
    let frac = if esta_bloqueado {
        frac_target
    } else {
        ui.ctx()
            .animate_value_with_time(resp.id.with("sl_val"), frac_target, 0.12)
    };
    let active_t = ui.ctx().animate_bool_with_time(
        resp.id.with("sl_act"),
        esta_bloqueado || (!seguro && resp.hovered()),
        0.14,
    );

    let cy = rect.center().y;
    let knob_x = x0 + frac * rail_w;
    let knob_r = (if seguro { 7.4 } else { 6.5 }) + active_t * 2.1;
    let painter = ui.painter();

    let rail_rect = Rect::from_min_max(egui::pos2(x0, cy - 2.2), egui::pos2(x1, cy + 2.2));
    painter.rect_filled(rail_rect, Rounding::same(2.2), pal.track_idle);

    let fill_col = if use_accent {
        pal.accent
    } else {
        pal.pill_active_bg
    };
    if knob_x > x0 + 0.5 {
        let active_rect =
            Rect::from_min_max(egui::pos2(x0, cy - 2.2), egui::pos2(knob_x, cy + 2.2));
        painter.rect_filled(active_rect, Rounding::same(2.2), fill_col);
    }

    let knob_pos = egui::pos2(knob_x, cy);
    if active_t > 0.02 {
        painter.circle_filled(
            knob_pos,
            knob_r + 6.5 * active_t,
            Color32::from_rgba_unmultiplied(
                fill_col.r(),
                fill_col.g(),
                fill_col.b(),
                (52.0 * active_t) as u8,
            ),
        );
    }
    painter.circle_filled(
        knob_pos + egui::vec2(0.0, 1.0),
        knob_r + 0.6,
        pal.glass_shadow_soft,
    );
    let knob_col = if use_accent && pal.es_claro {
        pal.accent
    } else if pal.es_claro {
        pal.pill_active_bg
    } else {
        Color32::from_rgb(246, 247, 250)
    };
    painter.circle_filled(knob_pos, knob_r, knob_col);
    if seguro {
        painter.circle_stroke(
            knob_pos,
            knob_r,
            Stroke::new(
                1.2,
                Color32::from_rgba_unmultiplied(
                    fill_col.r(),
                    fill_col.g(),
                    fill_col.b(),
                    if esta_bloqueado { 220 } else { 110 },
                ),
            ),
        );
    }

    resp
}

// Slider directo para áreas fijas sin scroll (ej. zoom de recorte de foto)
pub fn slider_glass(
    ui: &mut egui::Ui,
    pal: &Palette,
    value: &mut f32,
    min: f32,
    max: f32,
    use_accent: bool,
) -> egui::Response {
    slider_inner(ui, pal, value, min, max, use_accent, false)
}

// Slider protegido contra toques accidentales y scroll vertical en móvil
pub fn slider_seguro(
    ui: &mut egui::Ui,
    pal: &Palette,
    value: &mut f32,
    min: f32,
    max: f32,
    use_accent: bool,
) -> egui::Response {
    slider_inner(ui, pal, value, min, max, use_accent, true)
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
    let sel_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("tema_sel"), seleccionado, 0.20);
    let press_t = ui.ctx().animate_bool_with_time(
        resp.id.with("tema_press"),
        resp.is_pointer_button_down_on(),
        0.10,
    );
    let draw_rect = rect.shrink(press_t * 1.5);
    let (bg_sw, card_sw, rim_sw) = fondo_swatch(modo);
    let painter = ui.painter();
    let r = Rounding::same(14.0);

    painter.rect_filled(draw_rect, r, bg_sw);

    let mini = Rect::from_min_max(
        egui::pos2(draw_rect.left() + 8.0, draw_rect.top() + 8.0),
        egui::pos2(draw_rect.right() - 8.0, draw_rect.top() + 30.0),
    );
    painter.rect_filled(mini, Rounding::same(7.0), card_sw);
    painter.rect_stroke(mini, Rounding::same(7.0), Stroke::new(0.8, rim_sw));

    let dot_col = if seleccionado {
        pal.accent
    } else if modo == ModoFondo::GlassOscuro {
        accent_swatch(TemaAcento::DuraznoCalido, false)
    } else {
        accent_swatch(
            if modo.es_claro() {
                TemaAcento::DuraznoCalido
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
        Color32::from_rgb(20, 24, 32)
    } else {
        Color32::from_rgb(242, 243, 246)
    };
    let sub_col = if modo.es_claro() {
        Color32::from_rgb(90, 100, 118)
    } else {
        Color32::from_rgb(152, 160, 174)
    };

    painter.text(
        snap_pos(painter, egui::pos2(draw_rect.left() + 10.0, draw_rect.top() + 44.0)),
        egui::Align2::LEFT_CENTER,
        modo.nombre(),
        font_bold(pal.fs(12.0)),
        title_col,
    );
    painter.text(
        snap_pos(painter, egui::pos2(draw_rect.left() + 10.0, draw_rect.top() + 59.0)),
        egui::Align2::LEFT_CENTER,
        modo.subtitulo(),
        font_reg(pal.fs(11.0)),
        sub_col,
    );

    let border_col = lerp_col(rim_sw, pal.accent, sel_t);
    painter.rect_stroke(draw_rect, r, Stroke::new(1.0 + sel_t * 1.1, border_col));

    if sel_t > 0.05 {
        let chk = egui::pos2(draw_rect.right() - 14.0, draw_rect.bottom() - 14.0);
        let rad = 8.0 * ease_out_back(sel_t);
        painter.circle_filled(chk, rad, pal.accent);
        dibujar_icono(painter, chk, 10.0 * sel_t, Icono::Check, pal.on_accent);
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
    Warning,
    Editar,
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
        Icono::Warning => {
            let tri = vec![
                egui::pos2(c.x, c.y - s * 0.88),
                egui::pos2(c.x + s * 0.90, c.y + s * 0.76),
                egui::pos2(c.x - s * 0.90, c.y + s * 0.76),
                egui::pos2(c.x, c.y - s * 0.88),
            ];
            painter.add(Shape::line(tri, st));
            painter.line_segment(
                [egui::pos2(c.x, c.y - s * 0.26), egui::pos2(c.x, c.y + s * 0.24)],
                st,
            );
            painter.circle_filled(
                egui::pos2(c.x, c.y + s * 0.50),
                (size * 0.068).max(1.4),
                color,
            );
        }
        Icono::Editar => {
            let pts = vec![
                egui::pos2(c.x - s * 0.74, c.y + s * 0.74),
                egui::pos2(c.x - s * 0.56, c.y + s * 0.16),
                egui::pos2(c.x + s * 0.46, c.y - s * 0.82),
                egui::pos2(c.x + s * 0.82, c.y - s * 0.46),
                egui::pos2(c.x - s * 0.16, c.y + s * 0.56),
                egui::pos2(c.x - s * 0.74, c.y + s * 0.74),
            ];
            painter.add(Shape::line(pts, st));
            painter.line_segment(
                [
                    egui::pos2(c.x + s * 0.22, c.y - s * 0.58),
                    egui::pos2(c.x + s * 0.58, c.y - s * 0.22),
                ],
                st,
            );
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
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let p_anim = ui
        .ctx()
        .animate_value_with_time(resp.id.with("ring_prog"), progreso.clamp(0.0, 1.0), 0.16);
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
            size * (0.47 + 0.025 * pulse),
            Color32::from_rgba_unmultiplied(
                color_arco.r(),
                color_arco.g(),
                color_arco.b(),
                (18.0 + 22.0 * pulse) as u8,
            ),
        );
    }

    painter.circle_filled(center, radius - 4.0, pal.glass_surface_subtle);
    painter.circle_stroke(center, radius - 4.0, Stroke::new(1.0, pal.glass_rim_side));

    let outer_tick = radius + size * 0.05;
    let major_col = if pal.es_claro {
        Color32::from_rgba_unmultiplied(36, 48, 68, 120)
    } else {
        Color32::from_rgba_unmultiplied(218, 222, 232, 92)
    };
    let minor_col = if pal.es_claro {
        Color32::from_rgba_unmultiplied(72, 84, 108, 42)
    } else {
        Color32::from_rgba_unmultiplied(156, 162, 178, 32)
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
        Color32::from_rgba_unmultiplied(36, 48, 68, 28)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 22)
    };
    painter.circle_stroke(center, radius, Stroke::new(8.0, track_col));

    let p = p_anim.clamp(0.0, 1.0);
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
            painter.circle_filled(fin, 5.2, Color32::WHITE);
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
