use super::palette::{accent_swatch, avatar_tone, contrast_on, fondo_swatch, lerp_col, Palette};
use super::typography::{font_bold, font_reg, rich_bold, snap_pos};
use crate::models::{ModoFondo, TemaAcento};
use eframe::egui::{
    self, Color32, ColorImage, Margin, Mesh, Pos2, Rect, Rounding, Sense, Shape, Stroke,
    TextureHandle, TextureOptions, Vec2,
};
use std::f32::consts::{PI, TAU};
use std::path::Path;

const LOGO_RGBA_256: &[u8] = include_bytes!("../app_logo_256.rgba");
const LOGO_DIM: usize = 256;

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
            rect.left() + w * (0.28 + 0.06 * (t * 0.14).sin()),
            rect.top() + h * (0.14 + 0.04 * (t * 0.11).cos()),
        );
        dibujar_glow_radial(
            painter,
            p_top,
            r_top,
            Color32::from_rgba_unmultiplied(
                pal.accent.r(),
                pal.accent.g(),
                pal.accent.b(),
                if pal.es_claro { 14 } else { 20 },
            ),
        );
        let p_bot = egui::pos2(
            rect.left() + w * (0.64 - 0.06 * (t * 0.12).cos()),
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
                if pal.es_claro { 10 } else { 18 },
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

// Botón estilo cápsula Glass Oscure: activo = blanco suave con texto oscuro, inactivo = gris humo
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
        0.09,
    );
    let draw_rect = rect.shrink(press_t * 1.1);
    let painter = ui.painter();
    let r = Rounding::same(draw_rect.height() * 0.5);

    let (fill, border, text_col) = if activo {
        (pal.pill_active_bg, pal.pill_active_bg, pal.pill_active_fg)
    } else if press_t > 0.2 || resp.hovered() {
        (pal.glass_fill_elevated, pal.glass_rim_top, pal.text_primary)
    } else {
        (pal.pill_idle_bg, pal.glass_rim_side, pal.text_primary)
    };

    painter.rect_filled(draw_rect, r, fill);
    if !activo {
        painter.rect_stroke(draw_rect, r, Stroke::new(1.0, border));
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
        0.09,
    );
    let draw_rect = rect.shrink(press_t * 1.1);
    let painter = ui.painter();
    let r = Rounding::same(draw_rect.height() * 0.5);

    let (fill, border, text_col) = if destacado {
        let base = if press_t > 0.25 {
            pal.accent_soft
        } else {
            pal.accent
        };
        (base, base, pal.on_accent)
    } else if press_t > 0.2 || resp.hovered() {
        (pal.glass_fill_elevated, pal.glass_rim_top, pal.text_primary)
    } else {
        (pal.pill_idle_bg, pal.glass_rim_side, pal.text_primary)
    };

    painter.rect_filled(draw_rect, r, fill);
    if !destacado {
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
        0.09,
    );
    let draw_rect = rect.shrink(press_t * 1.1);
    let painter = ui.painter();
    let r = Rounding::same(draw_rect.height() * 0.5);

    let (fill, border, fg) = if confirmado {
        (pal.danger, pal.danger, contrast_on(pal.danger))
    } else {
        (
            Color32::from_rgba_unmultiplied(pal.danger.r(), pal.danger.g(), pal.danger.b(), 28),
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
    let t = if animar {
        ui.ctx().animate_bool_with_time(resp.id, *activo, 0.16)
    } else if *activo {
        1.0
    } else {
        0.0
    };

    let off_col = if pal.es_claro {
        Color32::from_rgb(200, 208, 220)
    } else {
        Color32::from_rgb(56, 60, 70)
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
        Color32::from_rgb(232, 234, 240)
    };
    painter.circle_filled(knob, 9.6, knob_col);

    resp
}

// Slider minimalista estilo Glass Oscure (riel delgado + perilla circular blanca)
pub fn slider_rustify(
    ui: &mut egui::Ui,
    pal: &Palette,
    value: &mut f32,
    min: f32,
    max: f32,
    use_accent: bool,
) -> egui::Response {
    let w = ui.available_width().max(60.0);
    let (rect, mut resp) = ui.allocate_exact_size(egui::vec2(w, 26.0), Sense::click_and_drag());
    let span = (max - min).max(f32::EPSILON);
    let knob_r = if resp.dragged() || resp.hovered() {
        7.8
    } else {
        6.5
    };
    let x0 = rect.left() + 8.0;
    let x1 = rect.right() - 8.0;
    let rail_w = (x1 - x0).max(1.0);

    if resp.clicked() || resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let frac = ((pos.x - x0) / rail_w).clamp(0.0, 1.0);
            let nuevo = min + frac * span;
            if (nuevo - *value).abs() > 1e-4 {
                *value = nuevo;
                resp.mark_changed();
            }
        }
    }

    let frac = ((*value - min) / span).clamp(0.0, 1.0);
    let cy = rect.center().y;
    let knob_x = x0 + frac * rail_w;
    let painter = ui.painter();

    let rail_rect = Rect::from_min_max(egui::pos2(x0, cy - 2.0), egui::pos2(x1, cy + 2.0));
    painter.rect_filled(rail_rect, Rounding::same(2.0), pal.track_idle);

    let fill_col = if use_accent {
        pal.accent
    } else {
        pal.pill_active_bg
    };
    if knob_x > x0 + 0.5 {
        let active_rect = Rect::from_min_max(egui::pos2(x0, cy - 2.0), egui::pos2(knob_x, cy + 2.0));
        painter.rect_filled(active_rect, Rounding::same(2.0), fill_col);
    }

    let knob_pos = egui::pos2(knob_x, cy);
    painter.circle_filled(
        knob_pos + egui::vec2(0.0, 1.0),
        knob_r + 0.5,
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
    } else if modo == ModoFondo::GlassOscure {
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
    Warning,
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
