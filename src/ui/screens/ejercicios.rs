use crate::models::{CategoriaEjercicio, ConfigEjercicio, Ejercicio, TipoMedida};
use crate::state::{ancho_pill, FitnessApp, TecladoTarget};
use crate::theme::{self, Palette};
use eframe::egui;

impl FitnessApp {
    pub(crate) fn render_ejercicios(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let mut changed = false;
        let mut borrar_custom: Option<u32> = None;

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(theme::rich_bold("Ejercicios", pal.fs(22.0), pal.text_primary));
                let p_idx = self.data.perfil_activo_idx();
                ui.label(theme::rich_reg(
                    format!(
                        "{} activos de {}",
                        self.data.perfiles[p_idx].ejercicios_activos(),
                        self.data.catalogo.len()
                    ),
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::boton_cristal(
                    ui,
                    pal,
                    if self.mostrar_form_nuevo_ej {
                        "Cerrar"
                    } else {
                        "+ Nuevo"
                    },
                    36.0,
                    92.0,
                    !self.mostrar_form_nuevo_ej,
                )
                .clicked()
                {
                    self.mostrar_form_nuevo_ej = !self.mostrar_form_nuevo_ej;
                    self.teclado_target = None;
                }
            });
        });

        ui.add_space(10.0);

        if self.mostrar_form_nuevo_ej {
            theme::glass_card_hero(ui, pal, 18.0, egui::vec2(14.0, 14.0), |ui| {
                ui.label(theme::rich_bold(
                    "Nuevo ejercicio propio",
                    pal.fs(15.0),
                    pal.text_primary,
                ));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let tw = (ui.available_width() - 86.0).max(120.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.nuevo_ej_nombre)
                            .desired_width(tw)
                            .font(theme::font_reg(pal.fs(14.0)))
                            .hint_text("Nombre (ej. Fondos en barra)"),
                    );
                    if theme::boton_pill(
                        ui,
                        pal,
                        "Teclado",
                        34.0,
                        78.0,
                        self.teclado_target == Some(TecladoTarget::NuevoEjNombre),
                    )
                    .clicked()
                    {
                        self.teclado_target =
                            if self.teclado_target == Some(TecladoTarget::NuevoEjNombre) {
                                None
                            } else {
                                Some(TecladoTarget::NuevoEjNombre)
                            };
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let tw = (ui.available_width() - 86.0).max(120.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.nuevo_ej_desc)
                            .desired_width(tw)
                            .font(theme::font_reg(pal.fs(13.0)))
                            .hint_text("Descripción corta (opcional)"),
                    );
                    if theme::boton_pill(
                        ui,
                        pal,
                        "Teclado",
                        34.0,
                        78.0,
                        self.teclado_target == Some(TecladoTarget::NuevoEjDesc),
                    )
                    .clicked()
                    {
                        self.teclado_target =
                            if self.teclado_target == Some(TecladoTarget::NuevoEjDesc) {
                                None
                            } else {
                                Some(TecladoTarget::NuevoEjDesc)
                            };
                    }
                });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                    for c in CategoriaEjercicio::todos() {
                        let w = ancho_pill(ui, c.nombre(), pal.fs(11.0), 10.0, 56.0);
                        if theme::boton_pill(ui, pal, c.nombre(), 30.0, w, self.nuevo_ej_cat == c)
                            .clicked()
                        {
                            self.nuevo_ej_cat = c;
                        }
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if theme::boton_pill(
                        ui,
                        pal,
                        "Repeticiones",
                        30.0,
                        108.0,
                        self.nuevo_ej_tipo == TipoMedida::Repeticiones,
                    )
                    .clicked()
                    {
                        self.nuevo_ej_tipo = TipoMedida::Repeticiones;
                    }
                    if theme::boton_pill(
                        ui,
                        pal,
                        "Tiempo (seg)",
                        30.0,
                        108.0,
                        self.nuevo_ej_tipo == TipoMedida::TiempoSegs,
                    )
                    .clicked()
                    {
                        self.nuevo_ej_tipo = TipoMedida::TiempoSegs;
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    for (i, d_lbl) in ["Fácil", "Media", "Alta"].iter().enumerate() {
                        if theme::boton_pill(ui, pal, d_lbl, 30.0, 66.0, self.nuevo_ej_dif == i)
                            .clicked()
                        {
                            self.nuevo_ej_dif = i;
                        }
                    }
                });
                ui.add_space(10.0);
                let bw = ui.available_width();
                if theme::boton_cristal(ui, pal, "Agregar al catálogo", 40.0, bw, true).clicked() {
                    let nom = self.nuevo_ej_nombre.trim().to_owned();
                    if nom.is_empty() {
                        self.mostrar_toast("Escribe un nombre para el ejercicio.", true);
                    } else {
                        let id = self.data.siguiente_ejercicio_id;
                        self.data.siguiente_ejercicio_id += 1;
                        let dif = ["Fácil", "Media", "Alta"][self.nuevo_ej_dif.min(2)].to_owned();
                        let desc = if self.nuevo_ej_desc.trim().is_empty() {
                            "Ejercicio personalizado".into()
                        } else {
                            self.nuevo_ej_desc.trim().to_owned()
                        };
                        let tipo = self.nuevo_ej_tipo;
                        self.data.catalogo.push(Ejercicio {
                            id,
                            nombre: nom,
                            categoria: self.nuevo_ej_cat,
                            tipo,
                            dificultad: dif,
                            descripcion: desc,
                            personalizado: true,
                        });
                        let desc_def = self.data.ajustes.descanso_default_secs;
                        for p in &mut self.data.perfiles {
                            p.ejercicios.push(ConfigEjercicio {
                                ejercicio_id: id,
                                activo: true,
                                series: 3,
                                valor: match tipo {
                                    TipoMedida::Repeticiones => 12,
                                    TipoMedida::TiempoSegs => 45,
                                },
                                descanso_secs: desc_def,
                            });
                        }
                        self.nuevo_ej_nombre.clear();
                        self.nuevo_ej_desc.clear();
                        self.mostrar_form_nuevo_ej = false;
                        self.teclado_target = None;
                        changed = true;
                        self.mostrar_toast("Ejercicio añadido", false);
                    }
                }
            });
            ui.add_space(10.0);
        }

        // Filtros por categoría en estilo Rustify (blanco activo / humo inactivo)
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            let wt = ancho_pill(ui, "Todos", pal.fs(12.0), 12.0, 60.0);
            if theme::boton_pill(ui, pal, "Todos", 32.0, wt, self.filtro_cat.is_none()).clicked() {
                self.filtro_cat = None;
            }
            for c in CategoriaEjercicio::todos() {
                let wc = ancho_pill(ui, c.nombre(), pal.fs(12.0), 12.0, 58.0);
                if theme::boton_pill(ui, pal, c.nombre(), 32.0, wc, self.filtro_cat == Some(c))
                    .clicked()
                {
                    self.filtro_cat = Some(c);
                }
            }
        });

        ui.add_space(12.0);

        let animar = self.data.ajustes.animaciones_fluidas;
        let p_idx = self.data.perfil_activo_idx();
        let cat_lista: Vec<Ejercicio> = self
            .data
            .catalogo
            .iter()
            .filter(|e| self.filtro_cat.map_or(true, |c| e.categoria == c))
            .cloned()
            .collect();

        for ej in cat_lista {
            if let Some(cfg) = self.data.perfiles[p_idx]
                .ejercicios
                .iter_mut()
                .find(|c| c.ejercicio_id == ej.id)
            {
                theme::glass_card(ui, pal, 16.0, egui::vec2(14.0, 12.0), |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.horizontal(|ui| {
                                ui.label(theme::rich_bold(
                                    ej.nombre.clone(),
                                    pal.fs(15.0),
                                    pal.text_primary,
                                ));
                                theme::badge_pill(
                                    ui,
                                    pal,
                                    &ej.dificultad,
                                    pal.text_secondary,
                                    pal.pill_idle_bg,
                                );
                            });
                            ui.label(theme::rich_reg(
                                ej.descripcion.clone(),
                                pal.fs(12.0),
                                pal.text_muted,
                            ));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::switch_cristal(ui, pal, &mut cfg.activo, animar).changed() {
                                changed = true;
                            }
                        });
                    });

                    if cfg.activo {
                        ui.add_space(10.0);
                        let unidad = if ej.tipo == TipoMedida::Repeticiones {
                            "reps"
                        } else {
                            "seg"
                        };
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            // Series
                            ui.label(theme::rich_reg("Series", pal.fs(11.0), pal.text_secondary));
                            if theme::boton_pill(ui, pal, "-", 28.0, 28.0, false).clicked() {
                                cfg.series = cfg.series.saturating_sub(1).max(1);
                                changed = true;
                            }
                            ui.label(theme::rich_bold(
                                format!("{}", cfg.series),
                                pal.fs(13.0),
                                pal.text_primary,
                            ));
                            if theme::boton_pill(ui, pal, "+", 28.0, 28.0, false).clicked() {
                                cfg.series = (cfg.series + 1).min(20);
                                changed = true;
                            }
                            ui.add_space(6.0);
                            // Reps/Seg
                            ui.label(theme::rich_reg(unidad, pal.fs(11.0), pal.text_secondary));
                            if theme::boton_pill(ui, pal, "-", 28.0, 28.0, false).clicked() {
                                let step = if ej.tipo == TipoMedida::TiempoSegs {
                                    5
                                } else {
                                    1
                                };
                                cfg.valor = cfg.valor.saturating_sub(step).max(1);
                                changed = true;
                            }
                            ui.label(theme::rich_bold(
                                format!("{}", cfg.valor),
                                pal.fs(13.0),
                                pal.text_primary,
                            ));
                            if theme::boton_pill(ui, pal, "+", 28.0, 28.0, false).clicked() {
                                let step = if ej.tipo == TipoMedida::TiempoSegs {
                                    5
                                } else {
                                    1
                                };
                                cfg.valor = (cfg.valor + step).min(600);
                                changed = true;
                            }
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(theme::rich_reg("Descanso", pal.fs(11.0), pal.text_secondary));
                            if theme::boton_pill(ui, pal, "-", 26.0, 28.0, false).clicked() {
                                cfg.descanso_secs = cfg.descanso_secs.saturating_sub(5).max(10);
                                changed = true;
                            }
                            ui.label(theme::rich_bold(
                                format!("{}s", cfg.descanso_secs),
                                pal.fs(12.0),
                                pal.accent,
                            ));
                            if theme::boton_pill(ui, pal, "+", 26.0, 28.0, false).clicked() {
                                cfg.descanso_secs = (cfg.descanso_secs + 5).min(300);
                                changed = true;
                            }
                            if ej.personalizado {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if theme::boton_peligro(ui, pal, "Borrar", 26.0, 62.0, false)
                                            .clicked()
                                        {
                                            borrar_custom = Some(ej.id);
                                        }
                                    },
                                );
                            }
                        });
                    }
                });
                ui.add_space(8.0);
            }
        }

        if let Some(bid) = borrar_custom {
            self.data.catalogo.retain(|e| e.id != bid);
            for p in &mut self.data.perfiles {
                p.ejercicios.retain(|c| c.ejercicio_id != bid);
                for d in &mut p.plan_semanal {
                    d.ejercicio_ids.retain(|id| *id != bid);
                }
            }
            changed = true;
            self.mostrar_toast("Ejercicio eliminado", false);
        }

        if changed {
            self.marcar_cambios(false);
        }
    }
}
