use crate::state::{FitnessApp, TecladoTarget};
use crate::theme::{self, Palette};
use eframe::egui::{self, Align2, Margin, Rounding, Stroke};

impl FitnessApp {
    pub(crate) fn render_teclado_virtual(&mut self, ctx: &egui::Context, pal: &Palette) {
        let Some(target) = self.teclado_target else {
            return;
        };

        let mut tecla: Option<char> = None;
        let mut borrar = false;
        let mut cerrar = false;
        let screen = ctx.screen_rect();
        let kb_w = (screen.width() - 16.0).min(460.0);
        let bottom_off = self.data.ajustes.margen_inferior + 82.0;

        egui::Area::new(egui::Id::new("teclado_virtual_area"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, egui::vec2(0.0, -bottom_off))
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(pal.dock_fill)
                    .rounding(Rounding::same(20.0))
                    .stroke(Stroke::new(1.0, pal.glass_rim_top))
                    .inner_margin(Margin::symmetric(8.0, 10.0))
                    .show(ui, |ui| {
                        ui.set_width(kb_w - 16.0);
                        let filas = [
                            "QWERTYUIOP",
                            "ASDFGHJKLÑ",
                            "ZXCVBNM",
                        ];
                        for (fi, fila) in filas.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                let cnt = fila.chars().count() as f32;
                                let kw = ((ui.available_width() - 4.0 * (cnt - 1.0)) / cnt)
                                    .clamp(24.0, 42.0);
                                if fi == 2 {
                                    ui.add_space(18.0);
                                }
                                for ch in fila.chars() {
                                    let s = ch.to_string();
                                    if theme::boton_pill(ui, pal, &s, 36.0, kw, false).clicked() {
                                        tecla = Some(ch);
                                    }
                                }
                            });
                            ui.add_space(4.0);
                        }
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let avail = ui.available_width();
                            if theme::boton_pill(ui, pal, "Espacio", 36.0, avail * 0.44, false)
                                .clicked()
                            {
                                tecla = Some(' ');
                            }
                            if theme::boton_pill(ui, pal, "Borrar", 36.0, avail * 0.27, false)
                                .clicked()
                            {
                                borrar = true;
                            }
                            if theme::boton_cristal(ui, pal, "Listo", 36.0, avail * 0.25, true)
                                .clicked()
                            {
                                cerrar = true;
                            }
                        });
                    });
            });

        if tecla.is_some() || borrar {
            let p_idx = self.data.perfil_activo_idx();
            let buf: &mut String = match target {
                TecladoTarget::PerfilNombre => &mut self.data.perfiles[p_idx].nombre,
                TecladoTarget::RutinaDia(d) => {
                    &mut self.data.perfiles[p_idx].plan_semanal[d].nombre_rutina
                }
                TecladoTarget::NuevoEjNombre => &mut self.nuevo_ej_nombre,
                TecladoTarget::NuevoEjDesc => &mut self.nuevo_ej_desc,
            };
            if borrar {
                buf.pop();
            } else if let Some(ch) = tecla {
                let c = if buf.is_empty() || buf.ends_with(' ') {
                    ch
                } else {
                    ch.to_lowercase().next().unwrap_or(ch)
                };
                if buf.len() < 42 {
                    buf.push(c);
                }
            }
            if matches!(
                target,
                TecladoTarget::PerfilNombre | TecladoTarget::RutinaDia(_)
            ) {
                self.marcar_cambios(false);
            }
        }
        if cerrar {
            self.teclado_target = None;
        }
    }
}
