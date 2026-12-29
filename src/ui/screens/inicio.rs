use crate::models::{DIAS_CORTO, DIAS_LARGO};
use crate::state::{ancho_pill, hoy_local, EntrenoState, FitnessApp, Tab};
use crate::theme::{self, Icono, Palette};
use eframe::egui::{self, Color32, Sense};

impl FitnessApp {
    pub(crate) fn render_inicio(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &Palette) {
        let (hoy_idx, hoy_fecha) = hoy_local(self.data.ajustes.zona_horaria_horas);
        let p_idx = self.data.perfil_activo_idx();
        let perfil_id = self.data.perfiles[p_idx].id;
        let perfil_nombre = self.data.perfiles[p_idx].nombre.clone();
        let perfil_color = self.data.perfiles[p_idx].avatar_color_idx;
        let tiene_nombre = self.data.perfiles[p_idx].tiene_nombre_personalizado();
        let tex_avatar = self.obtener_textura_avatar(ctx, perfil_id);

        // Encabezado
        ui.horizontal(|ui| {
            let (av_rect, av_resp) = ui.allocate_exact_size(egui::vec2(62.0, 62.0), Sense::click());
            theme::dibujar_avatar_perfil(
                ui.painter(),
                av_rect.center(),
                29.0,
                perfil_color,
                &perfil_nombre,
                tex_avatar.as_ref(),
                pal.es_claro,
            );
            // Indicador de editar foto
            let cam_c = egui::pos2(av_rect.right() - 8.0, av_rect.bottom() - 8.0);
            ui.painter().circle_filled(cam_c, 10.0, pal.accent);
            theme::dibujar_icono(ui.painter(), cam_c, 11.0, Icono::Imagen, pal.on_accent);
            if av_resp.clicked() {
                self.abrir_galeria_perfil(perfil_id);
            }

            ui.add_space(10.0);
            let text_h = pal.fs(24.0) + 2.0 + pal.fs(13.5) + 4.0;
            let pad_y = ((62.0 - text_h) * 0.5).max(0.0);
            ui.vertical(|ui| {
                ui.add_space(pad_y);
                ui.spacing_mut().item_spacing.y = 2.0;
                let saludo = if tiene_nombre {
                    format!("Hola, {perfil_nombre}")
                } else {
                    "Fitness Glass".into()
                };
                ui.label(theme::rich_bold(saludo, pal.fs(24.0), pal.text_primary));
                ui.label(theme::rich_reg(
                    format!("{} · {}", DIAS_LARGO[hoy_idx], hoy_fecha),
                    pal.fs(13.5),
                    pal.text_secondary,
                ));
            });
        });

        ui.add_space(12.0);

        // Selector de perfiles en cápsulas
        let perfiles_snap: Vec<(u32, String)> = self
            .data
            .perfiles
            .iter()
            .map(|p| (p.id, p.nombre.clone()))
            .collect();
        let mut nuevo_activo: Option<u32> = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            for (pid, pnom) in &perfiles_snap {
                let w = ancho_pill(ui, pnom, pal.fs(12.0), 14.0, 62.0);
                if theme::boton_pill(ui, pal, pnom, 32.0, w, *pid == self.data.perfil_activo_id)
                    .clicked()
                {
                    nuevo_activo = Some(*pid);
                }
            }
            let wp = ancho_pill(ui, "+ Perfil", pal.fs(12.0), 13.0, 74.0);
            if theme::boton_pill(ui, pal, "+ Perfil", 32.0, wp, false).clicked() {
                self.cambiar_tab(Tab::Ajustes);
                self.mostrar_form_nuevo_perfil = true;
            }
        });
        if let Some(pid) = nuevo_activo {
            self.data.perfil_activo_id = pid;
            self.entreno = EntrenoState::new(hoy_idx);
            self.preparar_ejercicio_entreno();
            self.marcar_cambios(true);
        }

        ui.add_space(14.0);

        // Tarjeta hero de entrenamiento de hoy
        let p_idx = self.data.perfil_activo_idx();
        let plan_hoy = self.data.perfiles[p_idx].plan_semanal[hoy_idx].clone();
        let items_hoy = self.ejercicios_del_dia(hoy_idx);
        let series_hoy: u32 = items_hoy.iter().map(|(_, c)| c.series).sum();

        theme::glass_card_hero(ui, pal, 20.0, egui::vec2(16.0, 16.0), |ui| {
            ui.horizontal(|ui| {
                theme::badge_pill(
                    ui,
                    pal,
                    if plan_hoy.activo { "HOY" } else { "DESCANSO" },
                    if plan_hoy.activo {
                        pal.accent
                    } else {
                        pal.text_secondary
                    },
                    Color32::from_rgba_unmultiplied(
                        pal.accent.r(),
                        pal.accent.g(),
                        pal.accent.b(),
                        if plan_hoy.activo { 30 } else { 14 },
                    ),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(theme::rich_reg(
                        format!(
                            "{} ejerc. · {} series",
                            items_hoy.len(),
                            series_hoy
                        ),
                        pal.fs(12.0),
                        pal.text_secondary,
                    ));
                });
            });
            ui.add_space(8.0);
            ui.label(theme::rich_bold(
                if plan_hoy.activo {
                    plan_hoy.nombre_rutina.clone()
                } else {
                    "Día de recuperación".into()
                },
                pal.fs(22.0),
                pal.text_primary,
            ));
            ui.add_space(4.0);
            if plan_hoy.activo && !items_hoy.is_empty() {
                let preview: String = items_hoy
                    .iter()
                    .take(3)
                    .map(|(e, _)| e.nombre.as_str())
                    .collect::<Vec<_>>()
                    .join(" · ");
                ui.label(theme::rich_reg(preview, pal.fs(12.0), pal.text_secondary));
                ui.add_space(12.0);
                let bw = ui.available_width();
                if theme::boton_cristal(ui, pal, "Entrenar hoy", 44.0, bw, true).clicked() {
                    self.dia_sel_entreno = hoy_idx;
                    self.entreno = EntrenoState::new(hoy_idx);
                    self.preparar_ejercicio_entreno();
                    self.cambiar_tab(Tab::Entreno);
                }
            } else {
                ui.label(theme::rich_reg(
                    "Estira, camina suave o ajusta tu semana cuando quieras.",
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
                ui.add_space(12.0);
                let bw = ui.available_width();
                if theme::boton_cristal(ui, pal, "Organizar semana", 42.0, bw, false).clicked() {
                    self.dia_sel_dias = hoy_idx;
                    self.cambiar_tab(Tab::Dias);
                }
            }
        });

        ui.add_space(12.0);

        // 3 tarjetas compactas de estadísticas
        let p = &self.data.perfiles[p_idx];
        let stats = [
            ("Sesiones", p.historial.len().to_string()),
            ("Series", p.total_series_historial().to_string()),
            ("Minutos", p.total_minutos_historial().to_string()),
        ];
        let gap = 8.0;
        let card_w = ((ui.available_width() - gap * 2.0) / 3.0).max(80.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (lbl, val) in stats {
                ui.allocate_ui(egui::vec2(card_w, 68.0), |ui| {
                    theme::glass_card(ui, pal, 16.0, egui::vec2(10.0, 12.0), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(theme::rich_bold(val, pal.fs(20.0), pal.text_primary));
                            ui.label(theme::rich_reg(lbl, pal.fs(11.0), pal.text_secondary));
                        });
                    });
                });
            }
        });

        ui.add_space(12.0);

        // Resumen semanal (cápsulas)
        theme::glass_card(ui, pal, 18.0, egui::vec2(14.0, 14.0), |ui| {
            ui.horizontal(|ui| {
                ui.label(theme::rich_bold("Tu semana", pal.fs(15.0), pal.text_primary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(theme::rich_reg(
                        format!("{} días activos", self.data.perfiles[p_idx].dias_activos()),
                        pal.fs(12.0),
                        pal.text_secondary,
                    ));
                });
            });
            ui.add_space(10.0);
            let gap = 6.0;
            let pw = ((ui.available_width() - gap * 6.0) / 7.0).max(32.0);
            let mut ir_a_dia = None;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for d in 0..7 {
                    let act = self.data.perfiles[p_idx].plan_semanal[d].activo;
                    let es_hoy = d == hoy_idx;
                    let resp = theme::boton_pill(ui, pal, DIAS_CORTO[d], 36.0, pw, es_hoy);
                    if act && !es_hoy {
                        let dot = egui::pos2(resp.rect.center().x, resp.rect.bottom() - 5.0);
                        ui.painter().circle_filled(dot, 2.3, pal.accent);
                    }
                    if resp.clicked() {
                        ir_a_dia = Some(d);
                    }
                }
            });
            if let Some(d) = ir_a_dia {
                self.dia_sel_dias = d;
                self.cambiar_tab(Tab::Dias);
            }
        });

        ui.add_space(12.0);

        // Historial reciente
        theme::glass_card(ui, pal, 18.0, egui::vec2(14.0, 14.0), |ui| {
            ui.label(theme::rich_bold(
                "Sesiones recientes",
                pal.fs(15.0),
                pal.text_primary,
            ));
            ui.add_space(8.0);
            let hist = &self.data.perfiles[p_idx].historial;
            if hist.is_empty() {
                ui.label(theme::rich_reg(
                    "Cuando termines tu primer entrenamiento aparecerá aquí.",
                    pal.fs(12.0),
                    pal.text_muted,
                ));
            } else {
                for reg in hist.iter().take(5) {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(theme::rich_bold(
                                reg.rutina.clone(),
                                pal.fs(14.0),
                                pal.text_primary,
                            ));
                            ui.label(theme::rich_reg(
                                format!("{} · {}", reg.dia_nombre, reg.fecha),
                                pal.fs(11.0),
                                pal.text_muted,
                            ));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(theme::rich_bold(
                                format!("{} ser · {}m", reg.series_totales, reg.duracion_mins),
                                pal.fs(12.0),
                                pal.accent,
                            ));
                        });
                    });
                    ui.add_space(6.0);
                }
            }
        });
    }
}
