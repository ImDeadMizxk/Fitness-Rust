use crate::models::{DIAS_CORTO, DIAS_LARGO, TipoMedida};
use crate::state::{formato_mm_ss, EntrenoModo, EntrenoState, FitnessApp, Tab};
use crate::theme::{self, Palette};
use eframe::egui::{self, Color32, Sense};
use std::time::Instant;

impl FitnessApp {
    pub(crate) fn render_entreno(&mut self, ui: &mut egui::Ui, pal: &Palette, time: f64) {
        ui.label(theme::rich_bold("Entrenamiento", pal.fs(22.0), pal.text_primary));
        ui.add_space(8.0);

        let gap = 6.0;
        let pw = ((ui.available_width() - gap * 6.0) / 7.0).max(32.0);
        let p_idx = self.data.perfil_activo_idx();
        let mut cambiar_dia = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for d in 0..7 {
                let sel = d == self.dia_sel_entreno;
                let act = self.data.perfiles[p_idx].plan_semanal[d].activo;
                let resp = theme::boton_pill(ui, pal, DIAS_CORTO[d], 34.0, pw, sel);
                if act && !sel {
                    ui.painter().circle_filled(
                        egui::pos2(resp.rect.center().x, resp.rect.bottom() - 5.0),
                        2.3,
                        pal.accent,
                    );
                }
                if resp.clicked() {
                    cambiar_dia = Some(d);
                }
            }
        });
        if let Some(d) = cambiar_dia {
            self.dia_sel_entreno = d;
            self.entreno = EntrenoState::new(d);
            self.preparar_ejercicio_entreno();
        }

        ui.add_space(12.0);

        let items = self.ejercicios_del_dia(self.entreno.dia_idx);
        let rutina_nom = self.data.perfiles[p_idx].plan_semanal[self.entreno.dia_idx]
            .nombre_rutina
            .clone();

        if items.is_empty() {
            theme::glass_card(ui, pal, 20.0, egui::vec2(18.0, 22.0), |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(theme::rich_bold(
                        format!("{}: Descanso", DIAS_LARGO[self.entreno.dia_idx]),
                        pal.fs(18.0),
                        pal.text_primary,
                    ));
                    ui.add_space(6.0);
                    ui.label(theme::rich_reg(
                        "No hay ejercicios asignados para este día.",
                        pal.fs(13.0),
                        pal.text_secondary,
                    ));
                    ui.add_space(12.0);
                    if theme::boton_cristal(ui, pal, "Configurar este día", 40.0, 190.0, true)
                        .clicked()
                    {
                        self.dia_sel_dias = self.entreno.dia_idx;
                        self.tab = Tab::Dias;
                    }
                });
            });
            return;
        }

        if self.entreno.modo == EntrenoModo::Completado {
            theme::glass_card_hero(ui, pal, 22.0, egui::vec2(18.0, 24.0), |ui| {
                ui.vertical_centered(|ui| {
                    theme::badge_pill(
                        ui,
                        pal,
                        "COMPLETADO",
                        pal.success,
                        Color32::from_rgba_unmultiplied(pal.success.r(), pal.success.g(), pal.success.b(), 30),
                    );
                    ui.add_space(10.0);
                    ui.label(theme::rich_bold(
                        rutina_nom.clone(),
                        pal.fs(22.0),
                        pal.text_primary,
                    ));
                    ui.add_space(4.0);
                    ui.label(theme::rich_reg(
                        format!(
                            "{} series completadas · guardado en tu historial",
                            self.entreno.series_hechas_total
                        ),
                        pal.fs(13.0),
                        pal.text_secondary,
                    ));
                    ui.add_space(14.0);
                    if theme::boton_cristal(ui, pal, "Reiniciar rutina", 42.0, 180.0, true).clicked()
                    {
                        self.entreno = EntrenoState::new(self.dia_sel_entreno);
                        self.preparar_ejercicio_entreno();
                    }
                });
            });
            return;
        }

        let cur_idx = self.entreno.item_idx.min(items.len() - 1);
        let (ej, cfg) = items[cur_idx].clone();

        theme::glass_card(ui, pal, 22.0, egui::vec2(14.0, 18.0), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(theme::rich_reg(
                    format!("{} · {}/{}", rutina_nom, cur_idx + 1, items.len()),
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
                ui.add_space(2.0);
                ui.label(theme::rich_bold(
                    if self.entreno.modo == EntrenoModo::Descanso {
                        "Descanso".into()
                    } else {
                        ej.nombre.clone()
                    },
                    pal.fs(20.0),
                    pal.text_primary,
                ));
                ui.label(theme::rich_reg(
                    format!("Serie {} de {}", self.entreno.serie_actual, cfg.series),
                    pal.fs(13.0),
                    pal.accent,
                ));
                ui.add_space(8.0);

                let (progreso, tiempo_txt, etq, col) = match self.entreno.modo {
                    EntrenoModo::Descanso => {
                        let p = if self.entreno.total_fase > 0.0 {
                            (self.entreno.restante / self.entreno.total_fase).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        (
                            p,
                            formato_mm_ss(self.entreno.restante),
                            "DESCANSO",
                            pal.warning,
                        )
                    }
                    _ => {
                        if ej.tipo == TipoMedida::TiempoSegs {
                            let p = if self.entreno.total_fase > 0.0 {
                                (self.entreno.restante / self.entreno.total_fase).clamp(0.0, 1.0)
                            } else {
                                1.0
                            };
                            (
                                p,
                                formato_mm_ss(self.entreno.restante),
                                "SEGUNDOS",
                                pal.accent,
                            )
                        } else {
                            let p = self.entreno.serie_actual as f32 / cfg.series.max(1) as f32;
                            (p, format!("{}", cfg.valor), "REPETICIONES", pal.accent)
                        }
                    }
                };

                let ring_sz = (ui.available_width() * 0.64).clamp(180.0, 232.0);
                theme::anillo_temporizador(
                    ui,
                    pal,
                    progreso,
                    &tiempo_txt,
                    etq,
                    col,
                    ring_sz,
                    time,
                    self.entreno.corriendo,
                );

                ui.add_space(10.0);

                // Controles principales estilo reproductor Rustify
                let bw = ui.available_width();
                if self.entreno.modo == EntrenoModo::Descanso {
                    let half = ((bw - 8.0) / 2.0).max(100.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if theme::boton_pill(
                            ui,
                            pal,
                            if self.entreno.corriendo {
                                "Pausar"
                            } else {
                                "Reanudar"
                            },
                            42.0,
                            half,
                            false,
                        )
                        .clicked()
                        {
                            self.entreno.corriendo = !self.entreno.corriendo;
                            self.entreno.ultimo_tick = Some(Instant::now());
                        }
                        if theme::boton_cristal(ui, pal, "Saltar descanso", 42.0, half, true)
                            .clicked()
                        {
                            self.preparar_ejercicio_entreno();
                        }
                    });
                } else {
                    if ej.tipo == TipoMedida::TiempoSegs {
                        let half = ((bw - 8.0) / 2.0).max(100.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if theme::boton_cristal(
                                ui,
                                pal,
                                if self.entreno.corriendo {
                                    "Pausar"
                                } else {
                                    "Iniciar tiempo"
                                },
                                44.0,
                                half,
                                true,
                            )
                            .clicked()
                            {
                                if self.entreno.inicio_sesion.is_none() {
                                    self.entreno.inicio_sesion = Some(Instant::now());
                                }
                                self.entreno.corriendo = !self.entreno.corriendo;
                                self.entreno.ultimo_tick = Some(Instant::now());
                            }
                            if theme::boton_pill(ui, pal, "Serie hecha", 44.0, half, true).clicked()
                            {
                                self.avanzar_serie();
                            }
                        });
                    } else if theme::boton_cristal(ui, pal, "Completar serie", 46.0, bw, true)
                        .clicked()
                    {
                        self.avanzar_serie();
                    }
                }

                ui.add_space(8.0);
                let w3 = ((bw - 12.0) / 3.0).max(76.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if theme::boton_pill(ui, pal, "Anterior", 34.0, w3, false).clicked()
                        && self.entreno.item_idx > 0
                    {
                        self.entreno.item_idx -= 1;
                        self.entreno.serie_actual = 1;
                        self.preparar_ejercicio_entreno();
                    }
                    if theme::boton_pill(ui, pal, "Reiniciar", 34.0, w3, false).clicked() {
                        self.entreno = EntrenoState::new(self.dia_sel_entreno);
                        self.preparar_ejercicio_entreno();
                    }
                    if theme::boton_pill(ui, pal, "Siguiente", 34.0, w3, false).clicked()
                        && self.entreno.item_idx + 1 < items.len()
                    {
                        self.entreno.item_idx += 1;
                        self.entreno.serie_actual = 1;
                        self.preparar_ejercicio_entreno();
                    }
                });
            });
        });

        ui.add_space(12.0);

        // Lista de ejercicios de la sesión
        theme::glass_card(ui, pal, 18.0, egui::vec2(14.0, 12.0), |ui| {
            ui.label(theme::rich_bold("Lista de hoy", pal.fs(14.0), pal.text_primary));
            ui.add_space(6.0);
            for (idx, (e, c)) in items.iter().enumerate() {
                let done = self.entreno.ejercicios_completados.contains(&e.id);
                let actual = idx == cur_idx;
                let resp = ui.horizontal(|ui| {
                    let lbl_col = if actual {
                        pal.accent
                    } else if done {
                        pal.success
                    } else {
                        pal.text_primary
                    };
                    let pref = if done { "✓ " } else { "" };
                    ui.label(theme::rich_bold(
                        format!("{pref}{}", e.nombre),
                        pal.fs(13.0),
                        lbl_col,
                    ));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let u = if e.tipo == TipoMedida::Repeticiones {
                            "r"
                        } else {
                            "s"
                        };
                        ui.label(theme::rich_reg(
                            format!("{}x{}{u}", c.series, c.valor),
                            pal.fs(12.0),
                            pal.text_secondary,
                        ));
                    });
                });
                if ui
                    .interact(
                        resp.response.rect,
                        egui::Id::new(("ent_jump", idx)),
                        Sense::click(),
                    )
                    .clicked()
                {
                    self.entreno.item_idx = idx;
                    self.entreno.serie_actual = 1;
                    self.preparar_ejercicio_entreno();
                }
                ui.add_space(4.0);
            }
        });
    }
}
