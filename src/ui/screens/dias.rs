use crate::data;
use crate::models::{DIAS_CORTO, DIAS_LARGO};
use crate::state::{ancho_pill, FitnessApp, TecladoTarget};
use crate::theme::{self, Palette};
use eframe::egui;

impl FitnessApp {
    pub(crate) fn render_dias(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        ui.label(theme::rich_bold("Plan semanal", pal.fs(22.0), pal.text_primary));
        ui.label(theme::rich_reg(
            "Elige qué días entrenas y arma tu rutina.",
            pal.fs(12.0),
            pal.text_secondary,
        ));
        ui.add_space(10.0);

        let gap = 6.0;
        let pw = ((ui.available_width() - gap * 6.0) / 7.0).max(32.0);
        let p_idx = self.data.perfil_activo_idx();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for d in 0..7 {
                let sel = d == self.dia_sel_dias;
                let act = self.data.perfiles[p_idx].plan_semanal[d].activo;
                let resp = theme::boton_pill(ui, pal, DIAS_CORTO[d], 38.0, pw, sel);
                if act && !sel {
                    ui.painter().circle_filled(
                        egui::pos2(resp.rect.center().x, resp.rect.bottom() - 5.0),
                        2.3,
                        pal.accent,
                    );
                }
                if resp.clicked() {
                    self.dia_sel_dias = d;
                    self.teclado_target = None;
                }
            }
        });

        ui.add_space(12.0);

        let d = self.dia_sel_dias;
        let mut changed = false;
        let mut abrir_teclado = false;
        let mut quitar_id: Option<u32> = None;
        let mut mover: Option<(usize, isize)> = None;
        let mut agregar_id: Option<u32> = None;

        let animar = self.data.ajustes.animaciones_fluidas;
        let catalogo = self.data.catalogo.clone();

        theme::glass_card(ui, pal, 18.0, egui::vec2(14.0, 14.0), |ui| {
            let p_idx = self.data.perfil_activo_idx();
            let dia_mut = &mut self.data.perfiles[p_idx].plan_semanal[d];
            ui.horizontal(|ui| {
                ui.label(theme::rich_bold(DIAS_LARGO[d], pal.fs(18.0), pal.text_primary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::switch_cristal(ui, pal, &mut dia_mut.activo, animar).changed() {
                        if dia_mut.activo && dia_mut.nombre_rutina == "Descanso" {
                            dia_mut.nombre_rutina = "Mi rutina".into();
                        }
                        changed = true;
                    }
                    ui.label(theme::rich_reg(
                        if dia_mut.activo { "Activo" } else { "Descanso" },
                        pal.fs(12.0),
                        pal.text_secondary,
                    ));
                });
            });

            if dia_mut.activo {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let tw = (ui.available_width() - 86.0).max(120.0);
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut dia_mut.nombre_rutina)
                                .desired_width(tw)
                                .font(theme::font_reg(pal.fs(14.0)))
                                .hint_text("Nombre de la rutina"),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    if theme::boton_pill(
                        ui,
                        pal,
                        "Teclado",
                        34.0,
                        78.0,
                        self.teclado_target == Some(TecladoTarget::RutinaDia(d)),
                    )
                    .clicked()
                    {
                        abrir_teclado = true;
                    }
                });

                ui.add_space(12.0);
                ui.label(theme::rich_bold(
                    format!("Ejercicios del día ({})", dia_mut.ejercicio_ids.len()),
                    pal.fs(14.0),
                    pal.text_primary,
                ));
                ui.add_space(6.0);

                if dia_mut.ejercicio_ids.is_empty() {
                    ui.label(theme::rich_reg(
                        "Agrega ejercicios abajo para armar este día.",
                        pal.fs(12.0),
                        pal.text_muted,
                    ));
                } else {
                    let ids = dia_mut.ejercicio_ids.clone();
                    for (pos, eid) in ids.iter().enumerate() {
                        let nom = catalogo
                            .iter()
                            .find(|e| e.id == *eid)
                            .map(|e| e.nombre.as_str())
                            .unwrap_or("Ejercicio");
                        ui.horizontal(|ui| {
                            ui.label(theme::rich_reg(
                                format!("{}. {}", pos + 1, nom),
                                pal.fs(13.0),
                                pal.text_primary,
                            ));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if theme::boton_peligro(ui, pal, "X", 28.0, 30.0, false).clicked() {
                                    quitar_id = Some(*eid);
                                }
                                if pos + 1 < ids.len()
                                    && theme::boton_pill(ui, pal, "↓", 28.0, 30.0, false).clicked()
                                {
                                    mover = Some((pos, 1));
                                }
                                if pos > 0
                                    && theme::boton_pill(ui, pal, "↑", 28.0, 30.0, false).clicked()
                                {
                                    mover = Some((pos, -1));
                                }
                            });
                        });
                        ui.add_space(4.0);
                    }
                }
            }
        });

        let p_idx = self.data.perfil_activo_idx();
        if let Some(qid) = quitar_id {
            self.data.perfiles[p_idx].plan_semanal[d]
                .ejercicio_ids
                .retain(|x| *x != qid);
            changed = true;
        }
        if let Some((pos, delta)) = mover {
            let list = &mut self.data.perfiles[p_idx].plan_semanal[d].ejercicio_ids;
            let dst = (pos as isize + delta).clamp(0, list.len().saturating_sub(1) as isize) as usize;
            list.swap(pos, dst);
            changed = true;
        }
        if abrir_teclado {
            self.teclado_target = if self.teclado_target == Some(TecladoTarget::RutinaDia(d)) {
                None
            } else {
                Some(TecladoTarget::RutinaDia(d))
            };
        }

        if self.data.perfiles[p_idx].plan_semanal[d].activo {
            ui.add_space(10.0);
            theme::glass_card(ui, pal, 18.0, egui::vec2(14.0, 14.0), |ui| {
                ui.label(theme::rich_bold(
                    "Añadir ejercicios",
                    pal.fs(14.0),
                    pal.text_primary,
                ));
                ui.add_space(6.0);
                let ya_estan = self.data.perfiles[p_idx].plan_semanal[d]
                    .ejercicio_ids
                    .clone();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                    for ej in &catalogo {
                        if ya_estan.contains(&ej.id) {
                            continue;
                        }
                        let w = ancho_pill(ui, &format!("+ {}", ej.nombre), pal.fs(11.0), 10.0, 64.0);
                        if theme::boton_pill(ui, pal, &format!("+ {}", ej.nombre), 30.0, w, false)
                            .clicked()
                        {
                            agregar_id = Some(ej.id);
                        }
                    }
                });
            });
        }
        if let Some(aid) = agregar_id {
            let p_idx = self.data.perfil_activo_idx();
            self.data.perfiles[p_idx].plan_semanal[d]
                .ejercicio_ids
                .push(aid);
            if let Some(c) = self.data.perfiles[p_idx]
                .ejercicios
                .iter_mut()
                .find(|c| c.ejercicio_id == aid)
            {
                c.activo = true;
            }
            changed = true;
        }

        ui.add_space(12.0);

        // Plantillas rápidas
        theme::glass_card(ui, pal, 18.0, egui::vec2(14.0, 14.0), |ui| {
            ui.label(theme::rich_bold(
                "Plantillas rápidas",
                pal.fs(15.0),
                pal.text_primary,
            ));
            ui.add_space(8.0);
            let nombres = [
                (0usize, "Full Body · 3 días"),
                (1, "Torso/Pierna · 4 días"),
                (2, "Push/Pull/Legs · 5 días"),
                (3, "Activo en casa · 6 días"),
            ];
            let bw = ((ui.available_width() - 8.0) / 2.0).max(120.0);
            for chunk in nombres.chunks(2) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (idx, lbl) in chunk {
                        if theme::boton_cristal(ui, pal, lbl, 38.0, bw, false).clicked() {
                            let p_idx = self.data.perfil_activo_idx();
                            data::aplicar_plantilla_semanal(&mut self.data.perfiles[p_idx], *idx);
                            changed = true;
                            self.mostrar_toast(format!("Plantilla aplicada: {lbl}"), false);
                        }
                    }
                });
                ui.add_space(6.0);
            }
        });

        if changed {
            self.marcar_cambios(false);
        }
    }
}
