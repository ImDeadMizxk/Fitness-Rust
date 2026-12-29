use crate::data;
use crate::models::{self, NivelPersona, ObjetivoPersona};
use crate::state::{ancho_pill, FitnessApp, SplashState};
use crate::theme::{self, Palette};
use eframe::egui::{self, Sense, Stroke};
use std::time::Instant;

impl FitnessApp {
    pub(crate) fn render_ajustes(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &Palette) {
        let mut changed = false;

        ui.label(theme::rich_bold("Ajustes", pal.fs(22.0), pal.text_primary));
        ui.add_space(10.0);

        // === PERFIL ACTIVO Y FOTO ===
        let p_idx = self.data.perfil_activo_idx();
        let perfil_id = self.data.perfiles[p_idx].id;
        let perfil_color = self.data.perfiles[p_idx].avatar_color_idx;
        let tiene_foto = self.data.perfiles[p_idx].avatar_path.is_some();
        let nombre_snap = self.data.perfiles[p_idx].nombre.clone();
        let num_perfiles = self.data.perfiles.len();
        let tex_avatar = self.obtener_textura_avatar(ctx, perfil_id);

        let mut pedir_galeria = false;
        let mut pedir_quitar_foto = false;

        theme::glass_card(ui, pal, 18.0, egui::vec2(14.0, 14.0), |ui| {
            ui.label(theme::rich_bold("Perfil activo", pal.fs(15.0), pal.text_primary));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let (av_rect, av_resp) =
                    ui.allocate_exact_size(egui::vec2(66.0, 66.0), Sense::click());
                theme::dibujar_avatar_perfil(
                    ui.painter(),
                    av_rect.center(),
                    31.0,
                    perfil_color,
                    &nombre_snap,
                    tex_avatar.as_ref(),
                    pal.es_claro,
                );
                if av_resp.clicked() {
                    pedir_galeria = true;
                }
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    if theme::boton_cristal(ui, pal, "Elegir foto de galería", 36.0, 185.0, true)
                        .clicked()
                    {
                        pedir_galeria = true;
                    }
                    if tiene_foto
                        && theme::boton_peligro(ui, pal, "Quitar foto", 30.0, 120.0, false)
                            .clicked()
                    {
                        pedir_quitar_foto = true;
                    } else if self.esperando_galeria_perfil.is_some() {
                        ui.label(theme::rich_reg(
                            "Abriendo galería...",
                            pal.fs(11.0),
                            pal.accent,
                        ));
                    } else {
                        ui.label(theme::rich_reg(
                            "Podrás acercar y acomodar la foto.",
                            pal.fs(11.0),
                            pal.text_muted,
                        ));
                    }
                });
            });

            ui.add_space(10.0);
            ui.label(theme::rich_reg(
                "Tu nombre (se muestra en la bienvenida)",
                pal.fs(12.0),
                pal.text_secondary,
            ));
            ui.add_space(4.0);
            let p_mut = &mut self.data.perfiles[p_idx];
            let tw = ui.available_width();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut p_mut.nombre)
                        .desired_width(tw)
                        .font(theme::font_reg(pal.fs(14.0)))
                        .hint_text("Tú nombre"),
                )
                .changed()
            {
                changed = true;
            }

            ui.add_space(8.0);
            ui.label(theme::rich_reg("Color de aro", pal.fs(12.0), pal.text_secondary));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                for i in 0..theme::AVATAR_TONES_COUNT {
                    let (ring, core, _) = theme::avatar_tone(i, pal.es_claro);
                    let (sr, sresp) =
                        ui.allocate_exact_size(egui::vec2(26.0, 26.0), Sense::click());
                    ui.painter().circle_filled(sr.center(), 11.0, core);
                    ui.painter().circle_stroke(
                        sr.center(),
                        11.5,
                        Stroke::new(if p_mut.avatar_color_idx == i { 2.4 } else { 1.2 }, ring),
                    );
                    if sresp.clicked() {
                        p_mut.avatar_color_idx = i;
                        changed = true;
                    }
                }
            });

            ui.add_space(8.0);
            ui.label(theme::rich_reg("Objetivo", pal.fs(12.0), pal.text_secondary));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for obj in ObjetivoPersona::todos() {
                    let w = ancho_pill(ui, obj.nombre(), pal.fs(11.0), 10.0, 62.0);
                    if theme::boton_pill(ui, pal, obj.nombre(), 30.0, w, p_mut.objetivo == obj)
                        .clicked()
                    {
                        p_mut.objetivo = obj;
                        changed = true;
                    }
                }
            });

            ui.add_space(8.0);
            ui.label(theme::rich_reg("Nivel", pal.fs(12.0), pal.text_secondary));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for niv in NivelPersona::todos() {
                    let w = ancho_pill(ui, niv.nombre(), pal.fs(11.0), 10.0, 74.0);
                    if theme::boton_pill(ui, pal, niv.nombre(), 30.0, w, p_mut.nivel == niv)
                        .clicked()
                    {
                        p_mut.nivel = niv;
                        changed = true;
                    }
                }
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if theme::boton_pill(
                    ui,
                    pal,
                    if self.mostrar_form_nuevo_perfil {
                        "Cerrar"
                    } else {
                        "+ Nuevo perfil"
                    },
                    32.0,
                    118.0,
                    false,
                )
                .clicked()
                {
                    self.mostrar_form_nuevo_perfil = !self.mostrar_form_nuevo_perfil;
                }
                if num_perfiles > 1 {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let lbl = if self.confirm_borrar_perfil {
                            "Confirmar borrado"
                        } else {
                            "Borrar perfil"
                        };
                        if theme::boton_peligro(
                            ui,
                            pal,
                            lbl,
                            32.0,
                            126.0,
                            self.confirm_borrar_perfil,
                        )
                        .clicked()
                        {
                            if self.confirm_borrar_perfil {
                                let rem = self.data.perfiles.remove(p_idx);
                                if let Some(ref ap) = rem.avatar_path {
                                    let _ = std::fs::remove_file(ap);
                                }
                                self.avatar_textures.remove(&rem.id);
                                self.data.perfil_activo_id = self.data.perfiles[0].id;
                                self.confirm_borrar_perfil = false;
                                changed = true;
                                self.mostrar_toast("Perfil eliminado", false);
                            } else {
                                self.confirm_borrar_perfil = true;
                            }
                        }
                    });
                }
            });

            if self.mostrar_form_nuevo_perfil {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let tw = (ui.available_width() - 96.0).max(120.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.nuevo_perfil_nombre)
                            .desired_width(tw)
                            .hint_text("Nombre del perfil"),
                    );
                    if theme::boton_cristal(ui, pal, "Crear", 34.0, 86.0, true).clicked() {
                        let nom = self.nuevo_perfil_nombre.trim();
                        let nom_final = if nom.is_empty() {
                            format!("Perfil {}", self.data.siguiente_perfil_id)
                        } else {
                            nom.to_owned()
                        };
                        let nid = self.data.siguiente_perfil_id;
                        self.data.siguiente_perfil_id += 1;
                        let nuevo = data::crear_perfil_nuevo(
                            nid,
                            nom_final,
                            ObjetivoPersona::Fuerza,
                            NivelPersona::Intermedio,
                            (nid as usize) % theme::AVATAR_TONES_COUNT,
                            &self.data.catalogo,
                            self.data.ajustes.descanso_default_secs,
                        );
                        self.data.perfiles.push(nuevo);
                        self.data.perfil_activo_id = nid;
                        self.nuevo_perfil_nombre.clear();
                        self.mostrar_form_nuevo_perfil = false;
                        changed = true;
                        self.mostrar_toast("Perfil creado", false);
                    }
                });
            }
        });

        if pedir_galeria {
            self.abrir_galeria_perfil(perfil_id);
        }
        if pedir_quitar_foto {
            self.quitar_foto_perfil(perfil_id);
        }

        ui.add_space(12.0);

        // === APARIENCIA (TEMAS + ACENTOS + CONTROLES CON - / +) ===
        theme::glass_card(ui, pal, 18.0, egui::vec2(14.0, 14.0), |ui| {
            ui.label(theme::rich_bold("Tema y estilo", pal.fs(15.0), pal.text_primary));
            ui.add_space(8.0);

            let cols = if ui.available_width() >= 340.0 { 3 } else { 2 };
            let gap = 8.0;
            let tw = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(96.0);
            for chunk in models::ModoFondo::todos().chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for modo in chunk {
                        if theme::tarjeta_tema(
                            ui,
                            pal,
                            *modo,
                            self.data.ajustes.modo_fondo == *modo,
                            tw,
                        )
                        .clicked()
                        {
                            self.data.ajustes.modo_fondo = *modo;
                            changed = true;
                        }
                    }
                });
                ui.add_space(6.0);
            }

            ui.add_space(6.0);
            ui.label(theme::rich_reg("Color de acento", pal.fs(12.0), pal.text_secondary));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for ac in models::TemaAcento::todos() {
                    let activo = self.data.ajustes.acento == ac;
                    let w = ancho_pill(ui, ac.nombre(), pal.fs(11.0), 10.0, 58.0);
                    let resp = theme::boton_pill(ui, pal, ac.nombre(), 30.0, w, activo);
                    let sw_col = theme::accent_swatch(ac, pal.es_claro);
                    ui.painter().circle_filled(
                        egui::pos2(resp.rect.right() - 7.0, resp.rect.top() + 7.0),
                        4.0,
                        sw_col,
                    );
                    if resp.clicked() {
                        self.data.ajustes.acento = ac;
                        changed = true;
                    }
                }
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg(
                    "Contraste de tarjetas",
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::boton_pill(ui, pal, "+", 28.0, 32.0, false).clicked() {
                        self.data.ajustes.intensidad_cristal =
                            (self.data.ajustes.intensidad_cristal + 0.05).min(1.0);
                        changed = true;
                    }
                    ui.allocate_ui_with_layout(
                        egui::vec2(64.0, 28.0),
                        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                        |ui| {
                            ui.label(theme::rich_bold(
                                format!("{:.0}%", self.data.ajustes.intensidad_cristal * 100.0),
                                pal.fs(12.0),
                                pal.text_primary,
                            ));
                        },
                    );
                    if theme::boton_pill(ui, pal, "-", 28.0, 32.0, false).clicked() {
                        self.data.ajustes.intensidad_cristal =
                            (self.data.ajustes.intensidad_cristal - 0.05).max(0.30);
                        changed = true;
                    }
                });
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg(
                    "Tamaño de texto",
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::boton_pill(ui, pal, "+", 28.0, 32.0, false).clicked() {
                        self.data.ajustes.escala_texto =
                            (self.data.ajustes.escala_texto + 0.02).min(1.22);
                        changed = true;
                    }
                    ui.allocate_ui_with_layout(
                        egui::vec2(64.0, 28.0),
                        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                        |ui| {
                            ui.label(theme::rich_bold(
                                format!("{:.0}%", self.data.ajustes.escala_texto * 100.0),
                                pal.fs(12.0),
                                pal.text_primary,
                            ));
                        },
                    );
                    if theme::boton_pill(ui, pal, "-", 28.0, 32.0, false).clicked() {
                        self.data.ajustes.escala_texto =
                            (self.data.ajustes.escala_texto - 0.02).max(0.88);
                        changed = true;
                    }
                });
            });

            ui.add_space(10.0);
            let animar = self.data.ajustes.animaciones_fluidas;
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg(
                    "Resplandor sutil de fondo",
                    pal.fs(13.0),
                    pal.text_primary,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::switch_cristal(ui, pal, &mut self.data.ajustes.fondo_animado, animar)
                        .changed()
                    {
                        changed = true;
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg(
                    "Animaciones fluidas",
                    pal.fs(13.0),
                    pal.text_primary,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::switch_cristal(
                        ui,
                        pal,
                        &mut self.data.ajustes.animaciones_fluidas,
                        animar,
                    )
                    .changed()
                    {
                        changed = true;
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg(
                    "Animación de bienvenida",
                    pal.fs(13.0),
                    pal.text_primary,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::switch_cristal(
                        ui,
                        pal,
                        &mut self.data.ajustes.mostrar_bienvenida,
                        animar,
                    )
                    .changed()
                    {
                        changed = true;
                    }
                });
            });
            ui.add_space(8.0);
            if theme::boton_pill(ui, pal, "Ver bienvenida ahora", 34.0, 178.0, false).clicked() {
                self.splash = SplashState {
                    inicio: Instant::now(),
                    duracion: 2.6,
                    activo: true,
                };
            }
        });

        ui.add_space(12.0);

        // === ENTRENAMIENTO Y PANTALLA ===
        theme::glass_card(ui, pal, 18.0, egui::vec2(14.0, 14.0), |ui| {
            ui.label(theme::rich_bold(
                "Entrenamiento y pantalla",
                pal.fs(15.0),
                pal.text_primary,
            ));
            ui.add_space(8.0);
            let animar = self.data.ajustes.animaciones_fluidas;
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg(
                    "Descanso automático entre series",
                    pal.fs(13.0),
                    pal.text_primary,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::switch_cristal(ui, pal, &mut self.data.ajustes.auto_descanso, animar)
                        .changed()
                    {
                        changed = true;
                    }
                });
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg("Descanso base", pal.fs(12.0), pal.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::boton_pill(ui, pal, "+", 28.0, 32.0, false).clicked() {
                        self.data.ajustes.descanso_default_secs =
                            (self.data.ajustes.descanso_default_secs + 5).min(240);
                        changed = true;
                    }
                    ui.allocate_ui_with_layout(
                        egui::vec2(64.0, 28.0),
                        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                        |ui| {
                            ui.label(theme::rich_bold(
                                format!("{} seg", self.data.ajustes.descanso_default_secs),
                                pal.fs(12.0),
                                pal.accent,
                            ));
                        },
                    );
                    if theme::boton_pill(ui, pal, "-", 28.0, 32.0, false).clicked() {
                        self.data.ajustes.descanso_default_secs =
                            self.data.ajustes.descanso_default_secs.saturating_sub(5).max(15);
                        changed = true;
                    }
                });
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg("Zona horaria", pal.fs(12.0), pal.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::boton_pill(ui, pal, "+", 28.0, 32.0, false).clicked() {
                        self.data.ajustes.zona_horaria_horas =
                            (self.data.ajustes.zona_horaria_horas + 1).min(14);
                        changed = true;
                    }
                    ui.allocate_ui_with_layout(
                        egui::vec2(64.0, 28.0),
                        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                        |ui| {
                            ui.label(theme::rich_bold(
                                format!("UTC {:+}", self.data.ajustes.zona_horaria_horas),
                                pal.fs(12.0),
                                pal.text_primary,
                            ));
                        },
                    );
                    if theme::boton_pill(ui, pal, "-", 28.0, 32.0, false).clicked() {
                        self.data.ajustes.zona_horaria_horas =
                            (self.data.ajustes.zona_horaria_horas - 1).max(-12);
                        changed = true;
                    }
                });
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg("Margen superior", pal.fs(12.0), pal.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::boton_pill(ui, pal, "+", 28.0, 32.0, false).clicked() {
                        self.data.ajustes.margen_superior =
                            (self.data.ajustes.margen_superior + 2.0).min(80.0);
                        changed = true;
                    }
                    ui.allocate_ui_with_layout(
                        egui::vec2(64.0, 28.0),
                        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                        |ui| {
                            ui.label(theme::rich_bold(
                                format!("{:.0} px", self.data.ajustes.margen_superior),
                                pal.fs(12.0),
                                pal.text_primary,
                            ));
                        },
                    );
                    if theme::boton_pill(ui, pal, "-", 28.0, 32.0, false).clicked() {
                        self.data.ajustes.margen_superior =
                            (self.data.ajustes.margen_superior - 2.0).max(0.0);
                        changed = true;
                    }
                });
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg(
                    "Margen inferior (barra Android)",
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::boton_pill(ui, pal, "+", 28.0, 32.0, false).clicked() {
                        self.data.ajustes.margen_inferior =
                            (self.data.ajustes.margen_inferior + 2.0).min(80.0);
                        changed = true;
                    }
                    ui.allocate_ui_with_layout(
                        egui::vec2(64.0, 28.0),
                        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                        |ui| {
                            ui.label(theme::rich_bold(
                                format!("{:.0} px", self.data.ajustes.margen_inferior),
                                pal.fs(12.0),
                                pal.text_primary,
                            ));
                        },
                    );
                    if theme::boton_pill(ui, pal, "-", 28.0, 32.0, false).clicked() {
                        self.data.ajustes.margen_inferior =
                            (self.data.ajustes.margen_inferior - 2.0).max(0.0);
                        changed = true;
                    }
                });
            });
        });

        ui.add_space(12.0);

        // === DATOS ===
        theme::glass_card(ui, pal, 18.0, egui::vec2(14.0, 14.0), |ui| {
            ui.label(theme::rich_bold("Datos", pal.fs(15.0), pal.text_primary));
            ui.add_space(4.0);
            ui.label(theme::rich_reg(
                "Todos tus ajustes, rutinas y perfiles se guardan automáticamente al instante.",
                pal.fs(12.0),
                pal.text_secondary,
            ));
            ui.add_space(12.0);
            let bw = ui.available_width();
            if theme::boton_peligro(ui, pal, "Restablecer todo", 42.0, bw, false).clicked() {
                self.mostrar_confirm_reset = true;
            }
        });

        if changed {
            self.marcar_cambios(false);
        }
    }
}
