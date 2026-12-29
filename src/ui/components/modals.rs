use crate::state::FitnessApp;
use crate::theme::{self, Icono, Palette};
use eframe::egui::{self, Color32, Pos2, Rect, Rounding, Sense, Stroke};
use std::path::PathBuf;

impl FitnessApp {
    pub(crate) fn render_modal_recorte(&mut self, ctx: &egui::Context, pal: &Palette) {
        if self.crop.is_none() {
            return;
        }
        let screen = ctx.screen_rect();
        let mut accion_cancelar = false;
        let mut accion_guardar: Option<(u32, PathBuf, f32, f32, f32)> = None;
        let mt = ctx.input(|i| i.multi_touch());

        egui::Area::new(egui::Id::new("modal_recorte_avatar"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::ZERO)
            .interactable(true)
            .show(ctx, |ui| {
                let bg_resp = ui.allocate_response(screen.size(), Sense::click());
                let _ = bg_resp;
                ui.painter().rect_filled(
                    screen,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(10, 11, 15, 224),
                );

                let card_w = (screen.width() - 32.0).clamp(260.0, 380.0);
                let vp_sz = (card_w - 32.0).clamp(210.0, 290.0);
                let circle_r = vp_sz * 0.43;
                let circle_d = circle_r * 2.0;

                let card_h = vp_sz + 188.0;
                let card_rect =
                    Rect::from_center_size(screen.center(), egui::vec2(card_w, card_h));
                ui.painter()
                    .rect_filled(card_rect, Rounding::same(24.0), pal.glass_fill_elevated);
                ui.painter().rect_stroke(
                    card_rect,
                    Rounding::same(24.0),
                    Stroke::new(1.0, pal.glass_rim_top),
                );

                ui.allocate_ui_at_rect(card_rect.shrink(16.0), |ui| {
                    let Some(crop) = self.crop.as_mut() else {
                        return;
                    };
                    ui.vertical_centered(|ui| {
                        ui.label(theme::rich_bold(
                            "Ajustar foto de perfil",
                            pal.fs(18.0),
                            pal.text_primary,
                        ));
                        ui.label(theme::rich_reg(
                            "Arrastra para mover · pellizca o desliza para zoom",
                            pal.fs(11.0),
                            pal.text_secondary,
                        ));
                    });
                    ui.add_space(10.0);

                    let (vp_rect, vp_resp) =
                        ui.allocate_exact_size(egui::vec2(vp_sz, vp_sz), Sense::drag());

                    let w_f = crop.img_w.max(1) as f32;
                    let h_f = crop.img_h.max(1) as f32;
                    let base_side = w_f.min(h_f);

                    if let Some(m) = mt {
                        if (m.zoom_delta - 1.0).abs() > 0.001 {
                            crop.zoom = (crop.zoom * m.zoom_delta).clamp(1.0, 4.0);
                            crop.interactuando = true;
                        }
                        if m.translation_delta.length_sq() > 0.01 {
                            let disp_w = w_f * (circle_d * crop.zoom / base_side);
                            let disp_h = h_f * (circle_d * crop.zoom / base_side);
                            crop.cx -= m.translation_delta.x / disp_w.max(1.0);
                            crop.cy -= m.translation_delta.y / disp_h.max(1.0);
                            crop.interactuando = true;
                        }
                    } else if vp_resp.dragged() {
                        let d = vp_resp.drag_delta();
                        let disp_w = w_f * (circle_d * crop.zoom / base_side);
                        let disp_h = h_f * (circle_d * crop.zoom / base_side);
                        crop.cx -= d.x / disp_w.max(1.0);
                        crop.cy -= d.y / disp_h.max(1.0);
                        crop.interactuando = true;
                    } else {
                        crop.interactuando = false;
                    }

                    // Clamp idéntico a procesar_y_guardar_avatar_encuadre
                    let crop_side = (base_side / crop.zoom.clamp(1.0, 4.0)).max(1.0);
                    let half_nx = (crop_side * 0.5) / w_f;
                    let half_ny = (crop_side * 0.5) / h_f;
                    crop.cx = if half_nx >= 0.5 {
                        0.5
                    } else {
                        crop.cx.clamp(half_nx, 1.0 - half_nx)
                    };
                    crop.cy = if half_ny >= 0.5 {
                        0.5
                    } else {
                        crop.cy.clamp(half_ny, 1.0 - half_ny)
                    };

                    let px_per_img = circle_d / crop_side;
                    let disp_w = w_f * px_per_img;
                    let disp_h = h_f * px_per_img;
                    let img_left = vp_rect.center().x - crop.cx * disp_w;
                    let img_top = vp_rect.center().y - crop.cy * disp_h;
                    let img_rect =
                        Rect::from_min_size(egui::pos2(img_left, img_top), egui::vec2(disp_w, disp_h));

                    let painter = ui.painter();
                    painter.rect_filled(vp_rect, Rounding::same(16.0), Color32::from_rgb(12, 13, 17));
                    let clipped = painter.with_clip_rect(vp_rect);
                    clipped.image(
                        crop.tex.id(),
                        img_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                    theme::dibujar_mascara_circular_recorte(
                        painter,
                        vp_rect,
                        circle_r,
                        Color32::from_rgba_unmultiplied(12, 14, 18, 178),
                        pal.accent,
                        crop.interactuando,
                    );
                    painter.rect_stroke(
                        vp_rect,
                        Rounding::same(16.0),
                        Stroke::new(1.0, pal.glass_rim_side),
                    );

                    ui.add_space(10.0);

                    // Barra de zoom estilo Rustify + botones - / + / Centrar
                    ui.horizontal(|ui| {
                        if theme::boton_pill(ui, pal, "-", 30.0, 32.0, false).clicked() {
                            crop.zoom = (crop.zoom - 0.25).clamp(1.0, 4.0);
                        }
                        let mut z = crop.zoom;
                        let sl_w = (ui.available_width() - 134.0).max(60.0);
                        ui.allocate_ui(egui::vec2(sl_w, 28.0), |ui| {
                            if theme::slider_rustify(ui, pal, &mut z, 1.0, 4.0, true).changed() {
                                crop.zoom = z;
                            }
                        });
                        if theme::boton_pill(ui, pal, "+", 30.0, 32.0, false).clicked() {
                            crop.zoom = (crop.zoom + 0.25).clamp(1.0, 4.0);
                        }
                        ui.label(theme::rich_bold(
                            format!("{:.1}×", crop.zoom),
                            pal.fs(12.0),
                            pal.accent,
                        ));
                        if theme::boton_pill(ui, pal, "Centrar", 28.0, 56.0, false).clicked() {
                            crop.cx = 0.5;
                            crop.cy = 0.5;
                            crop.zoom = 1.0;
                        }
                    });

                    ui.add_space(12.0);
                    let half = ((ui.available_width() - 8.0) / 2.0).max(90.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if theme::boton_pill(ui, pal, "Cancelar", 42.0, half, false).clicked() {
                            accion_cancelar = true;
                        }
                        if theme::boton_cristal(ui, pal, "Usar foto", 42.0, half, true).clicked() {
                            accion_guardar = Some((
                                crop.perfil_id,
                                crop.src_path.clone(),
                                crop.zoom,
                                crop.cx,
                                crop.cy,
                            ));
                        }
                    });
                });
            });

        if accion_cancelar {
            if let Some(c) = self.crop.take() {
                let _ = std::fs::remove_file(c.src_path);
            }
        } else if let Some((pid, src, zoom, cx, cy)) = accion_guardar {
            self.crop = None;
            self.aplicar_recorte_avatar(pid, &src, zoom, cx, cy);
        }
    }

    pub(crate) fn render_modal_reset(&mut self, ctx: &egui::Context, pal: &Palette) {
        if !self.mostrar_confirm_reset {
            return;
        }
        let screen = ctx.screen_rect();
        let mut cancelar = false;
        let mut confirmar = false;

        egui::Area::new(egui::Id::new("modal_confirm_reset"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::ZERO)
            .interactable(true)
            .show(ctx, |ui| {
                let _ = ui.allocate_response(screen.size(), Sense::click());
                ui.painter().rect_filled(
                    screen,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(10, 11, 15, 214),
                );

                let cw = (screen.width() - 44.0).clamp(260.0, 350.0);
                let ch = 236.0;
                let crect = Rect::from_center_size(screen.center(), egui::vec2(cw, ch));
                ui.painter()
                    .rect_filled(crect, Rounding::same(22.0), pal.glass_fill_elevated);
                ui.painter().rect_stroke(
                    crect,
                    Rounding::same(22.0),
                    Stroke::new(1.2, pal.danger),
                );

                ui.allocate_ui_at_rect(crect.shrink(18.0), |ui| {
                    ui.vertical_centered(|ui| {
                        let (ir, _) =
                            ui.allocate_exact_size(egui::vec2(48.0, 48.0), Sense::hover());
                        ui.painter().circle_filled(
                            ir.center(),
                            24.0,
                            Color32::from_rgba_unmultiplied(
                                pal.danger.r(),
                                pal.danger.g(),
                                pal.danger.b(),
                                32,
                            ),
                        );
                        theme::dibujar_icono(ui.painter(), ir.center(), 26.0, Icono::Warning, pal.danger);
                        ui.add_space(10.0);
                        ui.label(theme::rich_bold(
                            "¿Restablecer todos los ajustes?",
                            pal.fs(17.0),
                            pal.text_primary,
                        ));
                        ui.add_space(6.0);
                        ui.label(theme::rich_reg(
                            "Se borrarán todos los ajustes, perfiles, fotos de perfil, ejercicios propios, rutinas e historial. Esta acción no se puede deshacer.",
                            pal.fs(12.0),
                            pal.text_secondary,
                        ));
                    });
                    ui.add_space(16.0);
                    let half = ((ui.available_width() - 10.0) / 2.0).max(96.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        if theme::boton_pill(ui, pal, "No, cancelar", 42.0, half, false).clicked() {
                            cancelar = true;
                        }
                        if theme::boton_peligro(ui, pal, "Sí, restablecer", 42.0, half, true)
                            .clicked()
                        {
                            confirmar = true;
                        }
                    });
                });
            });

        if cancelar {
            self.mostrar_confirm_reset = false;
        } else if confirmar {
            self.restablecer_todo();
        }
    }
}
