use crate::models::{AjustesApp, ModoFondo, TemaAcento};
use eframe::egui::{
    self, Color32, FontId, Margin, Mesh, Pos2, Rect, Rounding, Sense, Shape, Stroke, Vec2,
};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
pub struct Palette {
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
    pub glass_rim_top: Color32,
    pub glass_rim_side: Color32,
    pub glass_rim_bottom: Color32,
    pub glass_highlight: Color32,
    pub glass_sheen_top: Color32,
    pub glass_shadow: Color32,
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

pub fn accent_swatch(tema: TemaAcento) -> Color32 {
    match tema {
        TemaAcento::TitanioHielo => Color32::from_rgb(142, 184, 228),
        TemaAcento::ZafiroProfundo => Color32::from_rgb(76, 144, 232),
        TemaAcento::PlatinoPuro => Color32::from_rgb(208, 216, 228),
        TemaAcento::BronceOscuro => Color32::from_rgb(204, 164, 114),
    }
}

pub fn avatar_tone(idx: usize) -> (Color32, Color32) {
    // (borde metálico sutil, núcleo obsidiana)
    const TONES: [(Color32, Color32); 6] = [
        (Color32::from_rgb(152, 188, 224), Color32::from_rgb(22, 30, 42)),
        (Color32::from_rgb(184, 194, 208), Color32::from_rgb(26, 30, 38)),
        (Color32::from_rgb(198, 166, 124), Color32::from_rgb(32, 28, 24)),
        (Color32::from_rgb(112, 162, 220), Color32::from_rgb(18, 28, 42)),
        (Color32::from_rgb(122, 178, 162), Color32::from_rgb(18, 32, 30)),
        (Color32::from_rgb(162, 152, 204), Color32::from_rgb(26, 24, 38)),
    ];
    TONES[idx % TONES.len()]
}

impl Palette {
    pub fn from_ajustes(ajustes: &AjustesApp) -> Self {
        let obs = ajustes.modo_fondo == ModoFondo::Oscuro;
        let inten = ajustes.intensidad_cristal.clamp(0.3, 1.0);

        let (accent, accent_soft) = match ajustes.acento {
            TemaAcento::TitanioHielo => (
                Color32::from_rgb(148, 192, 236),
                Color32::from_rgb(212, 226, 242),
            ),
            TemaAcento::ZafiroProfundo => (
                Color32::from_rgb(78, 146, 234),
                Color32::from_rgb(156, 198, 246),
            ),
            TemaAcento::PlatinoPuro => (
                Color32::from_rgb(214, 222, 232),
                Color32::from_rgb(154, 166, 182),
            ),
            TemaAcento::BronceOscuro => (
                Color32::from_rgb(206, 166, 114),
                Color32::from_rgb(232, 206, 168),
            ),
        };

        let (bg_top, bg_mid, bg_bottom, base_r, base_g, base_b) = if obs {
            (
                Color32::from_rgb(5, 7, 11),
                Color32::from_rgb(9, 13, 20),
                Color32::from_rgb(4, 5, 8),
                18_u8,
                24_u8,
                34_u8,
            )
        } else {
            (
                Color32::from_rgb(15, 19, 27),
                Color32::from_rgb(22, 28, 38),
                Color32::from_rgb(12, 15, 22),
                32_u8,
                40_u8,
                54_u8,
            )
        };

        let a_card = (118.0 + inten * 58.0) as u8;
        let a_elev = (146.0 + inten * 64.0) as u8;
        let a_hero = (132.0 + inten * 60.0) as u8;

        Self {
            bg_top,
            bg_mid,
            bg_bottom,
            caustic_a: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), if obs { 38 } else { 44 }),
            caustic_b: Color32::from_rgba_unmultiplied(72, 92, 128, if obs { 42 } else { 48 }),
            caustic_c: Color32::from_rgba_unmultiplied(accent_soft.r(), accent_soft.g(), accent_soft.b(), if obs { 24 } else { 30 }),
            dot_grid: Color32::from_rgba_unmultiplied(210, 222, 240, if obs { 11 } else { 15 }),

            glass_fill: Color32::from_rgba_unmultiplied(base_r, base_g, base_b, a_card),
            glass_fill_elevated: Color32::from_rgba_unmultiplied(
                base_r.saturating_add(12),
                base_g.saturating_add(14),
                base_b.saturating_add(18),
                a_elev,
            ),
            glass_fill_hero: Color32::from_rgba_unmultiplied(
                base_r.saturating_add(10),
                base_g.saturating_add(16),
                base_b.saturating_add(24),
                a_hero,
            ),
            glass_rim_top: Color32::from_rgba_unmultiplied(228, 238, 252, (48.0 + inten * 40.0) as u8),
            glass_rim_side: Color32::from_rgba_unmultiplied(150, 168, 196, (26.0 + inten * 24.0) as u8),
            glass_rim_bottom: Color32::from_rgba_unmultiplied(200, 218, 244, (14.0 + inten * 14.0) as u8),
            glass_highlight: Color32::from_rgba_unmultiplied(245, 250, 255, (72.0 + inten * 62.0) as u8),
            glass_sheen_top: Color32::from_rgba_unmultiplied(232, 242, 255, (10.0 + inten * 12.0) as u8),
            glass_shadow: Color32::from_rgba_unmultiplied(0, 0, 0, 88),
            glass_shadow_deep: Color32::from_rgba_unmultiplied(0, 0, 0, 128),

            text_primary: Color32::from_rgb(240, 244, 250),
            text_secondary: Color32::from_rgb(166, 178, 196),
            text_muted: Color32::from_rgb(108, 120, 138),

            accent,
            accent_soft,
            accent_glow: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 38),
            accent_line: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 125),
            on_accent: Color32::from_rgb(8, 11, 16),

            success: Color32::from_rgb(84, 176, 140),
            warning: Color32::from_rgb(212, 160, 86),
            danger: Color32::from_rgb(204, 96, 108),
        }
    }
}

pub fn aplicar_estilo_global(ctx: &egui::Context, pal: &Palette) {
    let mut style = (*ctx.style()).clone();
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_width = 3.0;
    style.spacing.scroll.bar_inner_margin = 2.0;

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = pal.glass_fill_elevated;
    visuals.override_text_color = Some(pal.text_primary);
    visuals.selection.bg_fill = pal.accent_glow;
    visuals.selection.stroke = Stroke::new(1.1, pal.accent);

    visuals.widgets.noninteractive.bg_fill = pal.glass_fill;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(0.8, pal.glass_rim_side);

    visuals.widgets.inactive.bg_fill = Color32::from_rgba_unmultiplied(18, 24, 34, 180);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.glass_rim_side);
    visuals.widgets.inactive.rounding = Rounding::same(14.0);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text_primary);

    visuals.widgets.hovered.bg_fill = pal.glass_fill_elevated;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.1, pal.accent_line);
    visuals.widgets.hovered.rounding = Rounding::same(14.0);

    visuals.widgets.active.bg_fill = pal.accent_glow;
    visuals.widgets.active.bg_stroke = Stroke::new(1.3, pal.accent);
    visuals.widgets.active.rounding = Rounding::same(14.0);

    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn dibujar_glow_radial(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    let segs = 32_usize;
    let mid_r = radius * 0.50;
    let mid_col = Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        (color.a() as f32 * 0.34) as u8,
    );
    let edge_col = Color32::TRANSPARENT;

    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);

    for i in 0..=segs {
        let ang = (i as f32 / segs as f32) * TAU;
        let (s, c) = ang.sin_cos();
        mesh.colored_vertex(egui::pos2(center.x + c * mid_r, center.y + s * mid_r), mid_col);
    }
    let outer_start = mesh.vertices.len() as u32;
    for i in 0..=segs {
        let ang = (i as f32 / segs as f32) * TAU;
        let (s, c) = ang.sin_cos();
        mesh.colored_vertex(egui::pos2(center.x + c * radius, center.y + s * radius), edge_col);
    }

    for i in 0..segs as u32 {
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
    animar: bool,
) {
    // Gradiente obsidiana suave de fondo sin bandas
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

    // Cáusticas de luz metálica líquida flotando lentamente
    let p1 = egui::pos2(
        rect.left() + w * (0.18 + 0.16 * (t * 0.16).sin()),
        rect.top() + h * (0.12 + 0.08 * (t * 0.13).cos()),
    );
    let p2 = egui::pos2(
        rect.left() + w * (0.86 + 0.12 * (t * 0.14 + 1.8).cos()),
        rect.top() + h * (0.36 + 0.11 * (t * 0.17).sin()),
    );
    let p3 = egui::pos2(
        rect.left() + w * (0.28 + 0.14 * (t * 0.12 + 3.1).sin()),
        rect.top() + h * (0.78 + 0.09 * (t * 0.15).cos()),
    );
    let p4 = egui::pos2(
        rect.left() + w * (0.76 + 0.11 * (t * 0.11 + 0.6).cos()),
        rect.top() + h * (0.86 + 0.07 * (t * 0.14).sin()),
    );

    dibujar_glow_radial(painter, p1, r_base, pal.caustic_a);
    dibujar_glow_radial(painter, p2, r_base * 0.92, pal.caustic_b);
    dibujar_glow_radial(painter, p3, r_base * 0.88, pal.caustic_c);
    dibujar_glow_radial(painter, p4, r_base * 0.72, pal.caustic_b);

    // Malla arquitectónica ultra sutil para acentuar la refracción del vidrio
    let step = 38.0;
    let mut x = rect.left() + 18.0;
    while x < rect.right() {
        let mut y = rect.top() + 18.0;
        while y < rect.bottom() {
            painter.circle_filled(egui::pos2(x, y), 0.85, pal.dot_grid);
            y += step;
        }
        x += step;
    }

    // Sutil haz curvo superior tipo reflejo de estudio sobre pantalla oscura
    painter.line_segment(
        [
            egui::pos2(rect.left() - 40.0, rect.top() + h * 0.22),
            egui::pos2(rect.right() + 40.0, rect.top() - 10.0),
        ],
        Stroke::new(44.0, Color32::from_rgba_unmultiplied(220, 232, 250, 7)),
    );
}

fn glint_diagonal_shape(rect: Rect, time: f64, alpha: u8, periodo: f32) -> Option<Shape> {
    if rect.width() < 48.0 || rect.height() < 24.0 || alpha == 0 {
        return None;
    }
    let phase = ((time as f32) % periodo) / periodo;
    if phase > 0.36 {
        return None;
    }
    let p = phase / 0.36;
    let ease = p * p * (3.0 - 2.0 * p);
    let margin = 8.0;
    let min_x = rect.left() + margin;
    let max_x = rect.right() - margin;
    if max_x <= min_x + 4.0 {
        return None;
    }
    let span = (max_x - min_x) + 120.0;
    let cx = min_x - 60.0 + span * ease;
    let hw = (rect.width() * 0.09).clamp(16.0, 34.0);
    let slant = (rect.height() * 0.26).min(30.0);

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
        Color32::from_rgba_unmultiplied(230, 240, 255, a),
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
        pal.glass_rim_top,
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
    // Doble sombra difusa para flotación real
    bg.push(Shape::rect_filled(
        rect.translate(egui::vec2(0.0, 9.0)).expand(2.0),
        Rounding::same(rounding + 2.0),
        Color32::from_rgba_unmultiplied(0, 0, 0, 44),
    ));
    bg.push(Shape::rect_filled(
        rect.translate(egui::vec2(0.0, 4.0)),
        r,
        pal.glass_shadow,
    ));
    // Núcleo de vidrio ahumado
    bg.push(Shape::rect_filled(rect, r, fill));
    // Franja superior de refracción interna (espesor del vidrio)
    let lip_h = (rect.height() * 0.30).min(24.0);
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
    // Brillo diagonal animado en tarjetas destacadas
    if with_sheen {
        if let Some(glint) = glint_diagonal_shape(rect, time, 18, 6.2) {
            bg.push(glint);
        }
    }
    ui.painter().set(bg_slot, Shape::Vec(bg));

    let mut fg = Vec::with_capacity(4);
    // Borde interior sutil lateral
    fg.push(Shape::rect_stroke(rect, r, Stroke::new(1.0, border)));
    // Menisco especular superior (reflejo metálico de cristal líquido)
    let inset = rounding.max(12.0).min(rect.width() * 0.25);
    fg.push(Shape::line_segment(
        [
            egui::pos2(rect.left() + inset, rect.top() + 0.8),
            egui::pos2(rect.right() - inset, rect.top() + 0.8),
        ],
        Stroke::new(1.3, pal.glass_highlight),
    ));
    // Rebote inferior ultra tenue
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

pub fn badge_pill(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) {
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(99.0))
        .stroke(Stroke::new(0.8, Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 88)))
        .inner_margin(Margin::symmetric(9.0, 3.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(10.5).strong().color(fg));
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
    let draw_rect = rect.shrink(press_t * 2.0);
    let painter = ui.painter();
    let r = Rounding::same((alto * 0.36).min(16.0));

    let (fill, border, text_col) = if destacado {
        let base = if press_t > 0.25 {
            pal.accent_soft
        } else {
            pal.accent
        };
        (
            base,
            Color32::from_rgba_unmultiplied(255, 255, 255, 165),
            pal.on_accent,
        )
    } else if press_t > 0.2 || resp.hovered() {
        (pal.glass_fill_elevated, pal.accent_line, pal.text_primary)
    } else {
        (pal.glass_fill, pal.glass_rim_side, pal.text_primary)
    };

    // Halo sutil para botones principales
    if destacado {
        painter.rect_filled(
            draw_rect.expand(2.5),
            Rounding::same((alto * 0.42).min(18.0)),
            Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 36),
        );
    } else {
        painter.rect_filled(
            draw_rect.translate(egui::vec2(0.0, 2.5)),
            r,
            Color32::from_rgba_unmultiplied(0, 0, 0, 56),
        );
    }

    painter.rect_filled(draw_rect, r, fill);

    // Brillo superior de lámina de vidrio
    let sheen_rect = Rect::from_min_max(
        draw_rect.left_top() + egui::vec2(2.0, 1.5),
        egui::pos2(draw_rect.right() - 2.0, draw_rect.top() + draw_rect.height() * 0.42),
    );
    painter.rect_filled(
        sheen_rect,
        Rounding {
            nw: ((alto * 0.34).min(15.0) - 1.0).max(0.0),
            ne: ((alto * 0.34).min(15.0) - 1.0).max(0.0),
            sw: 4.0,
            se: 4.0,
        },
        Color32::from_rgba_unmultiplied(255, 255, 255, if destacado { 56 } else { 14 }),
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
            Color32::from_rgba_unmultiplied(255, 255, 255, if destacado { 165 } else { 68 }),
        ),
    );

    painter.text(
        draw_rect.center(),
        egui::Align2::CENTER_CENTER,
        texto,
        FontId::proportional((alto * 0.33).clamp(12.0, 16.0)),
        text_col,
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
        ui.ctx().animate_bool_with_time(resp.id, *activo, 0.18)
    } else if *activo {
        1.0
    } else {
        0.0
    };

    let painter = ui.painter();
    let track_fill = Color32::from_rgba_unmultiplied(
        (20.0 + (pal.accent.r() as f32 - 20.0) * t) as u8,
        (26.0 + (pal.accent.g() as f32 - 26.0) * t) as u8,
        (36.0 + (pal.accent.b() as f32 - 36.0) * t) as u8,
        (165.0 + 48.0 * t) as u8,
    );
    let track_stroke = if *activo {
        Color32::from_rgba_unmultiplied(255, 255, 255, 130)
    } else {
        pal.glass_rim_side
    };

    painter.rect_filled(rect, Rounding::same(14.0), track_fill);
    painter.rect_stroke(rect, Rounding::same(14.0), Stroke::new(1.0, track_stroke));

    let x_min = rect.left() + 14.0;
    let x_max = rect.right() - 14.0;
    let knob = egui::pos2(x_min + (x_max - x_min) * t, rect.center().y);
    painter.circle_filled(knob + egui::vec2(0.0, 1.5), 10.5, pal.glass_shadow);
    painter.circle_filled(knob, 10.0, if *activo { pal.on_accent } else { Color32::from_rgb(218, 226, 238) });
    painter.circle_stroke(knob, 10.0, Stroke::new(0.8, Color32::from_rgba_unmultiplied(255, 255, 255, 140)));

    resp
}

pub fn dibujar_logo(
    painter: &egui::Painter,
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
    let outer_r = Rounding::same(size * 0.27);
    let inner_rect = rect.shrink(size * 0.068);
    let inner_r = Rounding::same(size * 0.215);

    // Resplandor ambiental profundo (sin saturar)
    dibujar_glow_radial(
        painter,
        center,
        size * (0.76 + 0.06 * breath),
        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), (34.0 + 18.0 * breath) as u8),
    );

    // Sombra suave bajo el emblema
    painter.rect_filled(
        rect.translate(egui::vec2(0.0, size * 0.05)),
        outer_r,
        Color32::from_rgba_unmultiplied(0, 0, 0, 105),
    );

    // Bisel exterior de titanio cepillado
    painter.rect_filled(rect, outer_r, Color32::from_rgb(138, 148, 162));
    painter.rect_stroke(
        rect,
        outer_r,
        Stroke::new(1.2, Color32::from_rgba_unmultiplied(240, 246, 255, 165)),
    );

    // Núcleo obsidiana ahumado
    painter.rect_filled(inner_rect, inner_r, Color32::from_rgb(11, 14, 20));
    painter.rect_stroke(
        inner_rect,
        inner_r,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(200, 218, 240, 56)),
    );

    // Reflejo óptico superior del cristal
    let top_glass = Rect::from_min_max(
        inner_rect.left_top() + egui::vec2(size * 0.03, size * 0.025),
        egui::pos2(inner_rect.right() - size * 0.03, inner_rect.top() + inner_rect.height() * 0.42),
    );
    painter.rect_filled(
        top_glass,
        Rounding {
            nw: size * 0.18,
            ne: size * 0.18,
            sw: size * 0.04,
            se: size * 0.04,
        },
        Color32::from_rgba_unmultiplied(220, 232, 248, 22),
    );

    // Pesas metálicas en plata / platino cepillado
    let y = center.y;
    let p_w = size * 0.068;
    let p_h_big = size * 0.255;
    let p_h_sm = size * 0.16;
    let plate_col = Color32::from_rgb(208, 216, 228);
    let plate_dark = Color32::from_rgb(142, 152, 168);

    for side in [-1.0_f32, 1.0_f32] {
        let big = Rect::from_center_size(
            egui::pos2(center.x + side * size * 0.245, y),
            egui::vec2(p_w, p_h_big),
        );
        let sm = Rect::from_center_size(
            egui::pos2(center.x + side * size * 0.32, y),
            egui::vec2(p_w * 0.72, p_h_sm),
        );
        let cap = Rect::from_center_size(
            egui::pos2(center.x + side * size * 0.365, y),
            egui::vec2(p_w * 0.42, size * 0.045),
        );
        painter.rect_filled(big, Rounding::same(size * 0.02), plate_col);
        painter.rect_filled(sm, Rounding::same(size * 0.018), plate_dark);
        painter.rect_filled(cap, Rounding::same(size * 0.012), plate_col);
        painter.line_segment(
            [
                egui::pos2(big.left() + 1.0, big.top() + 2.0),
                egui::pos2(big.right() - 1.0, big.top() + 2.0),
            ],
            Stroke::new(1.0, Color32::WHITE),
        );
    }

    // Onda ECG en tono hielo-plata / acento
    let pts = vec![
        egui::pos2(center.x - size * 0.21, y),
        egui::pos2(center.x - size * 0.115, y),
        egui::pos2(center.x - size * 0.072, y + size * 0.075),
        egui::pos2(center.x - size * 0.014, y - size * 0.175),
        egui::pos2(center.x + size * 0.042, y + size * 0.155),
        egui::pos2(center.x + size * 0.088, y - size * 0.055),
        egui::pos2(center.x + size * 0.122, y),
        egui::pos2(center.x + size * 0.21, y),
    ];

    painter.add(Shape::line(
        pts.clone(),
        Stroke::new((size * 0.068).max(3.0), Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 54)),
    ));
    painter.add(Shape::line(
        pts.clone(),
        Stroke::new((size * 0.032).max(1.8), pal.accent),
    ));

    // Pulso luminoso viajando a través de la onda
    if animar {
        let p = ((time as f32) * 0.45).fract();
        let segs = pts.len() - 1;
        let scaled = p * segs as f32;
        let idx = (scaled as usize).min(segs - 1);
        let frac = scaled - idx as f32;
        let a = pts[idx];
        let b = pts[idx + 1];
        let spark = egui::pos2(a.x + (b.x - a.x) * frac, a.y + (b.y - a.y) * frac);
        dibujar_glow_radial(
            painter,
            spark,
            size * 0.095,
            Color32::from_rgba_unmultiplied(235, 245, 255, 165),
        );
        painter.circle_filled(spark, (size * 0.024).max(1.8), Color32::WHITE);
    }

    if animar {
        if let Some(glint) = glint_diagonal_shape(inner_rect, time, 22, 5.4) {
            painter.add(glint);
        }
    }
}

#[derive(Clone, Copy)]
pub enum Icono {
    Inicio,
    Dias,
    Ejercicios,
    Entreno,
    Ajustes,
    Check,
}

pub fn dibujar_icono(painter: &egui::Painter, c: Pos2, size: f32, icono: Icono, color: Color32) {
    let s = size * 0.44;
    let st = Stroke::new((size * 0.082).max(1.4), color);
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
            let box_r = Rect::from_center_size(c + egui::vec2(0.0, s * 0.10), egui::vec2(s * 1.72, s * 1.52));
            painter.rect_stroke(box_r, Rounding::same(3.0), st);
            painter.line_segment(
                [
                    egui::pos2(box_r.left(), box_r.top() + s * 0.50),
                    egui::pos2(box_r.right(), box_r.top() + s * 0.50),
                ],
                st,
            );
            painter.line_segment([egui::pos2(c.x - s * 0.44, box_r.top() - s * 0.25), egui::pos2(c.x - s * 0.44, box_r.top() + s * 0.14)], st);
            painter.line_segment([egui::pos2(c.x + s * 0.44, box_r.top() - s * 0.25), egui::pos2(c.x + s * 0.44, box_r.top() + s * 0.14)], st);
            painter.circle_filled(egui::pos2(c.x - s * 0.34, c.y + s * 0.36), (size * 0.068).max(1.3), color);
            painter.circle_filled(egui::pos2(c.x + s * 0.34, c.y + s * 0.36), (size * 0.068).max(1.3), color);
        }
        Icono::Ejercicios => {
            painter.line_segment([egui::pos2(c.x - s * 0.90, c.y), egui::pos2(c.x + s * 0.90, c.y)], st);
            painter.line_segment([egui::pos2(c.x - s * 0.54, c.y - s * 0.56), egui::pos2(c.x - s * 0.54, c.y + s * 0.56)], Stroke::new(st.width * 1.5, color));
            painter.line_segment([egui::pos2(c.x + s * 0.54, c.y - s * 0.56), egui::pos2(c.x + s * 0.54, c.y + s * 0.56)], Stroke::new(st.width * 1.5, color));
            painter.line_segment([egui::pos2(c.x - s * 0.84, c.y - s * 0.32), egui::pos2(c.x - s * 0.84, c.y + s * 0.32)], st);
            painter.line_segment([egui::pos2(c.x + s * 0.84, c.y - s * 0.32), egui::pos2(c.x + s * 0.84, c.y + s * 0.32)], st);
        }
        Icono::Entreno => {
            painter.circle_stroke(c + egui::vec2(0.0, s * 0.10), s * 0.80, st);
            painter.line_segment([egui::pos2(c.x - s * 0.28, c.y - s * 0.90), egui::pos2(c.x + s * 0.28, c.y - s * 0.90)], st);
            painter.line_segment([c + egui::vec2(0.0, s * 0.10), egui::pos2(c.x + s * 0.34, c.y - s * 0.24)], st);
        }
        Icono::Ajustes => {
            painter.circle_stroke(c, s * 0.45, st);
            for i in 0..6 {
                let ang = (i as f32) * TAU / 6.0;
                let d = egui::vec2(ang.cos(), ang.sin());
                painter.line_segment([c + d * (s * 0.62), c + d * (s * 0.94)], Stroke::new(st.width * 1.3, color));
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

    // Halo volumétrico pulsante alrededor del cronógrafo
    dibujar_glow_radial(
        painter,
        center,
        size * (0.49 + 0.03 * pulse),
        Color32::from_rgba_unmultiplied(
            color_arco.r(),
            color_arco.g(),
            color_arco.b(),
            (28.0 + 34.0 * pulse) as u8,
        ),
    );

    // Disco de cristal ahumado central con doble bisel
    painter.circle_filled(center, radius - 4.0, Color32::from_rgba_unmultiplied(10, 14, 22, 195));
    painter.circle_stroke(center, radius - 4.0, Stroke::new(1.0, pal.glass_rim_side));

    // Marcas de precisión tipo cronógrafo (60 divisiones)
    let outer_tick = radius + size * 0.055;
    for i in 0..60 {
        let ang = -PI * 0.5 + (i as f32 / 60.0) * TAU;
        let dir = egui::vec2(ang.cos(), ang.sin());
        let es_mayor = i % 5 == 0;
        let inner = outer_tick - if es_mayor { 7.5 } else { 3.5 };
        let col = if es_mayor {
            Color32::from_rgba_unmultiplied(210, 222, 240, 96)
        } else {
            Color32::from_rgba_unmultiplied(160, 174, 196, 36)
        };
        painter.line_segment([center + dir * inner, center + dir * outer_tick], Stroke::new(if es_mayor { 1.3 } else { 0.8 }, col));
    }

    // Pista base del arco
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(8.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
    );

    // Arco de progreso con halo fino y punto especular
    let p = progreso.clamp(0.0, 1.0);
    if p > 0.004 {
        let segs = ((80.0 * p) as usize).max(2);
        let pts: Vec<Pos2> = (0..=segs)
            .map(|i| {
                let frac = i as f32 / segs as f32;
                let ang = -PI * 0.5 + frac * p * TAU;
                egui::pos2(center.x + ang.cos() * radius, center.y + ang.sin() * radius)
            })
            .collect();
        painter.add(Shape::line(
            pts.clone(),
            Stroke::new(15.0, Color32::from_rgba_unmultiplied(color_arco.r(), color_arco.g(), color_arco.b(), 46)),
        ));
        if let Some(&fin) = pts.last() {
            painter.add(Shape::line(pts, Stroke::new(7.5, color_arco)));
            dibujar_glow_radial(
                painter,
                fin,
                14.0,
                Color32::from_rgba_unmultiplied(color_arco.r(), color_arco.g(), color_arco.b(), 145),
            );
            painter.circle_filled(fin, 5.2, Color32::WHITE);
        }
    }

    painter.text(
        center - egui::vec2(0.0, size * 0.045),
        egui::Align2::CENTER_CENTER,
        tiempo_txt,
        FontId::proportional(size * 0.24),
        pal.text_primary,
    );
    painter.text(
        center + egui::vec2(0.0, size * 0.145),
        egui::Align2::CENTER_CENTER,
        etiqueta_txt,
        FontId::proportional(size * 0.058),
        color_arco,
    );
}
