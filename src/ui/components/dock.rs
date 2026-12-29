use crate::state::{FitnessApp, Tab};
use crate::theme::{self, Icono, Palette};
use eframe::egui::{self, Align2, Color32, Rect, Rounding, Sense, Stroke};

impl FitnessApp {
    pub(crate) fn render_dock(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let m_bot = self.data.ajustes.margen_inferior;
        let w_total = ui.available_width();
        let side_pad = 12.0;
        let dock_w = (w_total - side_pad * 2.0).max(200.0);
        let dock_h = 62.0;

        ui.add_space(4.0);
        let (outer, _) = ui.allocate_exact_size(egui::vec2(w_total, dock_h), Sense::hover());
        let dock_rect = Rect::from_center_size(
            egui::pos2(outer.center().x, outer.center().y),
            egui::vec2(dock_w, dock_h),
        );
        let painter = ui.painter();
        let r = Rounding::same(26.0);

        painter.rect_filled(
            dock_rect.translate(egui::vec2(0.0, 3.0)),
            r,
            pal.glass_shadow_deep,
        );
        painter.rect_filled(dock_rect, r, pal.dock_fill);
        painter.rect_stroke(dock_rect, r, Stroke::new(1.0, pal.glass_rim_top));

        let items: [(Tab, &str, Icono); 5] = [
            (Tab::Inicio, "Inicio", Icono::Inicio),
            (Tab::Dias, "Días", Icono::Dias),
            (Tab::Ejercicios, "Ejerc.", Icono::Ejercicios),
            (Tab::Entreno, "Entreno", Icono::Entreno),
            (Tab::Ajustes, "Ajustes", Icono::Ajustes),
        ];
        let seg_w = dock_rect.width() / 5.0;

        for (i, (tab_id, lbl, ico)) in items.iter().enumerate() {
            let x0 = dock_rect.left() + seg_w * i as f32;
            let seg_rect = Rect::from_min_max(
                egui::pos2(x0, dock_rect.top()),
                egui::pos2(x0 + seg_w, dock_rect.bottom()),
            );
            let resp = ui.interact(seg_rect, egui::Id::new(("dock_tab", i)), Sense::click());
            let activo = self.tab == *tab_id;

            if activo {
                let pill_r = seg_rect.shrink2(egui::vec2(5.0, 6.0));
                let t_anim = if self.data.ajustes.animaciones_fluidas {
                    crate::state::ease_out_cubic(self.tab_cambio.elapsed().as_secs_f32() / 0.22)
                } else {
                    1.0
                };
                if t_anim < 1.0 {
                    ui.ctx().request_repaint();
                }
                let pill_anim = Rect::from_center_size(
                    pill_r.center(),
                    egui::vec2(pill_r.width() * (0.86 + 0.14 * t_anim), pill_r.height()),
                );
                painter.rect_filled(
                    pill_anim,
                    Rounding::same(20.0),
                    Color32::from_rgba_unmultiplied(
                        pal.accent.r(),
                        pal.accent.g(),
                        pal.accent.b(),
                        ((if pal.es_claro { 34.0 } else { 42.0 }) * t_anim) as u8,
                    ),
                );
                let dot_c = egui::pos2(seg_rect.center().x, seg_rect.top() + 19.0);
                painter.circle_filled(dot_c, 13.0, pal.accent);
                theme::dibujar_icono(painter, dot_c, 16.0, *ico, pal.on_accent);
                painter.text(
                    theme::snap_pos(painter, egui::pos2(seg_rect.center().x, seg_rect.bottom() - 14.0)),
                    Align2::CENTER_CENTER,
                    *lbl,
                    theme::font_bold(pal.fs(11.0)),
                    pal.accent,
                );
            } else {
                let ico_c = egui::pos2(seg_rect.center().x, seg_rect.top() + 22.0);
                theme::dibujar_icono(painter, ico_c, 19.0, *ico, pal.text_secondary);
                painter.text(
                    theme::snap_pos(painter, egui::pos2(seg_rect.center().x, seg_rect.bottom() - 14.0)),
                    Align2::CENTER_CENTER,
                    *lbl,
                    theme::font_reg(pal.fs(11.0)),
                    pal.text_muted,
                );
            }

            if resp.clicked() {
                self.cambiar_tab(*tab_id);
            }
        }

        ui.add_space((m_bot + 10.0).max(10.0));
    }
}
