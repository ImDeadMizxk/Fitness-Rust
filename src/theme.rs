use crate::models::{AjustesApp, ModoFondo, TemaAcento};
use eframe::egui::{self, Color32, FontId, Margin, Pos2, Rect, Rounding, Sense, Shape, Stroke, Vec2};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark_mode: bool,
    pub bg_base: Color32,
    pub orb_a: Color32,
    pub orb_b: Color32,
    pub orb_c: Color32,
    pub glass_fill: Color32,
    pub glass_fill_strong: Color32,
    pub glass_border: Color32,
    pub glass_highlight: Color32,
    pub glass_shadow: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_alt: Color32,
    pub accent_glow: Color32,
    pub on_accent: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
}

pub fn avatar_color(idx: usize) -> Color32 {
    const COLS: [Color32; 6] = [
        Color32::from_rgb(56, 206, 255),
        Color32::from_rgb(68, 224, 168),
        Color32::from_rgb(164, 128, 255),
        Color32::from_rgb(255, 168, 76),
        Color32::from_rgb(255, 108, 152),
        Color32::from_rgb(98, 178, 255),
    ];
    COLS[idx % COLS.len()]
}

impl Palette {
    pub fn from_ajustes(ajustes: &AjustesApp) -> Self {
        let dark = ajustes.modo_fondo == ModoFondo::Oscuro;
        let inten = ajustes.intensidad_cristal.clamp(0.3, 1.0);

        let (accent, accent_alt) = match ajustes.acento {
            TemaAcento::CianAurora => (
                Color32::from_rgb(58, 214, 255),
                Color32::from_rgb(68, 232, 178),
            ),
            TemaAcento::EsmeraldaNeo => (
                Color32::from_rgb(52, 228, 160),
                Color32::from_rgb(76, 208, 255),
            ),
            TemaAcento::VioletaPulso => (
                Color32::from_rgb(168, 130, 255),
                Color32::from_rgb(78, 212, 255),
            ),
            TemaAcento::AmbarSolar => (
                Color32::from_rgb(255, 176, 68),
                Color32::from_rgb(255, 112, 132),
            ),
        };

        if dark {
            let a_card = (34.0 + inten * 38.0) as u8;
            let a_strong = (54.0 + inten * 58.0) as u8;
            Self {
                dark_mode: true,
                bg_base: Color32::from_rgb(8, 13, 24),
                orb_a: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 68),
                orb_b: Color32::from_rgba_unmultiplied(accent_alt.r(), accent_alt.g(), accent_alt.b(), 58),
                orb_c: Color32::from_rgba_unmultiplied(92, 86, 220, 56),
                glass_fill: Color32::from_rgba_unmultiplied(220, 236, 255, a_card / 2),
                glass_fill_strong: Color32::from_rgba_unmultiplied(22, 34, 56, a_strong + 115),
                glass_border: Color32::from_rgba_unmultiplied(255, 255, 255, (42.0 + inten * 44.0) as u8),
                glass_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, (80.0 + inten * 70.0) as u8),
                glass_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 90),
                text_primary: Color32::from_rgb(242, 247, 255),
                text_secondary: Color32::from_rgb(186, 202, 224),
                text_muted: Color32::from_rgb(130, 148, 174),
                accent,
                accent_alt,
                accent_glow: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 58),
                on_accent: Color32::from_rgb(8, 18, 28),
                success: Color32::from_rgb(76, 232, 168),
                warning: Color32::from_rgb(255, 190, 74),
                danger: Color32::from_rgb(255, 102, 118),
            }
        } else {
            let a_card = (118.0 + inten * 88.0) as u8;
            let a_strong = (165.0 + inten * 72.0) as u8;
            Self {
                dark_mode: false,
                bg_base: Color32::from_rgb(228, 238, 250),
                orb_a: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 72),
                orb_b: Color32::from_rgba_unmultiplied(accent_alt.r(), accent_alt.g(), accent_alt.b(), 66),
                orb_c: Color32::from_rgba_unmultiplied(150, 172, 255, 72),
                glass_fill: Color32::from_rgba_unmultiplied(255, 255, 255, a_card),
                glass_fill_strong: Color32::from_rgba_unmultiplied(248, 252, 255, a_strong),
                glass_border: Color32::from_rgba_unmultiplied(255, 255, 255, 215),
                glass_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 240),
                glass_shadow: Color32::from_rgba_unmultiplied(32, 64, 108, 34),
                text_primary: Color32::from_rgb(16, 28, 48),
                text_secondary: Color32::from_rgb(56, 78, 108),
                text_muted: Color32::from_rgb(98, 118, 146),
                accent: Color32::from_rgb(
                    (accent.r() as f32 * 0.72) as u8,
                    (accent.g() as f32 * 0.76) as u8,
                    (accent.b() as f32 * 0.88) as u8,
                ),
                accent_alt,
                accent_glow: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 46),
                on_accent: Color32::WHITE,
                success: Color32::from_rgb(18, 176, 118),
                warning: Color32::from_rgb(214, 128, 14),
                danger: Color32::from_rgb(214, 58, 76),
            }
        }
    }
}

pub fn aplicar_estilo_global(ctx: &egui::Context, pal: &Palette) {
    let mut visuals = if pal.dark_mode {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = pal.glass_fill_strong;
    visuals.override_text_color = Some(pal.text_primary);
    visuals.selection.bg_fill = pal.accent_glow;
    visuals.selection.stroke = Stroke::new(1.2, pal.accent);

    visuals.widgets.inactive.bg_fill = pal.glass_fill;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.glass_border);
    visuals.widgets.inactive.rounding = Rounding::same(14.0);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text_primary);

    visuals.widgets.hovered.bg_fill = pal.glass_fill_strong;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2, pal.accent);
    visuals.widgets.hovered.rounding = Rounding::same(14.0);

    visuals.widgets.active.bg_fill = pal.accent_glow;
    visuals.widgets.active.bg_stroke = Stroke::new(1.4, pal.accent);
    visuals.widgets.active.rounding = Rounding::same(14.0);

    ctx.set_visuals(visuals);
}

fn dibujar_orbe(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    let capas = 7;
    for i in (1..=capas).rev() {
        let t = i as f32 / capas as f32;
        let a = ((1.0 - t * 0.72) * color.a() as f32 * 0.36) as u8;
        let col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a);
        painter.circle_filled(center, radius * t, col);
    }
}

pub fn dibujar_fondo_aurora(painter: &egui::Painter, rect: Rect, time: f64, pal: &Palette) {
    painter.rect_filled(rect, Rounding::same(0.0), pal.bg_base);
    let t = time as f32;
    let w = rect.width();
    let h = rect.height();

    let p1 = egui::pos2(
        rect.left() + w * (0.20 + 0.14 * (t * 0.28).sin()),
        rect.top() + h * (0.16 + 0.08 * (t * 0.22).cos()),
    );
    let p2 = egui::pos2(
        rect.left() + w * (0.84 + 0.12 * (t * 0.21 + 1.4).cos()),
        rect.top() + h * (0.34 + 0.10 * (t * 0.25).sin()),
    );
    let p3 = egui::pos2(
        rect.left() + w * (0.32 + 0.15 * (t * 0.19 + 2.8).sin()),
        rect.top() + h * (0.82 + 0.08 * (t * 0.24).cos()),
    );
    let p4 = egui::pos2(
        rect.left() + w * (0.78 + 0.10 * (t * 0.16).sin()),
        rect.top() + h * (0.74 + 0.10 * (t * 0.20 + 0.9).cos()),
    );

    let r_base = w.max(h) * 0.42;
    dibujar_orbe(painter, p1, r_base, pal.orb_a);
    dibujar_orbe(painter, p2, r_base * 0.92, pal.orb_b);
    dibujar_orbe(painter, p3, r_base * 1.05, pal.orb_c);
    dibujar_orbe(painter, p4, r_base * 0.72, pal.orb_a);

    // Sutil reflejo diagonal global tipo cristal líquido
    let sheen = Color32::from_rgba_unmultiplied(
        255,
        255,
        255,
        if pal.dark_mode { 10 } else { 32 },
    );
    painter.line_segment(
        [
            egui::pos2(rect.left() - 20.0, rect.top() + h * 0.28),
            egui::pos2(rect.right() + 20.0, rect.top() + h * 0.02),
        ],
        Stroke::new(36.0, sheen),
    );
}

pub fn glass_card<R>(
    ui: &mut egui::Ui,
    pal: &Palette,
    rounding: f32,
    pad: Vec2,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    glass_card_custom(ui, pal, pal.glass_fill, pal.glass_border, rounding, pad, add_contents)
}

pub fn glass_card_acento<R>(
    ui: &mut egui::Ui,
    pal: &Palette,
    rounding: f32,
    pad: Vec2,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let fill = Color32::from_rgba_unmultiplied(
        pal.accent.r(),
        pal.accent.g(),
        pal.accent.b(),
        if pal.dark_mode { 40 } else { 58 },
    );
    let border = Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 145);
    glass_card_custom(ui, pal, fill, border, rounding, pad, add_contents)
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
    let r = Rounding::same(rounding);

    let mut bg_shapes = Vec::with_capacity(3);
    // Sombra suave inferior
    bg_shapes.push(Shape::rect_filled(
        rect.translate(egui::vec2(0.0, 5.0)),
        r,
        pal.glass_shadow,
    ));
    // Cuerpo de cristal traslúcido
    bg_shapes.push(Shape::rect_filled(rect, r, fill));
    // Reflejo superior tipo lámina de vidrio
    let top_band = Rect::from_min_max(
        rect.left_top() + egui::vec2(2.0, 1.5),
        egui::pos2(rect.right() - 2.0, rect.top() + (rect.height() * 0.34).min(26.0)),
    );
    let sheen_alpha = if pal.dark_mode { 18 } else { 64 };
    bg_shapes.push(Shape::rect_filled(
        top_band,
        Rounding {
            nw: (rounding - 1.5).max(0.0),
            ne: (rounding - 1.5).max(0.0),
            sw: 6.0,
            se: 6.0,
        },
        Color32::from_rgba_unmultiplied(255, 255, 255, sheen_alpha),
    ));

    ui.painter().set(bg_slot, Shape::Vec(bg_shapes));

    let mut fg_shapes = Vec::with_capacity(2);
    fg_shapes.push(Shape::rect_stroke(rect, r, Stroke::new(1.1, border)));
    let inset = rounding.max(12.0).min(rect.width() * 0.25);
    fg_shapes.push(Shape::line_segment(
        [
            egui::pos2(rect.left() + inset, rect.top() + 0.8),
            egui::pos2(rect.right() - inset, rect.top() + 0.8),
        ],
        Stroke::new(1.4, pal.glass_highlight),
    ));
    ui.painter().set(fg_slot, Shape::Vec(fg_shapes));

    inner
}

pub fn badge_pill(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) {
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(99.0))
        .stroke(Stroke::new(0.8, Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 95)))
        .inner_margin(Margin::symmetric(10.0, 4.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.5).strong().color(fg));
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
    let painter = ui.painter();
    let r = Rounding::same((alto * 0.42).min(20.0));

    let (fill, border, text_col) = if destacado {
        let base = if resp.is_pointer_button_down_on() {
            pal.accent_alt
        } else {
            pal.accent
        };
        (base, Color32::from_rgba_unmultiplied(255, 255, 255, 165), pal.on_accent)
    } else if resp.is_pointer_button_down_on() || resp.hovered() {
        (pal.glass_fill_strong, pal.accent, pal.text_primary)
    } else {
        (pal.glass_fill, pal.glass_border, pal.text_primary)
    };

    if destacado {
        painter.rect_filled(
            rect.expand(2.5),
            Rounding::same((alto * 0.46).min(22.0)),
            Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 54),
        );
    }

    painter.rect_filled(rect, r, fill);
    // Reflejo superior del botón
    let sheen = Rect::from_min_max(
        rect.left_top() + egui::vec2(4.0, 2.0),
        egui::pos2(rect.right() - 4.0, rect.top() + alto * 0.40),
    );
    painter.rect_filled(
        sheen,
        Rounding::same((alto * 0.35).min(16.0)),
        Color32::from_rgba_unmultiplied(255, 255, 255, if destacado { 62 } else { 24 }),
    );
    painter.rect_stroke(rect, r, Stroke::new(1.1, border));

    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        texto,
        FontId::proportional((alto * 0.34).clamp(13.0, 17.5)),
        text_col,
    );

    resp
}

pub fn switch_cristal(ui: &mut egui::Ui, pal: &Palette, activo: &mut bool) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(egui::vec2(52.0, 28.0), Sense::click());
    if resp.clicked() {
        *activo = !*activo;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool(resp.id, *activo);
    let painter = ui.painter();
    let track_fill = if *activo {
        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 205)
    } else {
        pal.glass_fill_strong
    };
    let track_stroke = if *activo { pal.glass_highlight } else { pal.glass_border };
    painter.rect_filled(rect, Rounding::same(14.0), track_fill);
    painter.rect_stroke(rect, Rounding::same(14.0), Stroke::new(1.0, track_stroke));

    let x_min = rect.left() + 14.0;
    let x_max = rect.right() - 14.0;
    let knob = egui::pos2(x_min + (x_max - x_min) * t, rect.center().y);
    painter.circle_filled(knob + egui::vec2(0.0, 1.5), 10.5, pal.glass_shadow);
    painter.circle_filled(knob, 10.5, Color32::WHITE);

    resp
}

pub fn dibujar_logo(painter: &egui::Painter, center: Pos2, size: f32, pal: &Palette) {
    let rect = Rect::from_center_size(center, egui::vec2(size, size));
    let outer_r = Rounding::same(size * 0.27);
    let inner_rect = rect.shrink(size * 0.085);
    let inner_r = Rounding::same(size * 0.21);

    // Resplandor ambiental exterior
    dibujar_orbe(painter, center, size * 0.72, pal.orb_a);

    // Marco de cristal exterior
    painter.rect_filled(
        rect,
        outer_r,
        Color32::from_rgba_unmultiplied(230, 242, 255, if pal.dark_mode { 195 } else { 235 }),
    );
    painter.rect_stroke(rect, outer_r, Stroke::new(1.6, Color32::WHITE));

    // Núcleo azul noche profundo
    painter.rect_filled(inner_rect, inner_r, Color32::from_rgb(13, 24, 42));
    painter.rect_stroke(
        inner_rect,
        inner_r,
        Stroke::new(1.1, Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 150)),
    );

    // Reflejo superior curvo del vidrio interior
    let glass_top = Rect::from_min_max(
        inner_rect.left_top() + egui::vec2(size * 0.04, size * 0.025),
        egui::pos2(inner_rect.right() - size * 0.04, inner_rect.top() + inner_rect.height() * 0.36),
    );
    painter.rect_filled(
        glass_top,
        Rounding::same(size * 0.16),
        Color32::from_rgba_unmultiplied(255, 255, 255, 36),
    );

    // Pesas geométricas (izquierda cian, derecha esmeralda/acento alt)
    let p_h_big = size * 0.24;
    let p_h_sm = size * 0.15;
    let p_w = size * 0.065;
    let y = center.y;

    let l_big = Rect::from_center_size(egui::pos2(center.x - size * 0.255, y), egui::vec2(p_w, p_h_big));
    let l_sm = Rect::from_center_size(egui::pos2(center.x - size * 0.33, y), egui::vec2(p_w * 0.72, p_h_sm));
    let r_big = Rect::from_center_size(egui::pos2(center.x + size * 0.255, y), egui::vec2(p_w, p_h_big));
    let r_sm = Rect::from_center_size(egui::pos2(center.x + size * 0.33, y), egui::vec2(p_w * 0.72, p_h_sm));

    painter.rect_filled(l_big, Rounding::same(size * 0.025), pal.accent);
    painter.rect_filled(l_sm, Rounding::same(size * 0.02), pal.accent);
    painter.rect_filled(r_big, Rounding::same(size * 0.025), pal.accent_alt);
    painter.rect_filled(r_sm, Rounding::same(size * 0.02), pal.accent_alt);

    // Onda de pulso central uniendo las pesas
    let pts = vec![
        egui::pos2(center.x - size * 0.22, y),
        egui::pos2(center.x - size * 0.12, y),
        egui::pos2(center.x - size * 0.075, y + size * 0.07),
        egui::pos2(center.x - size * 0.015, y - size * 0.18),
        egui::pos2(center.x + size * 0.045, y + size * 0.16),
        egui::pos2(center.x + size * 0.095, y - size * 0.05),
        egui::pos2(center.x + size * 0.13, y),
        egui::pos2(center.x + size * 0.22, y),
    ];

    let glow = Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 88);
    painter.add(Shape::line(pts.clone(), Stroke::new((size * 0.09).max(3.5), glow)));
    painter.add(Shape::line(pts, Stroke::new((size * 0.042).max(2.0), Color32::from_rgb(160, 255, 245))));
}

#[derive(Clone, Copy)]
pub enum Icono {
    Inicio,
    Dias,
    Ejercicios,
    Entreno,
    Ajustes,
    Mas,
    Check,
    Usuario,
    Fuego,
    Basura,
    Volver,
    Sol,
    Luna,
}

pub fn dibujar_icono(painter: &egui::Painter, c: Pos2, size: f32, icono: Icono, color: Color32) {
    let s = size * 0.44;
    let st = Stroke::new((size * 0.088).max(1.5), color);
    match icono {
        Icono::Inicio => {
            let pts = vec![
                egui::pos2(c.x - s, c.y + s * 0.05),
                egui::pos2(c.x, c.y - s * 0.85),
                egui::pos2(c.x + s, c.y + s * 0.05),
            ];
            painter.add(Shape::line(pts, st));
            let base = Rect::from_min_max(
                egui::pos2(c.x - s * 0.68, c.y - s * 0.05),
                egui::pos2(c.x + s * 0.68, c.y + s * 0.88),
            );
            painter.rect_stroke(base, Rounding::same(2.0), st);
        }
        Icono::Dias => {
            let box_r = Rect::from_center_size(c + egui::vec2(0.0, s * 0.1), egui::vec2(s * 1.75, s * 1.55));
            painter.rect_stroke(box_r, Rounding::same(3.0), st);
            painter.line_segment(
                [
                    egui::pos2(box_r.left(), box_r.top() + s * 0.5),
                    egui::pos2(box_r.right(), box_r.top() + s * 0.5),
                ],
                st,
            );
            painter.line_segment([egui::pos2(c.x - s * 0.45, box_r.top() - s * 0.28), egui::pos2(c.x - s * 0.45, box_r.top() + s * 0.14)], st);
            painter.line_segment([egui::pos2(c.x + s * 0.45, box_r.top() - s * 0.28), egui::pos2(c.x + s * 0.45, box_r.top() + s * 0.14)], st);
            painter.circle_filled(egui::pos2(c.x - s * 0.35, c.y + s * 0.35), (size * 0.07).max(1.4), color);
            painter.circle_filled(egui::pos2(c.x + s * 0.35, c.y + s * 0.35), (size * 0.07).max(1.4), color);
        }
        Icono::Ejercicios => {
            painter.line_segment([egui::pos2(c.x - s * 0.9, c.y), egui::pos2(c.x + s * 0.9, c.y)], st);
            painter.line_segment([egui::pos2(c.x - s * 0.55, c.y - s * 0.58), egui::pos2(c.x - s * 0.55, c.y + s * 0.58)], Stroke::new(st.width * 1.5, color));
            painter.line_segment([egui::pos2(c.x + s * 0.55, c.y - s * 0.58), egui::pos2(c.x + s * 0.55, c.y + s * 0.58)], Stroke::new(st.width * 1.5, color));
            painter.line_segment([egui::pos2(c.x - s * 0.85, c.y - s * 0.34), egui::pos2(c.x - s * 0.85, c.y + s * 0.34)], st);
            painter.line_segment([egui::pos2(c.x + s * 0.85, c.y - s * 0.34), egui::pos2(c.x + s * 0.85, c.y + s * 0.34)], st);
        }
        Icono::Entreno => {
            painter.circle_stroke(c + egui::vec2(0.0, s * 0.1), s * 0.82, st);
            painter.line_segment([egui::pos2(c.x - s * 0.3, c.y - s * 0.92), egui::pos2(c.x + s * 0.3, c.y - s * 0.92)], st);
            painter.line_segment([c + egui::vec2(0.0, s * 0.1), egui::pos2(c.x + s * 0.36, c.y - s * 0.25)], st);
        }
        Icono::Ajustes => {
            painter.circle_stroke(c, s * 0.48, st);
            for i in 0..6 {
                let ang = (i as f32) * TAU / 6.0;
                let dir = egui::vec2(ang.cos(), ang.sin());
                painter.line_segment([c + dir * (s * 0.62), c + dir * (s * 0.96)], Stroke::new(st.width * 1.3, color));
            }
        }
        Icono::Mas => {
            painter.line_segment([egui::pos2(c.x - s * 0.75, c.y), egui::pos2(c.x + s * 0.75, c.y)], st);
            painter.line_segment([egui::pos2(c.x, c.y - s * 0.75), egui::pos2(c.x, c.y + s * 0.75)], st);
        }
        Icono::Check => {
            let pts = vec![
                egui::pos2(c.x - s * 0.72, c.y + s * 0.05),
                egui::pos2(c.x - s * 0.18, c.y + s * 0.58),
                egui::pos2(c.x + s * 0.76, c.y - s * 0.52),
            ];
            painter.add(Shape::line(pts, Stroke::new(st.width * 1.25, color)));
        }
        Icono::Usuario => {
            painter.circle_stroke(egui::pos2(c.x, c.y - s * 0.38), s * 0.38, st);
            let arc: Vec<Pos2> = (0..=12)
                .map(|i| {
                    let a = PI + (i as f32 / 12.0) * PI;
                    egui::pos2(c.x + a.cos() * s * 0.78, c.y + s * 0.85 + a.sin() * s * 0.62)
                })
                .collect();
            painter.add(Shape::line(arc, st));
        }
        Icono::Fuego => {
            let pts = vec![
                egui::pos2(c.x, c.y - s * 0.9),
                egui::pos2(c.x + s * 0.68, c.y + s * 0.18),
                egui::pos2(c.x + s * 0.32, c.y + s * 0.85),
                egui::pos2(c.x - s * 0.32, c.y + s * 0.85),
                egui::pos2(c.x - s * 0.68, c.y + s * 0.18),
            ];
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icono::Basura => {
            let body = Rect::from_min_max(
                egui::pos2(c.x - s * 0.58, c.y - s * 0.32),
                egui::pos2(c.x + s * 0.58, c.y + s * 0.82),
            );
            painter.rect_stroke(body, Rounding::same(2.0), st);
            painter.line_segment([egui::pos2(c.x - s * 0.78, c.y - s * 0.34), egui::pos2(c.x + s * 0.78, c.y - s * 0.34)], st);
            painter.line_segment([egui::pos2(c.x - s * 0.28, c.y - s * 0.68), egui::pos2(c.x + s * 0.28, c.y - s * 0.68)], st);
        }
        Icono::Volver => {
            let pts = vec![
                egui::pos2(c.x + s * 0.35, c.y - s * 0.68),
                egui::pos2(c.x - s * 0.42, c.y),
                egui::pos2(c.x + s * 0.35, c.y + s * 0.68),
            ];
            painter.add(Shape::line(pts, st));
        }
        Icono::Sol => {
            painter.circle_stroke(c, s * 0.42, st);
            for i in 0..8 {
                let a = (i as f32) * TAU / 8.0;
                let d = egui::vec2(a.cos(), a.sin());
                painter.line_segment([c + d * (s * 0.64), c + d * (s * 0.94)], st);
            }
        }
        Icono::Luna => {
            painter.circle_filled(c, s * 0.72, color);
            painter.circle_filled(c + egui::vec2(s * 0.34, -s * 0.22), s * 0.62, Color32::from_rgb(12, 22, 38));
        }
    }
}

pub fn anillo_temporizador(
    ui: &mut egui::Ui,
    pal: &Palette,
    progreso: f32,
    tiempo_txt: &str,
    etiqueta_txt: &str,
    color_arco: Color32,
    size: f32,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let painter = ui.painter();
    let center = rect.center();
    let radius = size * 0.43;

    // Halo difuso y disco de vidrio interior
    dibujar_orbe(
        painter,
        center,
        size * 0.48,
        Color32::from_rgba_unmultiplied(color_arco.r(), color_arco.g(), color_arco.b(), 64),
    );
    painter.circle_filled(center, radius - 4.0, pal.glass_fill);
    painter.circle_stroke(center, radius - 4.0, Stroke::new(1.0, pal.glass_border));

    // Pista base
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(11.0, Color32::from_rgba_unmultiplied(255, 255, 255, if pal.dark_mode { 28 } else { 110 })),
    );

    // Arco de progreso con resplandor
    let p = progreso.clamp(0.0, 1.0);
    if p > 0.004 {
        let segs = ((72.0 * p) as usize).max(2);
        let pts: Vec<Pos2> = (0..=segs)
            .map(|i| {
                let frac = i as f32 / segs as f32;
                let ang = -PI * 0.5 + frac * p * TAU;
                egui::pos2(center.x + ang.cos() * radius, center.y + ang.sin() * radius)
            })
            .collect();
        let glow = Color32::from_rgba_unmultiplied(color_arco.r(), color_arco.g(), color_arco.b(), 72);
        painter.add(Shape::line(pts.clone(), Stroke::new(19.0, glow)));
        if let Some(&fin) = pts.last() {
            painter.add(Shape::line(pts, Stroke::new(10.5, color_arco)));
            painter.circle_filled(fin, 7.0, Color32::WHITE);
        }
    }

    painter.text(
        center - egui::vec2(0.0, size * 0.04),
        egui::Align2::CENTER_CENTER,
        tiempo_txt,
        FontId::proportional(size * 0.25),
        pal.text_primary,
    );
    painter.text(
        center + egui::vec2(0.0, size * 0.145),
        egui::Align2::CENTER_CENTER,
        etiqueta_txt,
        FontId::proportional(size * 0.068),
        color_arco,
    );
}
