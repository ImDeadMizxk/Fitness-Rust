use crate::state::{ease_in_out, ease_out_cubic, FitnessApp};
use crate::theme::{self, Palette};
use eframe::egui::{self, Align2, Color32, Margin, Pos2, Rect, Rounding, Sense, Shape, Stroke};
use std::f32::consts::{PI, TAU};
use std::time::{Duration, Instant};

impl FitnessApp {
    pub(crate) fn render_splash(&mut self, ctx: &egui::Context, pal: &Palette) {
        if !self.splash.activo {
            return;
        }
        let elapsed = self.splash.inicio.elapsed().as_secs_f32();
        let dur = self.splash.duracion;
        if elapsed >= dur {
            self.splash.activo = false;
            return;
        }
        ctx.request_repaint();

        let p_idx = self.data.perfil_activo_idx();
        let tiene_nombre = self.data.perfiles[p_idx].tiene_nombre_personalizado();
        let perfil_id = self.data.perfiles[p_idx].id;
        let perfil_nom = self.data.perfiles[p_idx].nombre.clone();
        let perfil_col = self.data.perfiles[p_idx].avatar_color_idx;
        let tex_avatar = if tiene_nombre {
            self.obtener_textura_avatar(ctx, perfil_id)
        } else {
            None
        };

        // Desvanecimiento global al salir (2.15s -> 2.60s)
        let exit_alpha = if elapsed > dur - 0.45 {
            1.0 - ease_in_out((elapsed - (dur - 0.45)) / 0.45)
        } else {
            1.0
        };
        let with_a = |c: Color32, f: f32| -> Color32 {
            Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * f * exit_alpha) as u8)
        };

        let screen = ctx.screen_rect();
        let mut saltar = false;

        egui::Area::new(egui::Id::new("splash_bienvenida"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::ZERO)
            .interactable(true)
            .show(ctx, |ui| {
                let resp = ui.allocate_response(screen.size(), Sense::click());
                if resp.clicked() && elapsed > 0.30 {
                    saltar = true;
                }

                let painter = ui.painter();
                painter.rect_filled(screen, Rounding::ZERO, with_a(pal.bg_solid, 1.0));

                let center = screen.center() - egui::vec2(0.0, 26.0);

                // Etapa 1: Resplandor cálido + Logo + arco durazno (0.0 -> 0.65s)
                let t1 = ease_out_cubic(elapsed / 0.58);
                theme::dibujar_glow_radial(
                    painter,
                    center - egui::vec2(0.0, 28.0),
                    screen.width() * (0.28 + 0.32 * t1),
                    with_a(pal.accent, 0.24 * t1),
                );

                let logo_sz = 90.0 * (0.72 + 0.28 * t1);
                let logo_c = center - egui::vec2(0.0, 56.0);
                let arc_t = ease_in_out((elapsed - 0.08) / 0.72);
                if arc_t > 0.01 {
                    let segs = 40;
                    let r_arc = logo_sz * 0.62;
                    let pts: Vec<Pos2> = (0..=segs)
                        .map(|i| {
                            let f = i as f32 / segs as f32;
                            let ang = -PI * 0.5 + f * arc_t * TAU;
                            egui::pos2(logo_c.x + ang.cos() * r_arc, logo_c.y + ang.sin() * r_arc)
                        })
                        .collect();
                    painter.add(Shape::line(pts, Stroke::new(2.4, with_a(pal.accent, 0.85))));
                }
                if exit_alpha > 0.02 {
                    theme::dibujar_logo(painter, self.logo_tex.as_ref(), logo_c, logo_sz, pal);
                }

                // Etapa 2: "BIENVENIDO A" (0.45s -> 0.95s)
                let t2 = ease_out_cubic((elapsed - 0.45) / 0.48);
                if t2 > 0.01 {
                    let y2 = center.y + 22.0 + (1.0 - t2) * 14.0;
                    painter.text(
                        theme::snap_pos(painter, egui::pos2(center.x, y2)),
                        Align2::CENTER_CENTER,
                        "BIENVENIDO A",
                        theme::font_bold(pal.fs(12.0)),
                        with_a(pal.accent, t2),
                    );
                }

                // Etapa 3: "Fitness Glass" + subrayado de acento (0.68s -> 1.25s)
                let t3 = ease_out_cubic((elapsed - 0.68) / 0.50);
                if t3 > 0.01 {
                    let y3 = center.y + 52.0 + (1.0 - t3) * 16.0;
                    painter.text(
                        theme::snap_pos(painter, egui::pos2(center.x, y3)),
                        Align2::CENTER_CENTER,
                        "Fitness Glass",
                        theme::font_bold(pal.fs(28.0)),
                        with_a(pal.text_primary, t3),
                    );
                    let line_w = 88.0 * ease_out_cubic((elapsed - 0.88) / 0.40);
                    if line_w > 2.0 {
                        let ly = y3 + 22.0;
                        painter.line_segment(
                            [
                                egui::pos2(center.x - line_w * 0.5, ly),
                                egui::pos2(center.x + line_w * 0.5, ly),
                            ],
                            Stroke::new(2.2, with_a(pal.accent, t3)),
                        );
                    }
                }

                // Etapa 4: SOLO si ya puso un nombre personalizado
                if tiene_nombre {
                    let t4 = ease_out_cubic((elapsed - 1.05) / 0.48);
                    if t4 > 0.01 {
                        let g = painter.layout_no_wrap(
                            perfil_nom.clone(),
                            theme::font_bold(pal.fs(16.0)),
                            Color32::WHITE,
                        );
                        let pill_w = (g.size().x + 68.0).clamp(132.0, screen.width() - 60.0);
                        let pill_h = 46.0;
                        let py = center.y + 114.0 + (1.0 - t4) * 16.0;
                        let prect =
                            Rect::from_center_size(egui::pos2(center.x, py), egui::vec2(pill_w, pill_h));
                        painter.rect_filled(prect, Rounding::same(23.0), with_a(pal.glass_fill_elevated, t4));
                        painter.rect_stroke(
                            prect,
                            Rounding::same(23.0),
                            Stroke::new(1.0, with_a(pal.accent_line, t4)),
                        );
                        if t4 * exit_alpha > 0.25 {
                            theme::dibujar_avatar_perfil(
                                painter,
                                egui::pos2(prect.left() + 24.0, prect.center().y),
                                15.0,
                                perfil_col,
                                &perfil_nom,
                                tex_avatar.as_ref(),
                                pal.es_claro,
                            );
                        }
                        painter.text(
                            theme::snap_pos(painter, egui::pos2(prect.left() + 48.0, prect.center().y)),
                            Align2::LEFT_CENTER,
                            &perfil_nom,
                            theme::font_bold(pal.fs(16.0)),
                            with_a(pal.text_primary, t4),
                        );
                    }
                }
            });

        if saltar {
            self.splash.activo = false;
        }
    }

    pub(crate) fn render_toast(&mut self, ctx: &egui::Context, pal: &Palette) {
        let Some(ref t) = self.toast else {
            return;
        };
        if Instant::now() >= t.expira {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(250));
        let top_y = self.data.ajustes.margen_superior + 12.0;
        let bg = if t.es_error {
            pal.danger
        } else {
            pal.pill_active_bg
        };
        let fg = if t.es_error {
            Color32::WHITE
        } else {
            pal.pill_active_fg
        };
        egui::Area::new(egui::Id::new("toast_overlay"))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .anchor(Align2::CENTER_TOP, egui::vec2(0.0, top_y))
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(bg)
                    .rounding(Rounding::same(99.0))
                    .inner_margin(Margin::symmetric(16.0, 9.0))
                    .show(ui, |ui| {
                        ui.label(theme::rich_bold(&t.msg, pal.fs(12.0), fg));
                    });
            });
    }
}
