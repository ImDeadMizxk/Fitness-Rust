mod data;
mod models;
mod storage;
mod theme;

use eframe::egui::{self, Color32, Rounding, Sense, Stroke};
use models::{
    CategoriaEjercicio, Ejercicio, ModoFondo, NivelPersona, ObjetivoPersona, PerfilPersona,
    RegistroSesion, TemaAcento, TipoMedida, DIAS_CORTO, DIAS_LARGO,
};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use theme::{
    accent_swatch, anillo_temporizador, aplicar_estilo_global, avatar_tone, badge_pill,
    boton_cristal, dibujar_fondo_liquid, dibujar_icono, dibujar_logo, glass_card, glass_card_hero,
    switch_cristal, Icono, Palette,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pantalla {
    Bienvenida,
    Inicio,
    Dias,
    Ejercicios,
    Entreno,
    Ajustes,
}

pub struct FitnessGlassApp {
    data: models::AppData,
    data_dir: Option<PathBuf>,
    estado_guardado: String,
    sucio: bool,

    pantalla: Pantalla,
    pantalla_inicio: Instant,
    dia_seleccionado: usize,

    filtro_cat: Option<CategoriaEjercicio>,
    solo_activos: bool,
    ej_expandido: Option<u32>,

    modo_entreno_dia: Option<usize>,
    entreno_ej_idx: usize,
    es_descanso: bool,
    duracion_actual: Duration,
    restante: Duration,
    corriendo: bool,
    ultimo_tick: Option<Instant>,
    series_hechas_ej: u32,
    series_totales_sesion: u32,
    ejercicios_completados: Vec<u32>,
    inicio_sesion: Option<Instant>,

    modal_nueva_persona: bool,
    nuevo_nombre_persona: String,
    nuevo_objetivo: ObjetivoPersona,
    nuevo_nivel: NivelPersona,
    mostrar_teclado_persona: bool,

    modal_editar_nombre: bool,
    edit_nombre_persona: String,
    mostrar_teclado_editar: bool,

    modal_nuevo_ejercicio: bool,
    nuevo_ej_nombre: String,
    nuevo_ej_cat: CategoriaEjercicio,
    nuevo_ej_tipo: TipoMedida,
    mostrar_teclado_ej: bool,

    confirmar_borrar_perfil: bool,
    confirmar_reset_todo: bool,

    aviso: Option<(String, Instant)>,
}

impl FitnessGlassApp {
    pub fn new(data_dir: Option<PathBuf>) -> Self {
        let (data, estado_guardado) = storage::cargar(&data_dir);
        let hoy = storage::hoy_dia_semana_idx(data.ajustes.zona_horaria_horas);
        let pantalla_inicial = if data.ajustes.mostrar_bienvenida {
            Pantalla::Bienvenida
        } else {
            Pantalla::Inicio
        };
        let dur_def = Duration::from_secs(data.ajustes.descanso_default_secs as u64);

        let mut app = Self {
            data,
            data_dir,
            estado_guardado,
            sucio: false,
            pantalla: pantalla_inicial,
            pantalla_inicio: Instant::now(),
            dia_seleccionado: hoy,
            filtro_cat: None,
            solo_activos: false,
            ej_expandido: None,
            modo_entreno_dia: Some(hoy),
            entreno_ej_idx: 0,
            es_descanso: false,
            duracion_actual: dur_def,
            restante: dur_def,
            corriendo: false,
            ultimo_tick: None,
            series_hechas_ej: 0,
            series_totales_sesion: 0,
            ejercicios_completados: Vec::new(),
            inicio_sesion: None,
            modal_nueva_persona: false,
            nuevo_nombre_persona: String::new(),
            nuevo_objetivo: ObjetivoPersona::Fuerza,
            nuevo_nivel: NivelPersona::Intermedio,
            mostrar_teclado_persona: false,
            modal_editar_nombre: false,
            edit_nombre_persona: String::new(),
            mostrar_teclado_editar: false,
            modal_nuevo_ejercicio: false,
            nuevo_ej_nombre: String::new(),
            nuevo_ej_cat: CategoriaEjercicio::Pecho,
            nuevo_ej_tipo: TipoMedida::Repeticiones,
            mostrar_teclado_ej: false,
            confirmar_borrar_perfil: false,
            confirmar_reset_todo: false,
            aviso: None,
        };
        app.preparar_tiempo_ejercicio_actual();
        app
    }

    fn ir_a(&mut self, destino: Pantalla) {
        if self.pantalla != destino {
            self.pantalla = destino;
            self.pantalla_inicio = Instant::now();
        }
    }

    fn marcar_sucio(&mut self) {
        self.sucio = true;
    }

    fn notificar(&mut self, msg: impl Into<String>) {
        self.aviso = Some((msg.into(), Instant::now()));
    }

    fn guardar_ahora(&mut self) {
        match storage::guardar(&self.data_dir, &self.data) {
            Ok(msg) => {
                self.estado_guardado = msg;
                self.sucio = false;
            }
            Err(err) => {
                self.estado_guardado = err;
            }
        }
    }

    fn perfil_activo(&self) -> &PerfilPersona {
        &self.data.perfiles[self.data.perfil_activo_idx()]
    }

    fn hoy_idx(&self) -> usize {
        storage::hoy_dia_semana_idx(self.data.ajustes.zona_horaria_horas)
    }

    fn cola_entreno_ids(&self) -> Vec<u32> {
        let perfil = self.perfil_activo();
        if let Some(d) = self.modo_entreno_dia {
            if let Some(pd) = perfil.plan_semanal.iter().find(|p| p.dia_idx == d) {
                if !pd.ejercicio_ids.is_empty() {
                    return pd.ejercicio_ids.clone();
                }
            }
        }
        perfil
            .ejercicios
            .iter()
            .filter(|c| c.activo)
            .map(|c| c.ejercicio_id)
            .collect()
    }

    fn preparar_tiempo_ejercicio_actual(&mut self) {
        let cola = self.cola_entreno_ids();
        let secs = if let Some(&ej_id) = cola.get(self.entreno_ej_idx) {
            let ej_tipo = self.data.buscar_ejercicio(ej_id).map(|e| e.tipo);
            let cfg = self
                .perfil_activo()
                .ejercicios
                .iter()
                .find(|c| c.ejercicio_id == ej_id);
            match (ej_tipo, cfg) {
                (Some(TipoMedida::TiempoSegs), Some(c)) => c.valor.max(10) as u64,
                (_, Some(c)) => c.descanso_secs.max(15) as u64,
                _ => self.data.ajustes.descanso_default_secs as u64,
            }
        } else {
            self.data.ajustes.descanso_default_secs as u64
        };
        self.es_descanso = false;
        self.duracion_actual = Duration::from_secs(secs);
        self.restante = self.duracion_actual;
        self.corriendo = false;
        self.ultimo_tick = None;
    }

    fn iniciar_descanso(&mut self) {
        let cola = self.cola_entreno_ids();
        let descanso_secs = cola
            .get(self.entreno_ej_idx)
            .and_then(|id| {
                self.perfil_activo()
                    .ejercicios
                    .iter()
                    .find(|c| c.ejercicio_id == *id)
                    .map(|c| c.descanso_secs as u64)
            })
            .unwrap_or(self.data.ajustes.descanso_default_secs as u64);

        self.es_descanso = true;
        self.duracion_actual = Duration::from_secs(descanso_secs.max(10));
        self.restante = self.duracion_actual;
        self.corriendo = true;
        self.ultimo_tick = Some(Instant::now());
        if self.inicio_sesion.is_none() {
            self.inicio_sesion = Some(Instant::now());
        }
    }

    fn registrar_serie(&mut self) {
        if self.inicio_sesion.is_none() {
            self.inicio_sesion = Some(Instant::now());
        }
        self.series_hechas_ej += 1;
        self.series_totales_sesion += 1;

        let cola = self.cola_entreno_ids();
        if let Some(&ej_id) = cola.get(self.entreno_ej_idx) {
            let meta = self
                .perfil_activo()
                .ejercicios
                .iter()
                .find(|c| c.ejercicio_id == ej_id)
                .map(|c| c.series)
                .unwrap_or(3);
            if self.series_hechas_ej >= meta && !self.ejercicios_completados.contains(&ej_id) {
                self.ejercicios_completados.push(ej_id);
                self.notificar("Ejercicio completado");
            }
        }
        if self.data.ajustes.auto_descanso {
            self.iniciar_descanso();
        }
    }

    fn finalizar_sesion(&mut self) {
        let hoy = self.hoy_idx();
        let dia_idx = self.modo_entreno_dia.unwrap_or(hoy);
        let dia_nombre = DIAS_LARGO[dia_idx % 7].to_string();
        let rutina = self
            .perfil_activo()
            .plan_semanal
            .iter()
            .find(|p| p.dia_idx == dia_idx)
            .map(|p| p.nombre_rutina.clone())
            .unwrap_or_else(|| "Sesión libre".into());
        let dur_mins = self
            .inicio_sesion
            .map(|i| ((i.elapsed().as_secs() + 59) / 60).max(1) as u32)
            .unwrap_or(1);
        let fecha = storage::fecha_hoy_corta(self.data.ajustes.zona_horaria_horas);
        let hechos = self
            .ejercicios_completados
            .len()
            .max(if self.series_totales_sesion > 0 { 1 } else { 0 });
        let series = self.series_totales_sesion;

        let idx = self.data.perfil_activo_idx();
        self.data.perfiles[idx].historial.insert(
            0,
            RegistroSesion {
                fecha,
                dia_nombre,
                rutina,
                ejercicios_hechos: hechos,
                series_totales: series,
                duracion_mins: dur_mins,
            },
        );
        self.data.perfiles[idx].historial.truncate(30);

        self.series_hechas_ej = 0;
        self.series_totales_sesion = 0;
        self.ejercicios_completados.clear();
        self.inicio_sesion = None;
        self.entreno_ej_idx = 0;
        self.preparar_tiempo_ejercicio_actual();
        self.marcar_sucio();
        self.notificar("Sesión guardada en historial");
    }

    fn actualizar_reloj(&mut self) {
        if self.corriendo {
            let ahora = Instant::now();
            if let Some(prev) = self.ultimo_tick {
                let delta = ahora.saturating_duration_since(prev);
                self.restante = self.restante.saturating_sub(delta);
                if self.restante.is_zero() {
                    self.corriendo = false;
                    self.ultimo_tick = None;
                    if self.es_descanso {
                        self.es_descanso = false;
                        self.notificar("Descanso finalizado");
                        self.preparar_tiempo_ejercicio_actual();
                    } else {
                        self.registrar_serie();
                    }
                    return;
                }
            }
            self.ultimo_tick = Some(ahora);
        } else {
            self.ultimo_tick = None;
        }
    }

    fn dibujar_avatar(painter: &egui::Painter, center: egui::Pos2, r: f32, idx: usize, nombre: &str) {
        let (ring, core) = avatar_tone(idx);
        painter.circle_filled(center + egui::vec2(0.0, 2.0), r, Color32::from_rgba_unmultiplied(0, 0, 0, 80));
        painter.circle_filled(center, r, core);
        painter.circle_stroke(center, r, Stroke::new(1.5, ring));
        painter.circle_stroke(center, r - 2.6, Stroke::new(0.7, Color32::from_rgba_unmultiplied(255, 255, 255, 28)));
        let ini = nombre
            .chars()
            .next()
            .unwrap_or('U')
            .to_uppercase()
            .to_string();
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            ini,
            egui::FontId::proportional(r * 0.88),
            Color32::from_rgb(236, 242, 250),
        );
    }

    fn dibujar_teclado_tactil(
        ui: &mut egui::Ui,
        pal: &Palette,
        texto: &mut String,
        max_len: usize,
    ) {
        let filas = ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"];
        ui.add_space(6.0);
        glass_card(ui, pal, 16.0, egui::vec2(6.0, 8.0), |ui| {
            let w = ui.available_width();
            for fila in filas {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    let chars: Vec<char> = fila.chars().collect();
                    let kw = ((w - 3.0 * (chars.len() as f32 - 1.0)) / chars.len() as f32).max(20.0);
                    for ch in chars {
                        let label = if texto.is_empty() || texto.ends_with(' ') {
                            ch.to_string()
                        } else {
                            ch.to_ascii_lowercase().to_string()
                        };
                        if boton_cristal(ui, pal, &label, 34.0, kw, false).clicked()
                            && texto.chars().count() < max_len
                        {
                            texto.push_str(&label);
                        }
                    }
                });
                ui.add_space(3.0);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let w_sp = (w - 12.0) * 0.56;
                let w_bk = (w - 12.0) * 0.44;
                if boton_cristal(ui, pal, "Espacio", 34.0, w_sp, false).clicked()
                    && texto.chars().count() < max_len
                    && !texto.is_empty()
                {
                    texto.push(' ');
                }
                if boton_cristal(ui, pal, "Borrar", 34.0, w_bk, false).clicked() {
                    texto.pop();
                }
            });
        });
    }

    fn vista_bienvenida(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let time = ui.ctx().input(|i| i.time);
        let anim = self.data.ajustes.animaciones_fluidas;
        let hoy = self.hoy_idx();
        let perfiles_snap = self.data.perfiles.clone();
        let activo_id = self.data.perfil_activo_id;
        let rutina_hoy = self
            .perfil_activo()
            .plan_semanal
            .iter()
            .find(|d| d.dia_idx == hoy)
            .cloned();

        let mut entrar = false;
        let mut ir_entreno = false;
        let mut cambiar_perfil: Option<u32> = None;

        ui.add_space(10.0);

        // Emblema Liquid Glass animado flotando
        let float_y = if anim { (time as f32 * 1.4).sin() * 3.5 } else { 0.0 };
        let (logo_rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 126.0), Sense::hover());
        dibujar_logo(
            ui.painter(),
            logo_rect.center() + egui::vec2(0.0, float_y),
            104.0,
            pal,
            time,
            anim,
        );

        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("FITNESS GLASS")
                    .size(28.0)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new("ENTRENAMIENTO PERSONAL DE PRECISIÓN")
                    .size(10.5)
                    .color(pal.text_muted),
            );
        });

        ui.add_space(18.0);

        // Selector de perfiles en cristal ahumado
        glass_card(ui, pal, 24.0, egui::vec2(16.0, 16.0), |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("PERFILES")
                            .size(10.5)
                            .strong()
                            .color(pal.text_muted),
                    );
                    ui.label(
                        egui::RichText::new("Selecciona quién entrena")
                            .size(16.0)
                            .strong()
                            .color(pal.text_primary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if boton_cristal(ui, pal, "+ Persona", 30.0, 92.0, false).clicked() {
                        self.modal_nueva_persona = !self.modal_nueva_persona;
                        self.nuevo_nombre_persona.clear();
                    }
                });
            });
            ui.add_space(12.0);

            for p in &perfiles_snap {
                let es_activo = p.id == activo_id;
                let dias_activos = p.plan_semanal.iter().filter(|d| d.activo).count();
                let ejs_activos = p.ejercicios.iter().filter(|c| c.activo).count();
                let fill = if es_activo {
                    Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 26)
                } else {
                    Color32::from_rgba_unmultiplied(12, 16, 24, 130)
                };
                let border = if es_activo { pal.accent_line } else { pal.glass_rim_side };

                let resp = egui::Frame::none()
                    .fill(fill)
                    .stroke(Stroke::new(if es_activo { 1.3 } else { 0.9 }, border))
                    .rounding(Rounding::same(16.0))
                    .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (av_rect, _) = ui.allocate_exact_size(egui::vec2(42.0, 42.0), Sense::hover());
                            Self::dibujar_avatar(ui.painter(), av_rect.center(), 20.0, p.avatar_color_idx, &p.nombre);

                            ui.add_space(8.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(&p.nombre)
                                        .size(15.5)
                                        .strong()
                                        .color(pal.text_primary),
                                );
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} · {} días · {} ejerc.",
                                        p.objetivo.nombre(),
                                        dias_activos,
                                        ejs_activos
                                    ))
                                    .size(11.5)
                                    .color(pal.text_secondary),
                                );
                            });

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if es_activo {
                                    let (cr, _) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), Sense::hover());
                                    ui.painter().circle_filled(cr.center(), 12.0, pal.accent);
                                    dibujar_icono(ui.painter(), cr.center(), 14.0, Icono::Check, pal.on_accent);
                                }
                            });
                        });
                    })
                    .response
                    .interact(Sense::click());

                if resp.clicked() {
                    cambiar_perfil = Some(p.id);
                }
                ui.add_space(7.0);
            }

            if self.modal_nueva_persona {
                self.render_form_nueva_persona(ui, pal);
            }
        });

        ui.add_space(12.0);

        // Tarjeta destacada con reflejo animado
        glass_card_hero(ui, pal, 22.0, egui::vec2(16.0, 14.0), time, anim, |ui| {
            ui.label(
                egui::RichText::new(format!("SESIÓN DE HOY · {}", DIAS_LARGO[hoy].to_uppercase()))
                    .size(10.5)
                    .strong()
                    .color(pal.accent),
            );
            ui.add_space(2.0);
            if let Some(pd) = &rutina_hoy {
                let titulo = if pd.activo {
                    pd.nombre_rutina.as_str()
                } else {
                    "Día de recuperación"
                };
                ui.label(
                    egui::RichText::new(titulo)
                        .size(19.0)
                        .strong()
                        .color(pal.text_primary),
                );
                let sub = if pd.activo {
                    format!("{} ejercicios asignados · ~{} min estimados", pd.ejercicio_ids.len(), pd.ejercicio_ids.len() * 6)
                } else {
                    "Disponible entrenamiento libre desde el panel".into()
                };
                ui.label(egui::RichText::new(sub).size(12.0).color(pal.text_secondary));
            }
        });

        ui.add_space(16.0);

        let w = ui.available_width();
        if boton_cristal(ui, pal, "Entrar al panel", 50.0, w, true).clicked() {
            entrar = true;
        }
        ui.add_space(8.0);
        if boton_cristal(ui, pal, "Ir directo a entrenar hoy", 42.0, w, false).clicked() {
            ir_entreno = true;
        }

        if let Some(id) = cambiar_perfil {
            self.data.perfil_activo_id = id;
            self.dia_seleccionado = hoy;
            self.modo_entreno_dia = Some(hoy);
            self.entreno_ej_idx = 0;
            self.preparar_tiempo_ejercicio_actual();
            self.marcar_sucio();
        }
        if entrar {
            self.ir_a(Pantalla::Inicio);
        }
        if ir_entreno {
            self.modo_entreno_dia = Some(hoy);
            self.entreno_ej_idx = 0;
            self.preparar_tiempo_ejercicio_actual();
            self.ir_a(Pantalla::Entreno);
        }
    }

    fn render_form_nueva_persona(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let anim = self.data.ajustes.animaciones_fluidas;
        let _ = anim;
        ui.add_space(8.0);
        glass_card(ui, pal, 18.0, egui::vec2(12.0, 12.0), |ui| {
            ui.label(egui::RichText::new("Nuevo perfil").size(14.0).strong().color(pal.accent));
            ui.add_space(6.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.nuevo_nombre_persona)
                    .hint_text("Nombre (ej. Sofía, Alex...)")
                    .desired_width(ui.available_width())
                    .margin(egui::Margin::symmetric(10.0, 8.0)),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for chip in ["Evan", "Sofía", "Alex", "Invitado"] {
                    if boton_cristal(ui, pal, chip, 28.0, 72.0, false).clicked() {
                        self.nuevo_nombre_persona = chip.into();
                    }
                }
                let kb_lbl = if self.mostrar_teclado_persona { "Ocultar" } else { "Teclado" };
                if boton_cristal(ui, pal, kb_lbl, 28.0, 76.0, self.mostrar_teclado_persona).clicked() {
                    self.mostrar_teclado_persona = !self.mostrar_teclado_persona;
                }
            });
            if self.mostrar_teclado_persona {
                Self::dibujar_teclado_tactil(ui, pal, &mut self.nuevo_nombre_persona, 18);
            }

            ui.add_space(8.0);
            ui.label(egui::RichText::new("OBJETIVO").size(10.5).color(pal.text_muted));
            ui.horizontal_wrapped(|ui| {
                for obj in ObjetivoPersona::todos() {
                    if boton_cristal(ui, pal, obj.nombre(), 30.0, 82.0, self.nuevo_objetivo == obj).clicked() {
                        self.nuevo_objetivo = obj;
                    }
                }
            });
            ui.add_space(6.0);
            ui.label(egui::RichText::new("NIVEL").size(10.5).color(pal.text_muted));
            ui.horizontal_wrapped(|ui| {
                for nv in NivelPersona::todos() {
                    if boton_cristal(ui, pal, nv.nombre(), 30.0, 96.0, self.nuevo_nivel == nv).clicked() {
                        self.nuevo_nivel = nv;
                    }
                }
            });

            ui.add_space(10.0);
            let half = (ui.available_width() - 8.0) * 0.5;
            ui.horizontal(|ui| {
                if boton_cristal(ui, pal, "Cancelar", 36.0, half, false).clicked() {
                    self.modal_nueva_persona = false;
                    self.mostrar_teclado_persona = false;
                }
                if boton_cristal(ui, pal, "Guardar perfil", 36.0, half, true).clicked() {
                    let nombre = self.nuevo_nombre_persona.trim();
                    if !nombre.is_empty() {
                        let id = self.data.siguiente_perfil_id;
                        self.data.siguiente_perfil_id += 1;
                        let color_idx = self.data.perfiles.len();
                        let p = data::crear_perfil_nuevo(
                            id,
                            nombre.to_string(),
                            self.nuevo_objetivo,
                            self.nuevo_nivel,
                            color_idx,
                            &self.data.catalogo,
                            self.data.ajustes.descanso_default_secs,
                        );
                        self.data.perfiles.push(p);
                        self.data.perfil_activo_id = id;
                        self.modal_nueva_persona = false;
                        self.mostrar_teclado_persona = false;
                        self.nuevo_nombre_persona.clear();
                        self.marcar_sucio();
                        self.notificar("Perfil creado");
                    }
                }
            });
        });
    }

    fn vista_inicio(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let time = ui.ctx().input(|i| i.time);
        let anim = self.data.ajustes.animaciones_fluidas;
        let hoy = self.hoy_idx();
        let perfil = self.perfil_activo().clone();
        let dias_activos = perfil.plan_semanal.iter().filter(|d| d.activo).count();
        let ejs_activos = perfil.ejercicios.iter().filter(|c| c.activo).count();
        let total_sesiones = perfil.historial.len();
        let plan_hoy = perfil.plan_semanal.iter().find(|p| p.dia_idx == hoy).cloned();

        let mut go_bienvenida = false;
        let mut go_entreno: Option<Option<usize>> = None;
        let mut tap_dia: Option<usize> = None;

        ui.horizontal(|ui| {
            let (av, _) = ui.allocate_exact_size(egui::vec2(46.0, 46.0), Sense::hover());
            Self::dibujar_avatar(ui.painter(), av.center(), 22.0, perfil.avatar_color_idx, &perfil.nombre);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(format!("Hola, {}", perfil.nombre))
                        .size(22.0)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {} · {}",
                        DIAS_LARGO[hoy],
                        perfil.objetivo.nombre(),
                        perfil.nivel.nombre()
                    ))
                    .size(12.0)
                    .color(pal.text_secondary),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if boton_cristal(ui, pal, "Perfiles", 32.0, 76.0, false).clicked() {
                    go_bienvenida = true;
                }
            });
        });

        ui.add_space(16.0);

        // Hero card principal con reflejo de cristal líquido
        glass_card_hero(ui, pal, 24.0, egui::vec2(18.0, 16.0), time, anim, |ui| {
            let activo_hoy = plan_hoy.as_ref().map(|p| p.activo).unwrap_or(false);
            badge_pill(
                ui,
                if activo_hoy { "DÍA ACTIVO" } else { "DESCANSO" },
                if activo_hoy { pal.accent } else { pal.text_secondary },
                Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 26),
            );
            ui.add_space(8.0);
            let titulo = plan_hoy
                .as_ref()
                .map(|p| {
                    if p.activo {
                        p.nombre_rutina.as_str()
                    } else {
                        "Recuperación y movilidad"
                    }
                })
                .unwrap_or("Sin plan");
            ui.label(
                egui::RichText::new(titulo)
                    .size(24.0)
                    .strong()
                    .color(pal.text_primary),
            );
            let cant_ej = plan_hoy.as_ref().map(|p| p.ejercicio_ids.len()).unwrap_or(0);
            ui.label(
                egui::RichText::new(if cant_ej > 0 {
                    format!("{cant_ej} ejercicios asignados · ~{} min", cant_ej * 6)
                } else {
                    "Configura tus días o inicia una sesión libre".into()
                })
                .size(12.5)
                .color(pal.text_secondary),
            );
            ui.add_space(14.0);
            let w = ui.available_width();
            if boton_cristal(ui, pal, "Iniciar entrenamiento", 46.0, w, true).clicked() {
                go_entreno = Some(if cant_ej > 0 { Some(hoy) } else { None });
            }
        });

        ui.add_space(14.0);

        // 3 KPI en vidrio ahumado
        let gap = 8.0;
        let card_w = (ui.available_width() - gap * 2.0) / 3.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (val, lbl, col) in [
                (format!("{dias_activos}/7"), "DÍAS / SEM", pal.accent),
                (format!("{ejs_activos}"), "ACTIVOS", pal.accent_soft),
                (format!("{total_sesiones}"), "SESIONES", pal.success),
            ] {
                ui.allocate_ui(egui::vec2(card_w, 72.0), |ui| {
                    glass_card(ui, pal, 18.0, egui::vec2(8.0, 11.0), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new(val).size(22.0).strong().color(col));
                            ui.add_space(1.0);
                            ui.label(egui::RichText::new(lbl).size(9.5).color(pal.text_muted));
                        });
                    });
                });
            }
        });

        ui.add_space(14.0);

        // Plan semanal interactivo
        glass_card(ui, pal, 22.0, egui::vec2(14.0, 14.0), |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("PLAN SEMANAL")
                        .size(10.5)
                        .strong()
                        .color(pal.text_muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("Toca un día para editar")
                            .size(10.5)
                            .color(pal.text_muted),
                    );
                });
            });
            ui.add_space(10.0);
            let w = ui.available_width();
            let pw = (w - 6.0 * 5.0) / 7.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                for d in 0..7 {
                    let activo = perfil
                        .plan_semanal
                        .iter()
                        .find(|p| p.dia_idx == d)
                        .map(|p| p.activo)
                        .unwrap_or(false);
                    let es_hoy = d == hoy;
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(pw, 56.0), Sense::click());
                    let fill = if es_hoy {
                        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 34)
                    } else if activo {
                        pal.glass_fill_elevated
                    } else {
                        Color32::from_rgba_unmultiplied(12, 16, 24, 120)
                    };
                    let stroke = if es_hoy {
                        Stroke::new(1.3, pal.accent)
                    } else {
                        Stroke::new(0.8, pal.glass_rim_side)
                    };
                    ui.painter().rect_filled(r, Rounding::same(14.0), fill);
                    ui.painter().rect_stroke(r, Rounding::same(14.0), stroke);
                    if es_hoy {
                        ui.painter().line_segment(
                            [egui::pos2(r.left() + 8.0, r.top() + 1.0), egui::pos2(r.right() - 8.0, r.top() + 1.0)],
                            Stroke::new(1.4, pal.glass_highlight),
                        );
                    }
                    ui.painter().text(
                        egui::pos2(r.center().x, r.top() + 20.0),
                        egui::Align2::CENTER_CENTER,
                        DIAS_CORTO[d],
                        egui::FontId::proportional(13.5),
                        if activo || es_hoy { pal.text_primary } else { pal.text_muted },
                    );
                    let dot_col = if activo { pal.accent } else { Color32::from_rgba_unmultiplied(120, 134, 156, 65) };
                    ui.painter().circle_filled(egui::pos2(r.center().x, r.bottom() - 14.0), 3.4, dot_col);
                    if resp.clicked() {
                        tap_dia = Some(d);
                    }
                }
            });
        });

        ui.add_space(14.0);

        // Historial reciente
        glass_card(ui, pal, 22.0, egui::vec2(16.0, 14.0), |ui| {
            ui.label(
                egui::RichText::new("HISTORIAL RECIENTE")
                    .size(10.5)
                    .strong()
                    .color(pal.text_muted),
            );
            ui.add_space(8.0);
            if perfil.historial.is_empty() {
                ui.label(
                    egui::RichText::new("Aún no registras sesiones. Termina tu primer entrenamiento para verlo aquí.")
                        .size(12.5)
                        .color(pal.text_muted),
                );
            } else {
                for (ri, reg) in perfil.historial.iter().take(4).enumerate() {
                    if ri > 0 {
                        let y = ui.cursor().top();
                        let x0 = ui.available_rect_before_wrap().left();
                        let x1 = ui.available_rect_before_wrap().right();
                        ui.painter().line_segment(
                            [egui::pos2(x0, y), egui::pos2(x1, y)],
                            Stroke::new(0.7, pal.glass_rim_bottom),
                        );
                        ui.add_space(6.0);
                    }
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{} · {}", reg.dia_nombre, reg.rutina))
                                    .size(13.5)
                                    .strong()
                                    .color(pal.text_primary),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} · {} series · {} min",
                                    reg.fecha, reg.series_totales, reg.duracion_mins
                                ))
                                .size(11.0)
                                .color(pal.text_secondary),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            badge_pill(
                                ui,
                                &format!("{} ej.", reg.ejercicios_hechos),
                                pal.success,
                                Color32::from_rgba_unmultiplied(pal.success.r(), pal.success.g(), pal.success.b(), 26),
                            );
                        });
                    });
                    ui.add_space(6.0);
                }
            }
        });

        if go_bienvenida {
            self.ir_a(Pantalla::Bienvenida);
        }
        if let Some(modo) = go_entreno {
            self.modo_entreno_dia = modo;
            self.entreno_ej_idx = 0;
            self.preparar_tiempo_ejercicio_actual();
            self.ir_a(Pantalla::Entreno);
        }
        if let Some(d) = tap_dia {
            self.dia_seleccionado = d;
            self.ir_a(Pantalla::Dias);
        }
    }

    fn vista_dias(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let anim = self.data.ajustes.animaciones_fluidas;
        let perfil_nombre = self.perfil_activo().nombre.clone();
        ui.label(egui::RichText::new("PLANIFICACIÓN").size(10.5).strong().color(pal.text_muted));
        ui.label(
            egui::RichText::new("Días de entrenamiento")
                .size(24.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.label(
            egui::RichText::new(format!("Agenda semanal personalizada de {perfil_nombre}"))
                .size(12.5)
                .color(pal.text_secondary),
        );
        ui.add_space(12.0);

        glass_card(ui, pal, 20.0, egui::vec2(14.0, 12.0), |ui| {
            ui.label(egui::RichText::new("PLANTILLAS RÁPIDAS").size(10.5).strong().color(pal.text_muted));
            ui.add_space(7.0);
            let mut aplicar = None;
            ui.horizontal_wrapped(|ui| {
                for (i, lbl) in [
                    (0, "3 días Full Body"),
                    (1, "4 días Torso/Pierna"),
                    (2, "5 días PPL"),
                    (3, "6 días En casa"),
                ] {
                    if boton_cristal(ui, pal, lbl, 32.0, 138.0, false).clicked() {
                        aplicar = Some(i);
                    }
                }
            });
            if let Some(pl) = aplicar {
                let idx = self.data.perfil_activo_idx();
                data::aplicar_plantilla_semanal(&mut self.data.perfiles[idx], pl);
                self.marcar_sucio();
                self.notificar("Plantilla semanal aplicada");
            }
        });

        ui.add_space(12.0);

        let d_sel = self.dia_seleccionado;
        let idx = self.data.perfil_activo_idx();
        let w = ui.available_width();
        let pw = (w - 6.0 * 5.0) / 7.0;
        let mut nuevo_dia = d_sel;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            for d in 0..7 {
                let activo = self.data.perfiles[idx]
                    .plan_semanal
                    .iter()
                    .find(|p| p.dia_idx == d)
                    .map(|p| p.activo)
                    .unwrap_or(false);
                let sel = d == d_sel;
                let (r, resp) = ui.allocate_exact_size(egui::vec2(pw, 56.0), Sense::click());
                let fill = if sel {
                    pal.accent
                } else if activo {
                    pal.glass_fill_elevated
                } else {
                    Color32::from_rgba_unmultiplied(12, 16, 24, 130)
                };
                let stroke = Stroke::new(
                    if sel { 1.3 } else { 0.8 },
                    if sel { Color32::from_rgba_unmultiplied(255, 255, 255, 180) } else { pal.glass_rim_side },
                );
                ui.painter().rect_filled(r, Rounding::same(14.0), fill);
                ui.painter().rect_stroke(r, Rounding::same(14.0), stroke);
                ui.painter().text(
                    egui::pos2(r.center().x, r.top() + 20.0),
                    egui::Align2::CENTER_CENTER,
                    DIAS_CORTO[d],
                    egui::FontId::proportional(14.0),
                    if sel { pal.on_accent } else { pal.text_primary },
                );
                let dot_col = if sel {
                    pal.on_accent
                } else if activo {
                    pal.accent
                } else {
                    pal.text_muted
                };
                ui.painter().circle_filled(egui::pos2(r.center().x, r.bottom() - 14.0), 3.3, dot_col);
                if resp.clicked() {
                    nuevo_dia = d;
                }
            }
        });
        self.dia_seleccionado = nuevo_dia;

        ui.add_space(12.0);

        let d_cur = self.dia_seleccionado;
        let catalogo_snap: Vec<Ejercicio> = self.data.catalogo.clone();
        let activos_persona: Vec<u32> = self.data.perfiles[idx]
            .ejercicios
            .iter()
            .filter(|c| c.activo)
            .map(|c| c.ejercicio_id)
            .collect();

        let mut changed = false;
        let mut ir_a_entrenar = false;

        if let Some(pd) = self.data.perfiles[idx]
            .plan_semanal
            .iter_mut()
            .find(|p| p.dia_idx == d_cur)
        {
            glass_card(ui, pal, 22.0, egui::vec2(16.0, 14.0), |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(DIAS_LARGO[d_cur])
                                .size(20.0)
                                .strong()
                                .color(pal.text_primary),
                        );
                        ui.label(
                            egui::RichText::new(if pd.activo {
                                "Entrenamiento activo"
                            } else {
                                "Día de descanso"
                            })
                            .size(12.0)
                            .color(if pd.activo { pal.accent } else { pal.text_muted }),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if switch_cristal(ui, pal, &mut pd.activo, anim).changed() {
                            changed = true;
                            if pd.activo && pd.nombre_rutina == "Descanso" {
                                pd.nombre_rutina = "Rutina personalizada".into();
                            }
                        }
                    });
                });

                if pd.activo {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("ENFOQUE").size(10.5).color(pal.text_muted));
                    ui.horizontal_wrapped(|ui| {
                        for nombre in [
                            "Full Body",
                            "Torso",
                            "Pierna",
                            "Pecho/Brazos",
                            "Espalda",
                            "Core/Cardio",
                        ] {
                            let sel = pd.nombre_rutina == nombre;
                            if boton_cristal(ui, pal, nombre, 30.0, 102.0, sel).clicked() {
                                pd.nombre_rutina = nombre.into();
                                changed = true;
                            }
                        }
                    });

                    ui.add_space(12.0);
                    ui.label(
                        egui::RichText::new(format!("EJERCICIOS ({})", pd.ejercicio_ids.len()))
                            .size(10.5)
                            .strong()
                            .color(pal.text_muted),
                    );
                    ui.add_space(6.0);

                    for ej in &catalogo_snap {
                        if !activos_persona.contains(&ej.id) {
                            continue;
                        }
                        let incluido = pd.ejercicio_ids.contains(&ej.id);
                        let row_col = if incluido {
                            Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 26)
                        } else {
                            Color32::from_rgba_unmultiplied(12, 16, 24, 125)
                        };
                        let resp = egui::Frame::none()
                            .fill(row_col)
                            .stroke(Stroke::new(0.9, if incluido { pal.accent_line } else { pal.glass_rim_side }))
                            .rounding(Rounding::same(14.0))
                            .inner_margin(egui::Margin::symmetric(12.0, 9.0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new(&ej.nombre)
                                                .size(14.0)
                                                .strong()
                                                .color(pal.text_primary),
                                        );
                                        ui.label(
                                            egui::RichText::new(ej.categoria.nombre())
                                                .size(11.0)
                                                .color(pal.text_secondary),
                                        );
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let (cr, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), Sense::hover());
                                        if incluido {
                                            ui.painter().circle_filled(cr.center(), 11.0, pal.accent);
                                            dibujar_icono(ui.painter(), cr.center(), 13.0, Icono::Check, pal.on_accent);
                                        } else {
                                            ui.painter().circle_stroke(cr.center(), 10.0, Stroke::new(1.1, pal.text_muted));
                                        }
                                    });
                                });
                            })
                            .response
                            .interact(Sense::click());

                        if resp.clicked() {
                            if incluido {
                                pd.ejercicio_ids.retain(|id| *id != ej.id);
                            } else {
                                pd.ejercicio_ids.push(ej.id);
                            }
                            changed = true;
                        }
                        ui.add_space(5.0);
                    }

                    ui.add_space(8.0);
                    let w_btn = ui.available_width();
                    if boton_cristal(ui, pal, "Entrenar este día", 44.0, w_btn, true).clicked() {
                        ir_a_entrenar = true;
                    }
                } else {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Activa el interruptor superior para asignar una rutina a este día.")
                            .size(12.5)
                            .color(pal.text_muted),
                    );
                }
            });
        }

        if changed {
            self.marcar_sucio();
        }
        if ir_a_entrenar {
            self.modo_entreno_dia = Some(d_cur);
            self.entreno_ej_idx = 0;
            self.preparar_tiempo_ejercicio_actual();
            self.ir_a(Pantalla::Entreno);
        }
    }

    fn vista_ejercicios(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let anim = self.data.ajustes.animaciones_fluidas;
        let p_nombre = self.perfil_activo().nombre.clone();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("CATÁLOGO").size(10.5).strong().color(pal.text_muted));
                ui.label(
                    egui::RichText::new("Ejercicios")
                        .size(24.0)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.label(
                    egui::RichText::new(format!("Activos para {p_nombre}"))
                        .size(12.0)
                        .color(pal.text_secondary),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if boton_cristal(ui, pal, "+ Crear", 34.0, 82.0, true).clicked() {
                    self.modal_nuevo_ejercicio = !self.modal_nuevo_ejercicio;
                    self.nuevo_ej_nombre.clear();
                }
            });
        });

        ui.add_space(10.0);

        if self.modal_nuevo_ejercicio {
            glass_card(ui, pal, 20.0, egui::vec2(14.0, 12.0), |ui| {
                ui.label(egui::RichText::new("Nuevo ejercicio propio").size(14.5).strong().color(pal.accent));
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.nuevo_ej_nombre)
                        .hint_text("Nombre (ej. Prensa, Remo barra...)")
                        .desired_width(ui.available_width())
                        .margin(egui::Margin::symmetric(10.0, 8.0)),
                );
                ui.add_space(6.0);
                let kb_lbl = if self.mostrar_teclado_ej { "Ocultar teclado" } else { "Teclado táctil" };
                if boton_cristal(ui, pal, kb_lbl, 28.0, 130.0, self.mostrar_teclado_ej).clicked() {
                    self.mostrar_teclado_ej = !self.mostrar_teclado_ej;
                }
                if self.mostrar_teclado_ej {
                    Self::dibujar_teclado_tactil(ui, pal, &mut self.nuevo_ej_nombre, 26);
                }

                ui.add_space(8.0);
                ui.label(egui::RichText::new("CATEGORÍA").size(10.5).color(pal.text_muted));
                ui.horizontal_wrapped(|ui| {
                    for cat in CategoriaEjercicio::todos() {
                        if boton_cristal(ui, pal, cat.nombre(), 28.0, 72.0, self.nuevo_ej_cat == cat).clicked() {
                            self.nuevo_ej_cat = cat;
                        }
                    }
                });
                ui.add_space(6.0);
                ui.label(egui::RichText::new("MEDICIÓN").size(10.5).color(pal.text_muted));
                let hw = (ui.available_width() - 8.0) * 0.5;
                ui.horizontal(|ui| {
                    if boton_cristal(ui, pal, "Repeticiones", 30.0, hw, self.nuevo_ej_tipo == TipoMedida::Repeticiones).clicked() {
                        self.nuevo_ej_tipo = TipoMedida::Repeticiones;
                    }
                    if boton_cristal(ui, pal, "Tiempo (seg)", 30.0, hw, self.nuevo_ej_tipo == TipoMedida::TiempoSegs).clicked() {
                        self.nuevo_ej_tipo = TipoMedida::TiempoSegs;
                    }
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if boton_cristal(ui, pal, "Cancelar", 36.0, hw, false).clicked() {
                        self.modal_nuevo_ejercicio = false;
                        self.mostrar_teclado_ej = false;
                    }
                    if boton_cristal(ui, pal, "Añadir", 36.0, hw, true).clicked() {
                        let nombre = self.nuevo_ej_nombre.trim();
                        if !nombre.is_empty() {
                            let id = self.data.siguiente_ejercicio_id;
                            self.data.siguiente_ejercicio_id += 1;
                            self.data.catalogo.push(Ejercicio {
                                id,
                                nombre: nombre.into(),
                                categoria: self.nuevo_ej_cat,
                                tipo: self.nuevo_ej_tipo,
                                dificultad: "Propia".into(),
                                descripcion: "Ejercicio personalizado".into(),
                                personalizado: true,
                            });
                            let desc_def = self.data.ajustes.descanso_default_secs;
                            let activo_idx = self.data.perfil_activo_idx();
                            for (pi, p) in self.data.perfiles.iter_mut().enumerate() {
                                p.ejercicios.push(models::ConfigEjercicio {
                                    ejercicio_id: id,
                                    activo: pi == activo_idx,
                                    series: 3,
                                    valor: if self.nuevo_ej_tipo == TipoMedida::Repeticiones { 12 } else { 45 },
                                    descanso_secs: desc_def,
                                });
                            }
                            self.modal_nuevo_ejercicio = false;
                            self.mostrar_teclado_ej = false;
                            self.nuevo_ej_nombre.clear();
                            self.marcar_sucio();
                            self.notificar("Ejercicio añadido");
                        }
                    }
                });
            });
            ui.add_space(10.0);
        }

        ui.horizontal_wrapped(|ui| {
            if boton_cristal(ui, pal, "Todos", 29.0, 66.0, self.filtro_cat.is_none()).clicked() {
                self.filtro_cat = None;
            }
            for cat in CategoriaEjercicio::todos() {
                if boton_cristal(ui, pal, cat.nombre(), 29.0, 72.0, self.filtro_cat == Some(cat)).clicked() {
                    self.filtro_cat = Some(cat);
                }
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Mostrar solo mis activos").size(12.5).color(pal.text_secondary));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                switch_cristal(ui, pal, &mut self.solo_activos, anim);
            });
        });
        ui.add_space(10.0);

        let idx = self.data.perfil_activo_idx();
        let catalogo_snap: Vec<Ejercicio> = self.data.catalogo.clone();
        let mut changed = false;
        let mut borrar_custom_id: Option<u32> = None;

        for ej in catalogo_snap {
            if let Some(cat) = self.filtro_cat {
                if ej.categoria != cat {
                    continue;
                }
            }
            let Some(cfg) = self.data.perfiles[idx]
                .ejercicios
                .iter_mut()
                .find(|c| c.ejercicio_id == ej.id)
            else {
                continue;
            };
            if self.solo_activos && !cfg.activo {
                continue;
            }
            let expandido = self.ej_expandido == Some(ej.id);
            let exp_t = if anim {
                ui.ctx().animate_bool_with_time(egui::Id::new(("ej_acc", ej.id)), expandido, 0.22)
            } else if expandido {
                1.0
            } else {
                0.0
            };

            glass_card(ui, pal, 18.0, egui::vec2(14.0, 11.0), |ui| {
                ui.horizontal(|ui| {
                    let text_area = ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(&ej.nombre)
                                .size(14.5)
                                .strong()
                                .color(pal.text_primary),
                        );
                        let unidad = match ej.tipo {
                            TipoMedida::Repeticiones => "reps",
                            TipoMedida::TiempoSegs => "seg",
                        };
                        ui.label(
                            egui::RichText::new(format!(
                                "{} · {}x{} {} · desc {}s",
                                ej.categoria.nombre(),
                                cfg.series,
                                cfg.valor,
                                unidad,
                                cfg.descanso_secs
                            ))
                            .size(11.2)
                            .color(pal.text_secondary),
                        );
                    });
                    let click_info = ui.interact(text_area.response.rect, ui.id().with(("exp", ej.id)), Sense::click());
                    if click_info.clicked() {
                        self.ej_expandido = if expandido { None } else { Some(ej.id) };
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if switch_cristal(ui, pal, &mut cfg.activo, anim).changed() {
                            changed = true;
                        }
                        if ej.personalizado && boton_cristal(ui, pal, "X", 26.0, 28.0, false).clicked() {
                            borrar_custom_id = Some(ej.id);
                        }
                    });
                });

                if exp_t > 0.05 {
                    ui.add_space(6.0 * exp_t);
                    let r_div = ui.available_rect_before_wrap();
                    let mid_x = r_div.center().x;
                    let half_w = (r_div.width() * 0.5) * exp_t;
                    ui.painter().line_segment(
                        [egui::pos2(mid_x - half_w, r_div.top()), egui::pos2(mid_x + half_w, r_div.top())],
                        Stroke::new(0.8, pal.accent_line),
                    );
                    ui.add_space(6.0 * exp_t);

                    if exp_t > 0.35 {
                        ui.label(
                            egui::RichText::new(&ej.descripcion)
                                .size(11.5)
                                .color(pal.text_muted),
                        );
                        ui.add_space(7.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Series:").size(12.0).color(pal.text_secondary));
                            if boton_cristal(ui, pal, "-", 28.0, 34.0, false).clicked() && cfg.series > 1 {
                                cfg.series -= 1;
                                changed = true;
                            }
                            ui.label(egui::RichText::new(format!("{}", cfg.series)).size(14.0).strong());
                            if boton_cristal(ui, pal, "+", 28.0, 34.0, false).clicked() && cfg.series < 12 {
                                cfg.series += 1;
                                changed = true;
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let lbl = if ej.tipo == TipoMedida::Repeticiones { "Reps:" } else { "Segs:" };
                            let step = if ej.tipo == TipoMedida::Repeticiones { 1 } else { 5 };
                            ui.label(egui::RichText::new(lbl).size(12.0).color(pal.text_secondary));
                            if boton_cristal(ui, pal, "-", 28.0, 34.0, false).clicked() && cfg.valor > step {
                                cfg.valor -= step;
                                changed = true;
                            }
                            ui.label(egui::RichText::new(format!("{}", cfg.valor)).size(14.0).strong());
                            if boton_cristal(ui, pal, "+", 28.0, 34.0, false).clicked() && cfg.valor < 300 {
                                cfg.valor += step;
                                changed = true;
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Descanso:").size(12.0).color(pal.text_secondary));
                            if boton_cristal(ui, pal, "-", 28.0, 34.0, false).clicked() && cfg.descanso_secs > 15 {
                                cfg.descanso_secs -= 5;
                                changed = true;
                            }
                            ui.label(egui::RichText::new(format!("{}s", cfg.descanso_secs)).size(14.0).strong());
                            if boton_cristal(ui, pal, "+", 28.0, 34.0, false).clicked() && cfg.descanso_secs < 240 {
                                cfg.descanso_secs += 5;
                                changed = true;
                            }
                        });
                    }
                }
            });
            ui.add_space(7.0);
        }

        if let Some(del_id) = borrar_custom_id {
            self.data.catalogo.retain(|e| e.id != del_id);
            for p in &mut self.data.perfiles {
                p.ejercicios.retain(|c| c.ejercicio_id != del_id);
                for d in &mut p.plan_semanal {
                    d.ejercicio_ids.retain(|id| *id != del_id);
                }
            }
            self.marcar_sucio();
            self.notificar("Ejercicio eliminado");
        }
        if changed {
            self.marcar_sucio();
        }
    }

    fn vista_entreno(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let time = ui.ctx().input(|i| i.time);
        let anim = self.data.ajustes.animaciones_fluidas;
        let hoy = self.hoy_idx();
        let cola = self.cola_entreno_ids();
        if self.entreno_ej_idx >= cola.len() && !cola.is_empty() {
            self.entreno_ej_idx = 0;
        }

        ui.horizontal(|ui| {
            let hoy_sel = self.modo_entreno_dia == Some(hoy);
            let libre_sel = self.modo_entreno_dia.is_none();
            let hw = (ui.available_width() - 8.0) * 0.5;
            if boton_cristal(ui, pal, "Rutina de hoy", 34.0, hw, hoy_sel).clicked() {
                self.modo_entreno_dia = Some(hoy);
                self.entreno_ej_idx = 0;
                self.series_hechas_ej = 0;
                self.preparar_tiempo_ejercicio_actual();
            }
            if boton_cristal(ui, pal, "Todos mis activos", 34.0, hw, libre_sel).clicked() {
                self.modo_entreno_dia = None;
                self.entreno_ej_idx = 0;
                self.series_hechas_ej = 0;
                self.preparar_tiempo_ejercicio_actual();
            }
        });

        ui.add_space(12.0);

        if cola.is_empty() {
            glass_card(ui, pal, 22.0, egui::vec2(18.0, 22.0), |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Sin ejercicios activos")
                            .size(18.0)
                            .strong()
                            .color(pal.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Activa ejercicios en la pestaña Días o Ejercicios.")
                            .size(13.0)
                            .color(pal.text_secondary),
                    );
                });
            });
            return;
        }

        let ej_id = cola[self.entreno_ej_idx];
        let ej_opt = self.data.buscar_ejercicio(ej_id).cloned();
        let cfg_opt = self
            .perfil_activo()
            .ejercicios
            .iter()
            .find(|c| c.ejercicio_id == ej_id)
            .cloned();

        let (ej_nombre, ej_meta_txt) = match (&ej_opt, &cfg_opt) {
            (Some(ej), Some(cfg)) => {
                let u = if ej.tipo == TipoMedida::Repeticiones { "reps" } else { "seg" };
                (
                    ej.nombre.clone(),
                    format!(
                        "{} · Serie {}/{} · {} {}",
                        ej.categoria.nombre(),
                        (self.series_hechas_ej + 1).min(cfg.series),
                        cfg.series,
                        cfg.valor,
                        u
                    ),
                )
            }
            _ => ("Ejercicio".into(), String::new()),
        };

        // Cronógrafo circular Liquid Glass
        glass_card_hero(ui, pal, 26.0, egui::vec2(16.0, 18.0), time, anim, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(ej_nombre)
                        .size(21.0)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.label(
                    egui::RichText::new(ej_meta_txt)
                        .size(12.5)
                        .color(pal.text_secondary),
                );
                ui.add_space(10.0);

                let total_f = self.duracion_actual.as_secs_f32().max(1.0);
                let rest_f = self.restante.as_secs_f32();
                let progreso = (rest_f / total_f).clamp(0.0, 1.0);
                let segs_t = self.restante.as_secs();
                let mm = segs_t / 60;
                let ss = segs_t % 60;
                let tiempo_txt = format!("{mm:02}:{ss:02}");
                let etiqueta = if self.es_descanso {
                    "DESCANSO"
                } else if self.restante.is_zero() {
                    "COMPLETADO"
                } else {
                    "EN CURSO"
                };
                let color_arco = if self.es_descanso {
                    pal.success
                } else if segs_t <= 5 && self.corriendo {
                    pal.warning
                } else {
                    pal.accent
                };

                let size_ring = ui.available_width().min(226.0);
                anillo_temporizador(
                    ui,
                    pal,
                    progreso,
                    &tiempo_txt,
                    etiqueta,
                    color_arco,
                    size_ring,
                    time,
                    self.corriendo && anim,
                );

                ui.add_space(12.0);
                ui.horizontal_wrapped(|ui| {
                    for s in [30_u64, 45, 60, 90, 120] {
                        let sel = self.duracion_actual.as_secs() == s;
                        if boton_cristal(ui, pal, &format!("{s}s"), 30.0, 56.0, sel).clicked() {
                            self.duracion_actual = Duration::from_secs(s);
                            self.restante = self.duracion_actual;
                            self.corriendo = false;
                            self.ultimo_tick = None;
                        }
                    }
                });

                ui.add_space(12.0);
                let w = ui.available_width();
                let w_main = (w - 8.0) * 0.56;
                let w_sec = (w - 8.0) * 0.44;
                ui.horizontal(|ui| {
                    let lbl = if self.corriendo { "Pausar" } else { "Iniciar" };
                    if boton_cristal(ui, pal, lbl, 46.0, w_main, true).clicked() {
                        if self.restante.is_zero() {
                            self.restante = self.duracion_actual;
                        }
                        self.corriendo = !self.corriendo;
                        self.ultimo_tick = if self.corriendo { Some(Instant::now()) } else { None };
                        if self.corriendo && self.inicio_sesion.is_none() {
                            self.inicio_sesion = Some(Instant::now());
                        }
                    }
                    if boton_cristal(ui, pal, "Reiniciar", 46.0, w_sec, false).clicked() {
                        self.restante = self.duracion_actual;
                        self.corriendo = false;
                        self.ultimo_tick = None;
                    }
                });

                ui.add_space(8.0);
                let w_half = (w - 8.0) * 0.5;
                ui.horizontal(|ui| {
                    if boton_cristal(ui, pal, "+1 Serie hecha", 40.0, w_half, false).clicked() {
                        self.registrar_serie();
                    }
                    if boton_cristal(ui, pal, "Siguiente ejerc.", 40.0, w_half, false).clicked() {
                        self.entreno_ej_idx = (self.entreno_ej_idx + 1) % cola.len();
                        self.series_hechas_ej = 0;
                        self.preparar_tiempo_ejercicio_actual();
                    }
                });
            });
        });

        ui.add_space(12.0);

        // Cola de ejercicios con barra de progreso animada
        glass_card(ui, pal, 22.0, egui::vec2(14.0, 12.0), |ui| {
            let ratio_target = self.ejercicios_completados.len() as f32 / cola.len().max(1) as f32;
            let ratio_anim = if anim {
                ui.ctx().animate_value_with_time(egui::Id::new("cola_prog"), ratio_target, 0.28)
            } else {
                ratio_target
            };

            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("SESIÓN ({}/{})", self.ejercicios_completados.len(), cola.len()))
                        .size(10.5)
                        .strong()
                        .color(pal.text_muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{} series", self.series_totales_sesion))
                            .size(11.5)
                            .color(pal.accent),
                    );
                });
            });
            ui.add_space(6.0);
            let (bar_rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 5.0), Sense::hover());
            ui.painter().rect_filled(bar_rect, Rounding::same(3.0), Color32::from_rgba_unmultiplied(255, 255, 255, 20));
            let fill_w = (bar_rect.width() * ratio_anim.clamp(0.0, 1.0)).max(0.0);
            if fill_w > 1.0 {
                let fill_r = egui::Rect::from_min_size(bar_rect.left_top(), egui::vec2(fill_w, bar_rect.height()));
                ui.painter().rect_filled(fill_r, Rounding::same(3.0), pal.accent);
            }
            ui.add_space(10.0);

            for (i, id) in cola.iter().enumerate() {
                let nombre = self
                    .data
                    .buscar_ejercicio(*id)
                    .map(|e| e.nombre.as_str())
                    .unwrap_or("Ejercicio");
                let actual = i == self.entreno_ej_idx;
                let hecho = self.ejercicios_completados.contains(id);
                let fill = if actual {
                    pal.accent_glow
                } else {
                    Color32::from_rgba_unmultiplied(12, 16, 24, 120)
                };
                let resp = egui::Frame::none()
                    .fill(fill)
                    .stroke(Stroke::new(if actual { 1.2 } else { 0.8 }, if actual { pal.accent_line } else { pal.glass_rim_side }))
                    .rounding(Rounding::same(13.0))
                    .inner_margin(egui::Margin::symmetric(11.0, 8.0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("{}. {}", i + 1, nombre))
                                    .size(13.5)
                                    .strong()
                                    .color(pal.text_primary),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if hecho {
                                    badge_pill(
                                        ui,
                                        "Hecho",
                                        pal.success,
                                        Color32::from_rgba_unmultiplied(pal.success.r(), pal.success.g(), pal.success.b(), 26),
                                    );
                                } else if actual {
                                    badge_pill(
                                        ui,
                                        "Actual",
                                        pal.accent,
                                        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 26),
                                    );
                                }
                            });
                        });
                    })
                    .response
                    .interact(Sense::click());
                if resp.clicked() {
                    self.entreno_ej_idx = i;
                    self.series_hechas_ej = 0;
                    self.preparar_tiempo_ejercicio_actual();
                }
                ui.add_space(5.0);
            }
            ui.add_space(6.0);
            let wf = ui.available_width();
            if boton_cristal(ui, pal, "Finalizar y guardar sesión", 44.0, wf, true).clicked() {
                self.finalizar_sesion();
            }
        });
    }

    fn vista_ajustes(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let time = ui.ctx().input(|i| i.time);
        let anim = self.data.ajustes.animaciones_fluidas;

        ui.label(egui::RichText::new("PREFERENCIAS").size(10.5).strong().color(pal.text_muted));
        ui.label(
            egui::RichText::new("Ajustes y perfiles")
                .size(24.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.label(
            egui::RichText::new("Guardado automático local en tu teléfono")
                .size(12.0)
                .color(pal.text_secondary),
        );
        ui.add_space(12.0);

        let idx = self.data.perfil_activo_idx();
        let mut changed = false;

        glass_card(ui, pal, 22.0, egui::vec2(16.0, 14.0), |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("PERSONA ACTIVA").size(10.5).strong().color(pal.text_muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if boton_cristal(ui, pal, "Renombrar", 28.0, 88.0, false).clicked() {
                        self.modal_editar_nombre = !self.modal_editar_nombre;
                        self.edit_nombre_persona = self.data.perfiles[idx].nombre.clone();
                    }
                });
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(&self.data.perfiles[idx].nombre)
                    .size(19.0)
                    .strong()
                    .color(pal.accent),
            );

            if self.modal_editar_nombre {
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.edit_nombre_persona)
                        .desired_width(ui.available_width())
                        .margin(egui::Margin::symmetric(10.0, 8.0)),
                );
                ui.add_space(6.0);
                let kb = if self.mostrar_teclado_editar { "Ocultar teclado" } else { "Teclado táctil" };
                if boton_cristal(ui, pal, kb, 28.0, 128.0, self.mostrar_teclado_editar).clicked() {
                    self.mostrar_teclado_editar = !self.mostrar_teclado_editar;
                }
                if self.mostrar_teclado_editar {
                    Self::dibujar_teclado_tactil(ui, pal, &mut self.edit_nombre_persona, 18);
                }
                ui.add_space(6.0);
                if boton_cristal(ui, pal, "Aplicar nombre", 34.0, ui.available_width(), true).clicked() {
                    let limpio = self.edit_nombre_persona.trim();
                    if !limpio.is_empty() {
                        self.data.perfiles[idx].nombre = limpio.into();
                        self.modal_editar_nombre = false;
                        self.mostrar_teclado_editar = false;
                        changed = true;
                        self.notificar("Nombre actualizado");
                    }
                }
            }

            ui.add_space(10.0);
            ui.label(egui::RichText::new("OBJETIVO").size(10.5).color(pal.text_muted));
            ui.horizontal_wrapped(|ui| {
                for obj in ObjetivoPersona::todos() {
                    let sel = self.data.perfiles[idx].objetivo == obj;
                    if boton_cristal(ui, pal, obj.nombre(), 30.0, 82.0, sel).clicked() {
                        self.data.perfiles[idx].objetivo = obj;
                        changed = true;
                    }
                }
            });

            ui.add_space(8.0);
            ui.label(egui::RichText::new("NIVEL").size(10.5).color(pal.text_muted));
            ui.horizontal_wrapped(|ui| {
                for nv in NivelPersona::todos() {
                    let sel = self.data.perfiles[idx].nivel == nv;
                    if boton_cristal(ui, pal, nv.nombre(), 30.0, 96.0, sel).clicked() {
                        self.data.perfiles[idx].nivel = nv;
                        changed = true;
                    }
                }
            });

            ui.add_space(10.0);
            let hw = (ui.available_width() - 8.0) * 0.5;
            ui.horizontal(|ui| {
                if boton_cristal(ui, pal, "+ Nueva persona", 36.0, hw, false).clicked() {
                    self.modal_nueva_persona = !self.modal_nueva_persona;
                    self.nuevo_nombre_persona.clear();
                }
                if self.data.perfiles.len() > 1 {
                    let lbl = if self.confirmar_borrar_perfil {
                        "Confirmar borrar"
                    } else {
                        "Borrar perfil"
                    };
                    if boton_cristal(ui, pal, lbl, 36.0, hw, self.confirmar_borrar_perfil).clicked() {
                        if self.confirmar_borrar_perfil {
                            let del_id = self.data.perfiles[idx].id;
                            self.data.perfiles.retain(|p| p.id != del_id);
                            self.data.perfil_activo_id = self.data.perfiles[0].id;
                            self.confirmar_borrar_perfil = false;
                            changed = true;
                            self.notificar("Perfil eliminado");
                        } else {
                            self.confirmar_borrar_perfil = true;
                        }
                    }
                }
            });

            if self.modal_nueva_persona {
                self.render_form_nueva_persona(ui, pal);
            }
        });

        ui.add_space(12.0);

        glass_card(ui, pal, 22.0, egui::vec2(16.0, 14.0), |ui| {
            ui.label(egui::RichText::new("APARIENCIA LIQUID GLASS").size(10.5).strong().color(pal.text_muted));
            ui.add_space(8.0);
            let hw = (ui.available_width() - 8.0) * 0.5;
            ui.horizontal(|ui| {
                if boton_cristal(ui, pal, "Obsidiana", 36.0, hw, self.data.ajustes.modo_fondo == ModoFondo::Oscuro).clicked() {
                    self.data.ajustes.modo_fondo = ModoFondo::Oscuro;
                    changed = true;
                }
                if boton_cristal(ui, pal, "Titanio Oscuro", 36.0, hw, self.data.ajustes.modo_fondo == ModoFondo::Claro).clicked() {
                    self.data.ajustes.modo_fondo = ModoFondo::Claro;
                    changed = true;
                }
            });

            ui.add_space(10.0);
            ui.label(egui::RichText::new("ACENTO METÁLICO").size(10.5).color(pal.text_muted));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for tema in TemaAcento::todos() {
                    let sel = self.data.ajustes.acento == tema;
                    let col = accent_swatch(tema);
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(126.0, 34.0), Sense::click());
                    let fill = if sel {
                        Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 36)
                    } else {
                        Color32::from_rgba_unmultiplied(12, 16, 24, 150)
                    };
                    ui.painter().rect_filled(r, Rounding::same(12.0), fill);
                    ui.painter().rect_stroke(r, Rounding::same(12.0), Stroke::new(if sel { 1.3 } else { 0.8 }, if sel { col } else { pal.glass_rim_side }));
                    ui.painter().circle_filled(egui::pos2(r.left() + 16.0, r.center().y), 6.0, col);
                    ui.painter().text(
                        egui::pos2(r.left() + 30.0, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        tema.nombre(),
                        egui::FontId::proportional(12.5),
                        pal.text_primary,
                    );
                    if resp.clicked() {
                        self.data.ajustes.acento = tema;
                        changed = true;
                    }
                }
            });

            ui.add_space(10.0);
            ui.label(egui::RichText::new("Densidad del cristal ahumado").size(12.0).color(pal.text_secondary));
            if ui.add(egui::Slider::new(&mut self.data.ajustes.intensidad_cristal, 0.3..=1.0).show_value(true)).changed() {
                changed = true;
            }
        });

        ui.add_space(12.0);

        glass_card(ui, pal, 22.0, egui::vec2(16.0, 14.0), |ui| {
            ui.label(egui::RichText::new("ENTRENAMIENTO Y PANTALLA").size(10.5).strong().color(pal.text_muted));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Animaciones fluidas").size(13.0).color(pal.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if switch_cristal(ui, pal, &mut self.data.ajustes.animaciones_fluidas, anim).changed() {
                        changed = true;
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Auto-iniciar descanso tras serie").size(13.0).color(pal.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if switch_cristal(ui, pal, &mut self.data.ajustes.auto_descanso, anim).changed() {
                        changed = true;
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Mostrar bienvenida al abrir").size(13.0).color(pal.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if switch_cristal(ui, pal, &mut self.data.ajustes.mostrar_bienvenida, anim).changed() {
                        changed = true;
                    }
                });
            });

            ui.add_space(8.0);
            ui.label(egui::RichText::new(format!("Descanso por defecto: {} seg", self.data.ajustes.descanso_default_secs)).size(12.0).color(pal.text_secondary));
            if ui.add(egui::Slider::new(&mut self.data.ajustes.descanso_default_secs, 15..=180)).changed() {
                changed = true;
            }

            ui.add_space(6.0);
            ui.label(egui::RichText::new(format!("Zona horaria (UTC): {:+}", self.data.ajustes.zona_horaria_horas)).size(12.0).color(pal.text_secondary));
            if ui.add(egui::Slider::new(&mut self.data.ajustes.zona_horaria_horas, -12..=14)).changed() {
                changed = true;
            }

            ui.add_space(6.0);
            ui.label(egui::RichText::new(format!("Margen superior (cámara): {:.0}", self.data.ajustes.margen_superior)).size(12.0).color(pal.text_secondary));
            if ui.add(egui::Slider::new(&mut self.data.ajustes.margen_superior, 0.0..=80.0)).changed() {
                changed = true;
            }

            ui.add_space(4.0);
            ui.label(egui::RichText::new(format!("Margen inferior (gestos): {:.0}", self.data.ajustes.margen_inferior)).size(12.0).color(pal.text_secondary));
            if ui.add(egui::Slider::new(&mut self.data.ajustes.margen_inferior, 0.0..=60.0)).changed() {
                changed = true;
            }
        });

        ui.add_space(12.0);

        glass_card(ui, pal, 22.0, egui::vec2(16.0, 14.0), |ui| {
            ui.horizontal(|ui| {
                let (lr, _) = ui.allocate_exact_size(egui::vec2(46.0, 46.0), Sense::hover());
                dibujar_logo(ui.painter(), lr.center(), 44.0, pal, time, anim);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Fitness Glass v2.0.0").size(15.5).strong().color(pal.text_primary));
                    ui.label(egui::RichText::new(&self.estado_guardado).size(11.5).color(pal.success));
                });
            });
            ui.add_space(10.0);
            let hw = (ui.available_width() - 8.0) * 0.5;
            ui.horizontal(|ui| {
                if boton_cristal(ui, pal, "Guardar ahora", 38.0, hw, true).clicked() {
                    self.guardar_ahora();
                    self.notificar("Cambios guardados");
                }
                let r_lbl = if self.confirmar_reset_todo { "Confirmar reset" } else { "Restablecer todo" };
                if boton_cristal(ui, pal, r_lbl, 38.0, hw, false).clicked() {
                    if self.confirmar_reset_todo {
                        self.data = data::datos_iniciales();
                        self.confirmar_reset_todo = false;
                        self.guardar_ahora();
                        self.notificar("App restablecida");
                    } else {
                        self.confirmar_reset_todo = true;
                    }
                }
            });
        });

        if changed {
            self.marcar_sucio();
        }
    }

    fn barra_navegacion_cristal(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let items: [(Pantalla, &str, Icono); 5] = [
            (Pantalla::Inicio, "Inicio", Icono::Inicio),
            (Pantalla::Dias, "Días", Icono::Dias),
            (Pantalla::Ejercicios, "Ejerc.", Icono::Ejercicios),
            (Pantalla::Entreno, "Entreno", Icono::Entreno),
            (Pantalla::Ajustes, "Ajustes", Icono::Ajustes),
        ];

        let target_idx = items.iter().position(|(p, _, _)| *p == self.pantalla).unwrap_or(0) as f32;
        let anim_idx = if self.data.ajustes.animaciones_fluidas {
            ui.ctx().animate_value_with_time(egui::Id::new("dock_pill_pos"), target_idx, 0.24)
        } else {
            target_idx
        };

        ui.add_space(6.0);
        let pad_x = 12.0;
        let bar_w = (ui.available_width() - pad_x * 2.0).max(200.0);
        let mut destino: Option<Pantalla> = None;

        ui.horizontal(|ui| {
            ui.add_space(pad_x);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(bar_w, 64.0), Sense::hover());
            let painter = ui.painter();
            let r = Rounding::same(24.0);

            // Sombra flotante + cuerpo de cristal ahumado denso
            painter.rect_filled(rect.translate(egui::vec2(0.0, 8.0)).expand(2.0), Rounding::same(26.0), Color32::from_rgba_unmultiplied(0, 0, 0, 72));
            painter.rect_filled(rect.translate(egui::vec2(0.0, 4.0)), r, pal.glass_shadow_deep);
            painter.rect_filled(rect, r, Color32::from_rgba_unmultiplied(14, 18, 26, 224));
            painter.rect_stroke(rect, r, Stroke::new(1.0, pal.glass_rim_top));
            painter.line_segment(
                [egui::pos2(rect.left() + 26.0, rect.top() + 0.9), egui::pos2(rect.right() - 26.0, rect.top() + 0.9)],
                Stroke::new(1.3, pal.glass_highlight),
            );

            // Píldora activa que se desliza suavemente entre pestañas
            let tab_w = bar_w / items.len() as f32;
            let pill_rect = egui::Rect::from_min_size(
                egui::pos2(rect.left() + anim_idx * tab_w + 5.0, rect.top() + 5.0),
                egui::vec2(tab_w - 10.0, 54.0),
            );
            painter.rect_filled(pill_rect, Rounding::same(18.0), pal.accent_glow);
            painter.rect_stroke(pill_rect, Rounding::same(18.0), Stroke::new(1.0, pal.accent_line));
            painter.line_segment(
                [egui::pos2(pill_rect.left() + 12.0, pill_rect.top() + 1.0), egui::pos2(pill_rect.right() - 12.0, pill_rect.top() + 1.0)],
                Stroke::new(1.1, Color32::from_rgba_unmultiplied(255, 255, 255, 110)),
            );

            for (i, (pant, lbl, ic)) in items.iter().enumerate() {
                let tab_rect = egui::Rect::from_min_size(
                    egui::pos2(rect.left() + i as f32 * tab_w, rect.top()),
                    egui::vec2(tab_w, 64.0),
                );
                let resp = ui.interact(tab_rect, ui.id().with(("nav", i)), Sense::click());
                let activo = self.pantalla == *pant;
                let col = if activo { pal.accent_soft } else { pal.text_muted };
                let lift = if activo { -2.0 } else { 0.0 };
                dibujar_icono(
                    painter,
                    egui::pos2(tab_rect.center().x, tab_rect.center().y - 8.0 + lift),
                    if activo { 22.0 } else { 20.0 },
                    *ic,
                    col,
                );
                painter.text(
                    egui::pos2(tab_rect.center().x, tab_rect.center().y + 15.0),
                    egui::Align2::CENTER_CENTER,
                    *lbl,
                    egui::FontId::proportional(10.5),
                    col,
                );
                if resp.clicked() {
                    destino = Some(*pant);
                }
            }
        });

        if let Some(d) = destino {
            self.ir_a(d);
        }
        ui.add_space(self.data.ajustes.margen_inferior + 6.0);
    }
}

impl eframe::App for FitnessGlassApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.actualizar_reloj();
        if self.sucio {
            self.guardar_ahora();
        }
        if let Some((_, ts)) = &self.aviso {
            if ts.elapsed() > Duration::from_secs(3) {
                self.aviso = None;
            }
        }

        let anim = self.data.ajustes.animaciones_fluidas;
        let pal = Palette::from_ajustes(&self.data.ajustes);
        aplicar_estilo_global(ctx, &pal);

        let trans_elapsed = self.pantalla_inicio.elapsed().as_secs_f32();
        let trans_p = if anim { (trans_elapsed / 0.28).clamp(0.0, 1.0) } else { 1.0 };
        let trans_ease = 1.0 - (1.0 - trans_p).powi(3);

        if anim {
            let interval = if self.corriendo || trans_p < 1.0 { 16 } else { 33 };
            ctx.request_repaint_after(Duration::from_millis(interval));
        } else if self.corriendo {
            ctx.request_repaint_after(Duration::from_millis(100));
        }

        let full_rect = ctx.screen_rect();
        let time = ctx.input(|i| i.time);
        let bg_painter = ctx.layer_painter(egui::LayerId::background());
        dibujar_fondo_liquid(&bg_painter, full_rect, time, &pal, anim);

        if self.pantalla != Pantalla::Bienvenida {
            egui::TopBottomPanel::bottom("nav_glass")
                .frame(egui::Frame::none())
                .show_separator_line(false)
                .show(ctx, |ui| {
                    self.barra_navegacion_cristal(ui, &pal);
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                ui.add_space(self.data.ajustes.margen_superior);

                // Notificación flotante con entrada y salida suave
                if let Some((msg, ts)) = self.aviso.clone() {
                    let age = ts.elapsed().as_secs_f32();
                    let fade = if age < 0.22 {
                        age / 0.22
                    } else if age > 2.55 {
                        ((3.0 - age) / 0.45).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let drop = if anim { (1.0 - fade) * -6.0 } else { 0.0 };
                    ui.add_space(drop.max(0.0));
                    egui::Frame::none()
                        .inner_margin(egui::Margin::symmetric(16.0, 2.0))
                        .show(ui, |ui| {
                            let bg = Color32::from_rgba_unmultiplied(
                                pal.accent.r(),
                                pal.accent.g(),
                                pal.accent.b(),
                                (36.0 * fade) as u8,
                            );
                            let bd = Color32::from_rgba_unmultiplied(
                                pal.accent.r(),
                                pal.accent.g(),
                                pal.accent.b(),
                                (135.0 * fade) as u8,
                            );
                            egui::Frame::none()
                                .fill(bg)
                                .stroke(Stroke::new(1.0, bd))
                                .rounding(Rounding::same(14.0))
                                .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.vertical_centered(|ui| {
                                        ui.label(
                                            egui::RichText::new(msg)
                                                .size(12.5)
                                                .strong()
                                                .color(Color32::from_rgba_unmultiplied(240, 246, 255, (255.0 * fade) as u8)),
                                        );
                                    });
                                });
                        });
                    ui.add_space(6.0);
                }

                // Entrada con sutil deslizamiento vertical al cambiar de pantalla
                ui.add_space((1.0 - trans_ease) * 14.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::none()
                            .inner_margin(egui::Margin::symmetric(16.0, 4.0))
                            .show(ui, |ui| match self.pantalla {
                                Pantalla::Bienvenida => self.vista_bienvenida(ui, &pal),
                                Pantalla::Inicio => self.vista_inicio(ui, &pal),
                                Pantalla::Dias => self.vista_dias(ui, &pal),
                                Pantalla::Ejercicios => self.vista_ejercicios(ui, &pal),
                                Pantalla::Entreno => self.vista_entreno(ui, &pal),
                                Pantalla::Ajustes => self.vista_ajustes(ui, &pal),
                            });
                        ui.add_space(24.0);
                    });
            });

        // Velo sutil de fundido al cambiar de vista
        if anim && trans_p < 1.0 {
            let fg_painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("screen_fade_veil"),
            ));
            let alpha = ((1.0 - trans_ease) * 96.0) as u8;
            fg_painter.rect_filled(
                full_rect,
                Rounding::same(0.0),
                Color32::from_rgba_unmultiplied(pal.bg_bottom.r(), pal.bg_bottom.g(), pal.bg_bottom.b(), alpha),
            );
        }
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    let data_dir = app.internal_data_path();
    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };

    let _ = eframe::run_native(
        "Fitness Glass",
        options,
        Box::new(move |_cc| Ok(Box::new(FitnessGlassApp::new(data_dir)))),
    );
}
