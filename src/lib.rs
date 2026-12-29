mod data;
mod models;
mod storage;
mod theme;

use eframe::egui::{self, Color32, Rounding, Sense, Stroke, TextureHandle};
use models::{
    CategoriaEjercicio, Ejercicio, ModoFondo, NivelPersona, ObjetivoPersona, PerfilPersona,
    RegistroSesion, TemaAcento, TipoMedida, DIAS_CORTO, DIAS_LARGO,
};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};
use theme::{
    accent_swatch, anillo_temporizador, aplicar_estilo_global, avatar_tone, badge_pill,
    boton_cristal, boton_peligro, cargar_avatar_circular, cargar_miniatura_cuadrada,
    dibujar_avatar_perfil, dibujar_fondo_solido, dibujar_icono, dibujar_logo, font_bold, font_reg,
    glass_card, glass_card_hero, procesar_y_guardar_avatar, rich_bold, rich_med, rich_reg,
    snap_pos, switch_cristal, tarjeta_tema, Icono, Palette,
};

const MAX_IMAGEN_BYTES: u64 = 15 * 1024 * 1024;
const MAX_GALERIA_ITEMS: usize = 18;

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
    logo_tex: Option<TextureHandle>,
    avatar_tex: HashMap<u32, (String, Option<TextureHandle>)>,
    estado_guardado: String,
    sucio: bool,
    ultimo_estilo_key: Option<(u8, u8, u32, u32)>,

    pantalla: Pantalla,
    pantalla_inicio: Instant,
    dia_seleccionado: usize,

    filtro_cat: Option<CategoriaEjercicio>,
    solo_activos: bool,
    ej_expandido: Option<u32>,
    confirmar_borrar_ej: Option<u32>,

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
    nuevo_avatar_color: usize,

    modal_editar_nombre: bool,
    edit_nombre_persona: String,

    modal_selector_avatar: bool,
    galeria_rutas: Vec<PathBuf>,
    galeria_pendiente: Vec<PathBuf>,
    galeria_tex: HashMap<PathBuf, Option<TextureHandle>>,
    galeria_acceso_externo: bool,

    modal_nuevo_ejercicio: bool,
    nuevo_ej_nombre: String,
    nuevo_ej_cat: CategoriaEjercicio,
    nuevo_ej_tipo: TipoMedida,

    confirmar_borrar_perfil: bool,
    confirmar_reset_todo: bool,

    aviso: Option<(String, Instant)>,
}

fn es_imagen_soportada(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(ext.to_ascii_lowercase().as_str(), "jpg" | "jpeg" | "png")
}

fn recolectar_imagenes_dir(
    dir: &Path,
    depth: usize,
    out: &mut Vec<(SystemTime, PathBuf)>,
    limite: usize,
) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        if out.len() >= limite {
            break;
        }
        let path = entry.path();
        let nombre = entry.file_name().to_string_lossy().to_string();
        if nombre.starts_with('.') {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            if depth > 0 {
                recolectar_imagenes_dir(&path, depth - 1, out, limite);
            }
        } else if meta.is_file() && meta.len() > 0 && meta.len() <= MAX_IMAGEN_BYTES {
            if es_imagen_soportada(&path) {
                let mtime = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                out.push((mtime, path));
            }
        }
    }
    true
}

fn escanear_imagenes_dispositivo(data_dir: &Option<PathBuf>) -> (Vec<PathBuf>, bool) {
    let mut halladas: Vec<(SystemTime, PathBuf)> = Vec::new();
    let mut acceso_externo = false;

    if let Some(dir) = data_dir {
        let priv_avatars = dir.join("avatars");
        let _ = recolectar_imagenes_dir(&priv_avatars, 0, &mut halladas, 60);
    }

    let app_ext_dirs = [
        "/storage/emulated/0/Android/data/com.evan.ejercicios/files/avatars",
        "/sdcard/Android/data/com.evan.ejercicios/files/avatars",
    ];
    for d in app_ext_dirs {
        let _ = recolectar_imagenes_dir(Path::new(d), 0, &mut halladas, 100);
    }

    let ext_dirs = [
        ("/storage/emulated/0/DCIM", 1_usize),
        ("/storage/emulated/0/Pictures", 1),
        ("/storage/emulated/0/Download", 0),
        ("/sdcard/DCIM", 1),
        ("/sdcard/Pictures", 1),
        ("/sdcard/Download", 0),
    ];
    for (d, depth) in ext_dirs {
        if recolectar_imagenes_dir(Path::new(d), depth, &mut halladas, 360) {
            acceso_externo = true;
        }
    }

    halladas.sort_by(|a, b| b.0.cmp(&a.0));

    let mut unicas: Vec<PathBuf> = Vec::new();
    let mut vistas_firma: Vec<(String, u64)> = Vec::new();
    for (_, p) in halladas {
        let fname = p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if fname.starts_with("perfil_") && p.to_string_lossy().contains("/avatars/") {
            continue;
        }
        let sz = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        if vistas_firma.iter().any(|(n, s)| n == &fname && *s == sz) {
            continue;
        }
        vistas_firma.push((fname, sz));
        unicas.push(p);
        if unicas.len() >= MAX_GALERIA_ITEMS {
            break;
        }
    }

    (unicas, acceso_externo)
}

#[inline]
fn ancho_chip(ui: &egui::Ui, pal: &Palette, texto: &str, min_w: f32) -> f32 {
    let galley = ui
        .painter()
        .layout_no_wrap(texto.to_owned(), font_reg(pal.fs(12.0)), pal.text_primary);
    (galley.size().x + 24.0).max(min_w)
}

impl FitnessGlassApp {
    pub fn new(data_dir: Option<PathBuf>, logo_tex: Option<TextureHandle>) -> Self {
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
            logo_tex,
            avatar_tex: HashMap::new(),
            estado_guardado,
            sucio: false,
            ultimo_estilo_key: None,
            pantalla: pantalla_inicial,
            pantalla_inicio: Instant::now(),
            dia_seleccionado: hoy,
            filtro_cat: None,
            solo_activos: false,
            ej_expandido: None,
            confirmar_borrar_ej: None,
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
            nuevo_avatar_color: 0,
            modal_editar_nombre: false,
            edit_nombre_persona: String::new(),
            modal_selector_avatar: false,
            galeria_rutas: Vec::new(),
            galeria_pendiente: Vec::new(),
            galeria_tex: HashMap::new(),
            galeria_acceso_externo: false,
            modal_nuevo_ejercicio: false,
            nuevo_ej_nombre: String::new(),
            nuevo_ej_cat: CategoriaEjercicio::Pecho,
            nuevo_ej_tipo: TipoMedida::Repeticiones,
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
            self.confirmar_borrar_ej = None;
            self.confirmar_borrar_perfil = false;
            self.confirmar_reset_todo = false;
        }
    }

    #[inline]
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

    fn sincronizar_avatares(&mut self, ctx: &egui::Context) {
        for p in &self.data.perfiles {
            match &p.avatar_path {
                Some(path_str) if !path_str.is_empty() => {
                    let ya_cargado = self
                        .avatar_tex
                        .get(&p.id)
                        .map(|(k, _)| k == path_str)
                        .unwrap_or(false);
                    if !ya_cargado {
                        let key = format!("avatar_{}_{}", p.id, path_str);
                        let tex = cargar_avatar_circular(ctx, &key, Path::new(path_str));
                        self.avatar_tex.insert(p.id, (path_str.clone(), tex));
                    }
                }
                _ => {
                    self.avatar_tex.remove(&p.id);
                }
            }
        }
    }

    fn textura_avatar(&self, perfil_id: u32) -> Option<TextureHandle> {
        self.avatar_tex
            .get(&perfil_id)
            .and_then(|(_, t)| t.clone())
    }

    fn escanear_galeria(&mut self) {
        let (rutas, acceso) = escanear_imagenes_dispositivo(&self.data_dir);
        self.galeria_acceso_externo = acceso;
        self.galeria_pendiente = rutas
            .iter()
            .filter(|r| !self.galeria_tex.contains_key(*r))
            .cloned()
            .collect();
        self.galeria_rutas = rutas;
    }

    fn cargar_siguiente_miniatura(&mut self, ctx: &egui::Context) {
        if !self.modal_selector_avatar {
            return;
        }
        if let Some(path) = self.galeria_pendiente.pop() {
            let key = format!("thumb_{}", path.to_string_lossy());
            let tex = cargar_miniatura_cuadrada(ctx, &key, &path, 128);
            self.galeria_tex.insert(path, tex);
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }

    fn aplicar_foto_perfil(&mut self, perfil_id: u32, origen: &Path) {
        let destino_opt = self
            .data_dir
            .as_ref()
            .map(|d| d.join("avatars").join(format!("perfil_{perfil_id}.png")));

        let path_final = if let Some(dest) = destino_opt {
            match procesar_y_guardar_avatar(origen, &dest) {
                Ok(()) => dest.to_string_lossy().to_string(),
                Err(e) => {
                    self.notificar(e);
                    return;
                }
            }
        } else {
            origen.to_string_lossy().to_string()
        };

        if let Some(p) = self.data.perfiles.iter_mut().find(|p| p.id == perfil_id) {
            p.avatar_path = Some(path_final);
        }
        self.avatar_tex.remove(&perfil_id);
        self.modal_selector_avatar = false;
        self.marcar_sucio();
        self.notificar("Foto de perfil actualizada");
    }

    fn quitar_foto_perfil(&mut self, perfil_id: u32) {
        let mut borrar_archivo: Option<PathBuf> = None;
        if let Some(p) = self.data.perfiles.iter_mut().find(|p| p.id == perfil_id) {
            if let Some(path_str) = p.avatar_path.take() {
                if let Some(dir) = &self.data_dir {
                    let priv_avatars = dir.join("avatars");
                    let cand = PathBuf::from(&path_str);
                    if cand.starts_with(&priv_avatars) {
                        borrar_archivo = Some(cand);
                    }
                }
            }
        }
        if let Some(f) = borrar_archivo {
            let _ = fs::remove_file(f);
        }
        self.avatar_tex.remove(&perfil_id);
        self.marcar_sucio();
        self.notificar("Foto eliminada");
    }

    #[inline]
    fn perfil_activo(&self) -> &PerfilPersona {
        &self.data.perfiles[self.data.perfil_activo_idx()]
    }

    #[inline]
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

    fn render_selector_colores_avatar(ui: &mut egui::Ui, pal: &Palette, seleccionado: &mut usize) -> bool {
        let mut cambio = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            for i in 0..8 {
                let (ring, core, _) = avatar_tone(i, pal.es_claro);
                let sel = (*seleccionado % 8) == i;
                let (r, resp) = ui.allocate_exact_size(egui::vec2(30.0, 30.0), Sense::click());
                ui.painter().circle_filled(r.center(), 12.0, core);
                ui.painter()
                    .circle_stroke(r.center(), 12.0, Stroke::new(if sel { 2.4 } else { 1.3 }, ring));
                if sel {
                    dibujar_icono(ui.painter(), r.center(), 12.0, Icono::Check, ring);
                }
                if resp.clicked() {
                    *seleccionado = i;
                    cambio = true;
                }
            }
        });
        cambio
    }

    fn render_selector_avatar(&mut self, ui: &mut egui::Ui, pal: &Palette, perfil_id: u32) {
        let p_snap = self.data.perfiles.iter().find(|p| p.id == perfil_id).cloned();
        let Some(perfil) = p_snap else {
            return;
        };
        let tex_actual = self.textura_avatar(perfil_id);
        let tiene_foto = perfil.avatar_path.is_some();
        let mut color_sel = perfil.avatar_color_idx;
        let mut cerrar = false;
        let mut reescanear = false;
        let mut quitar = false;
        let mut elegir_foto: Option<PathBuf> = None;

        ui.add_space(10.0);
        glass_card(ui, pal, 16.0, egui::vec2(14.0, 12.0), |ui| {
            ui.horizontal(|ui| {
                let (av_rect, _) = ui.allocate_exact_size(egui::vec2(52.0, 52.0), Sense::hover());
                dibujar_avatar_perfil(
                    ui.painter(),
                    av_rect.center(),
                    24.0,
                    perfil.avatar_color_idx,
                    &perfil.nombre,
                    tex_actual.as_ref(),
                    pal.es_claro,
                );
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.label(rich_bold("Imagen de perfil", pal.fs(14.0), pal.text_primary));
                    ui.label(rich_reg(
                        if tiene_foto {
                            "Foto activa · puedes cambiarla abajo"
                        } else {
                            "Elige una foto o color de anillo"
                        },
                        pal.fs(11.0),
                        pal.text_secondary,
                    ));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if boton_cristal(ui, pal, "Cerrar", 28.0, 68.0, false).clicked() {
                        cerrar = true;
                    }
                });
            });

            ui.add_space(10.0);
            ui.label(rich_bold("COLOR DE ANILLO", pal.fs(11.0), pal.text_muted));
            ui.add_space(6.0);
            let cambio_color = Self::render_selector_colores_avatar(ui, pal, &mut color_sel);
            if cambio_color {
                if let Some(p) = self.data.perfiles.iter_mut().find(|p| p.id == perfil_id) {
                    p.avatar_color_idx = color_sel;
                }
                self.marcar_sucio();
            }

            ui.add_space(10.0);
            let hw = (ui.available_width() - 8.0) * 0.5;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if boton_cristal(ui, pal, "Reescanear fotos", 32.0, if tiene_foto { hw } else { ui.available_width() }, false).clicked() {
                    reescanear = true;
                }
                if tiene_foto && boton_peligro(ui, pal, "Quitar foto", 32.0, hw, false).clicked() {
                    quitar = true;
                }
            });

            ui.add_space(10.0);
            ui.label(rich_bold("FOTOS EN TU TELÉFONO", pal.fs(11.0), pal.text_muted));
            ui.add_space(6.0);

            if self.galeria_rutas.is_empty() {
                let msg = if self.galeria_acceso_externo {
                    "No se encontraron imágenes .jpg o .png en DCIM, Pictures ni Download. También puedes copiar una foto en Android/data/com.evan.ejercicios/files/avatars/ y pulsar Reescanear fotos."
                } else {
                    "Activa el permiso «Fotos y videos» en Ajustes de Android → Aplicaciones → Fitness Glass → Permisos, o copia una imagen (.jpg/.png) en Android/data/com.evan.ejercicios/files/avatars/ y pulsa Reescanear fotos."
                };
                ui.label(rich_reg(msg, pal.fs(11.0), pal.text_muted));
            } else {
                let gap = 8.0;
                let cols = 3_usize;
                let cell = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).max(58.0);
                for chunk in self.galeria_rutas.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for path in chunk {
                            let (r, resp) = ui.allocate_exact_size(egui::vec2(cell, cell), Sense::click());
                            if let Some(Some(t)) = self.galeria_tex.get(path) {
                                ui.painter().image(
                                    t.id(),
                                    r,
                                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                    Color32::WHITE,
                                );
                                ui.painter().rect_stroke(
                                    r,
                                    Rounding::same(cell * 0.16),
                                    Stroke::new(1.0, pal.glass_rim_side),
                                );
                            } else {
                                ui.painter().rect_filled(r, Rounding::same(cell * 0.16), pal.glass_surface_subtle);
                                ui.painter().rect_stroke(r, Rounding::same(cell * 0.16), Stroke::new(1.0, pal.glass_rim_side));
                                dibujar_icono(ui.painter(), r.center(), 20.0, Icono::Imagen, pal.text_muted);
                            }
                            if resp.clicked() {
                                elegir_foto = Some(path.clone());
                            }
                        }
                    });
                    ui.add_space(gap);
                }
            }
        });

        if reescanear {
            self.escanear_galeria();
        }
        if quitar {
            self.quitar_foto_perfil(perfil_id);
        }
        if let Some(ruta) = elegir_foto {
            self.aplicar_foto_perfil(perfil_id, &ruta);
        }
        if cerrar {
            self.modal_selector_avatar = false;
        }
    }

    fn vista_bienvenida(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let hoy = self.hoy_idx();
        let logo_tex = self.logo_tex.clone();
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

        let (logo_rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 124.0), Sense::hover());
        dibujar_logo(ui.painter(), logo_tex.as_ref(), logo_rect.center(), 106.0, pal);

        ui.vertical_centered(|ui| {
            ui.label(rich_bold("Fitness Glass", pal.fs(28.0), pal.text_primary));
            ui.add_space(2.0);
            ui.label(rich_med(
                "ENTRENAMIENTO PERSONAL",
                pal.fs(11.0),
                pal.text_muted,
            ));
        });

        ui.add_space(16.0);

        glass_card(ui, pal, 20.0, egui::vec2(16.0, 15.0), |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(rich_bold("PERFILES", pal.fs(11.0), pal.text_muted));
                    ui.label(rich_bold("Selecciona quién entrena", pal.fs(16.0), pal.text_primary));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let bw = ancho_chip(ui, pal, "+ Persona", 94.0);
                    if boton_cristal(ui, pal, "+ Persona", 32.0, bw, false).clicked() {
                        self.modal_nueva_persona = !self.modal_nueva_persona;
                        self.nuevo_nombre_persona.clear();
                        self.nuevo_avatar_color = self.data.perfiles.len() % 8;
                    }
                });
            });
            ui.add_space(12.0);

            for p in &perfiles_snap {
                let es_activo = p.id == activo_id;
                let tex_p = self.textura_avatar(p.id);
                let fill = if es_activo {
                    pal.accent_glow
                } else {
                    pal.glass_surface_subtle
                };
                let border = if es_activo {
                    pal.accent_line
                } else {
                    pal.glass_rim_side
                };

                let resp = egui::Frame::none()
                    .fill(fill)
                    .stroke(Stroke::new(if es_activo { 1.3 } else { 1.0 }, border))
                    .rounding(Rounding::same(14.0))
                    .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (av_rect, _) =
                                ui.allocate_exact_size(egui::vec2(42.0, 42.0), Sense::hover());
                            dibujar_avatar_perfil(
                                ui.painter(),
                                av_rect.center(),
                                20.0,
                                p.avatar_color_idx,
                                &p.nombre,
                                tex_p.as_ref(),
                                pal.es_claro,
                            );

                            ui.add_space(8.0);
                            ui.vertical(|ui| {
                                ui.label(rich_bold(&p.nombre, pal.fs(16.0), pal.text_primary));
                                ui.label(rich_reg(
                                    format!(
                                        "{} · {} días · {} ejerc.",
                                        p.objetivo.nombre(),
                                        p.dias_activos(),
                                        p.ejercicios_activos()
                                    ),
                                    pal.fs(12.0),
                                    pal.text_secondary,
                                ));
                            });

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if es_activo {
                                        let (cr, _) = ui.allocate_exact_size(
                                            egui::vec2(24.0, 24.0),
                                            Sense::hover(),
                                        );
                                        ui.painter().circle_filled(cr.center(), 12.0, pal.accent);
                                        dibujar_icono(
                                            ui.painter(),
                                            cr.center(),
                                            13.0,
                                            Icono::Check,
                                            pal.on_accent,
                                        );
                                    }
                                },
                            );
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

        glass_card_hero(ui, pal, 20.0, egui::vec2(16.0, 14.0), |ui| {
            ui.label(rich_bold(
                format!("SESIÓN DE HOY · {}", DIAS_LARGO[hoy].to_uppercase()),
                pal.fs(11.0),
                pal.accent,
            ));
            ui.add_space(4.0);
            if let Some(pd) = &rutina_hoy {
                let titulo = if pd.activo {
                    pd.nombre_rutina.as_str()
                } else {
                    "Día de recuperación"
                };
                ui.label(rich_bold(titulo, pal.fs(20.0), pal.text_primary));
                let sub = if pd.activo {
                    format!(
                        "{} ejercicios asignados · ~{} min estimados",
                        pd.ejercicio_ids.len(),
                        pd.ejercicio_ids.len() * 6
                    )
                } else {
                    "Disponible entrenamiento libre desde el panel".into()
                };
                ui.label(rich_reg(sub, pal.fs(12.0), pal.text_secondary));
            }
        });

        ui.add_space(16.0);

        let w = ui.available_width();
        if boton_cristal(ui, pal, "Entrar al panel", 48.0, w, true).clicked() {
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
        ui.add_space(8.0);
        glass_card(ui, pal, 16.0, egui::vec2(12.0, 12.0), |ui| {
            ui.label(rich_bold("Nuevo perfil", pal.fs(14.0), pal.accent));
            ui.add_space(6.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.nuevo_nombre_persona)
                    .font(font_reg(pal.fs(14.0)))
                    .hint_text("Nombre (ej. Sofía, Alex...)")
                    .desired_width(ui.available_width())
                    .margin(egui::Margin::symmetric(10.0, 8.0)),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for chip in ["Evan", "Sofía", "Alex", "Invitado"] {
                    let bw = ancho_chip(ui, pal, chip, 68.0);
                    if boton_cristal(ui, pal, chip, 28.0, bw, false).clicked() {
                        self.nuevo_nombre_persona = chip.into();
                    }
                }
            });

            ui.add_space(8.0);
            ui.label(rich_bold("COLOR DE AVATAR", pal.fs(11.0), pal.text_muted));
            ui.add_space(4.0);
            Self::render_selector_colores_avatar(ui, pal, &mut self.nuevo_avatar_color);

            ui.add_space(8.0);
            ui.label(rich_bold("OBJETIVO", pal.fs(11.0), pal.text_muted));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for obj in ObjetivoPersona::todos() {
                    let bw = ancho_chip(ui, pal, obj.nombre(), 76.0);
                    if boton_cristal(
                        ui,
                        pal,
                        obj.nombre(),
                        30.0,
                        bw,
                        self.nuevo_objetivo == obj,
                    )
                    .clicked()
                    {
                        self.nuevo_objetivo = obj;
                    }
                }
            });

            ui.add_space(6.0);
            ui.label(rich_bold("NIVEL", pal.fs(11.0), pal.text_muted));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for nv in NivelPersona::todos() {
                    let bw = ancho_chip(ui, pal, nv.nombre(), 84.0);
                    if boton_cristal(ui, pal, nv.nombre(), 30.0, bw, self.nuevo_nivel == nv)
                        .clicked()
                    {
                        self.nuevo_nivel = nv;
                    }
                }
            });

            ui.add_space(10.0);
            let half = (ui.available_width() - 8.0) * 0.5;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if boton_cristal(ui, pal, "Cancelar", 36.0, half, false).clicked() {
                    self.modal_nueva_persona = false;
                }
                if boton_cristal(ui, pal, "Guardar perfil", 36.0, half, true).clicked() {
                    let nombre = self.nuevo_nombre_persona.trim();
                    if !nombre.is_empty() {
                        let id = self.data.siguiente_perfil_id;
                        self.data.siguiente_perfil_id += 1;
                        let p = data::crear_perfil_nuevo(
                            id,
                            nombre.to_string(),
                            self.nuevo_objetivo,
                            self.nuevo_nivel,
                            self.nuevo_avatar_color,
                            &self.data.catalogo,
                            self.data.ajustes.descanso_default_secs,
                        );
                        self.data.perfiles.push(p);
                        self.data.perfil_activo_id = id;
                        self.modal_nueva_persona = false;
                        self.nuevo_nombre_persona.clear();
                        self.marcar_sucio();
                        self.notificar("Perfil creado");
                    }
                }
            });
        });
    }

    fn vista_inicio(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let hoy = self.hoy_idx();
        let saludo = storage::saludo_por_hora(self.data.ajustes.zona_horaria_horas);
        let perfil = self.perfil_activo().clone();
        let tex_activo = self.textura_avatar(perfil.id);
        let dias_activos = perfil.dias_activos();
        let ejs_activos = perfil.ejercicios_activos();
        let total_sesiones = perfil.historial.len();
        let total_series = perfil.total_series_historial();
        let total_mins = perfil.total_minutos_historial();
        let plan_hoy = perfil.plan_semanal.iter().find(|p| p.dia_idx == hoy).cloned();

        let mut go_bienvenida = false;
        let mut go_avatar = false;
        let mut go_entreno: Option<Option<usize>> = None;
        let mut tap_dia: Option<usize> = None;

        ui.horizontal(|ui| {
            let (av, av_resp) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), Sense::click());
            dibujar_avatar_perfil(
                ui.painter(),
                av.center(),
                22.0,
                perfil.avatar_color_idx,
                &perfil.nombre,
                tex_activo.as_ref(),
                pal.es_claro,
            );
            if av_resp.clicked() {
                go_avatar = true;
            }
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(rich_med(
                    format!("{saludo},"),
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
                ui.label(rich_bold(&perfil.nombre, pal.fs(24.0), pal.text_primary));
                ui.label(rich_reg(
                    format!(
                        "{} · {} · {}",
                        DIAS_LARGO[hoy],
                        perfil.objetivo.nombre(),
                        perfil.nivel.nombre()
                    ),
                    pal.fs(11.0),
                    pal.text_muted,
                ));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let bw = ancho_chip(ui, pal, "Perfiles", 78.0);
                if boton_cristal(ui, pal, "Perfiles", 32.0, bw, false).clicked() {
                    go_bienvenida = true;
                }
            });
        });

        ui.add_space(14.0);

        glass_card_hero(ui, pal, 20.0, egui::vec2(16.0, 16.0), |ui| {
            let activo_hoy = plan_hoy.as_ref().map(|p| p.activo).unwrap_or(false);
            badge_pill(
                ui,
                pal,
                if activo_hoy { "DÍA ACTIVO" } else { "DESCANSO" },
                if activo_hoy { pal.accent } else { pal.text_secondary },
                pal.accent_glow,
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
            ui.label(rich_bold(titulo, pal.fs(24.0), pal.text_primary));
            let cant_ej = plan_hoy.as_ref().map(|p| p.ejercicio_ids.len()).unwrap_or(0);
            ui.label(rich_reg(
                if cant_ej > 0 {
                    format!("{cant_ej} ejercicios asignados · ~{} min", cant_ej * 6)
                } else {
                    "Configura tus días o inicia una sesión libre".into()
                },
                pal.fs(12.0),
                pal.text_secondary,
            ));
            ui.add_space(14.0);
            let w = ui.available_width();
            if boton_cristal(ui, pal, "Iniciar entrenamiento", 46.0, w, true).clicked() {
                go_entreno = Some(if cant_ej > 0 { Some(hoy) } else { None });
            }
        });

        ui.add_space(10.0);

        let gap = 10.0;
        let card_w = (ui.available_width() - gap) * 0.5;
        for fila in [
            [
                (format!("{dias_activos}/7"), "DÍAS / SEMANA", pal.accent),
                (format!("{ejs_activos}"), "EJERC. ACTIVOS", pal.accent_soft),
            ],
            [
                (format!("{total_sesiones}"), "SESIONES", pal.success),
                (format!("{total_series}"), "SERIES TOTALES", pal.warning),
            ],
        ] {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (val, lbl, col) in fila {
                    ui.allocate_ui_with_layout(
                        egui::vec2(card_w, 72.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.set_width(card_w);
                            glass_card(ui, pal, 16.0, egui::vec2(14.0, 12.0), |ui| {
                                ui.label(rich_bold(val, pal.fs(24.0), col));
                                ui.add_space(2.0);
                                ui.label(rich_med(lbl, pal.fs(11.0), pal.text_muted));
                            });
                        },
                    );
                }
            });
            ui.add_space(gap);
        }

        glass_card(ui, pal, 20.0, egui::vec2(14.0, 14.0), |ui| {
            ui.horizontal(|ui| {
                ui.label(rich_bold("PLAN SEMANAL", pal.fs(11.0), pal.text_muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(rich_reg("Toca un día para editar", pal.fs(11.0), pal.text_muted));
                });
            });
            ui.add_space(10.0);
            let w = ui.available_width();
            let pw = ((w - 5.0 * 6.0) / 7.0).max(24.0);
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
                        pal.accent_glow
                    } else if activo {
                        pal.glass_fill_elevated
                    } else {
                        pal.glass_surface_subtle
                    };
                    let stroke = if es_hoy {
                        Stroke::new(1.3, pal.accent)
                    } else {
                        Stroke::new(1.0, pal.glass_rim_side)
                    };
                    ui.painter().rect_filled(r, Rounding::same(12.0), fill);
                    ui.painter().rect_stroke(r, Rounding::same(12.0), stroke);
                    ui.painter().text(
                        snap_pos(ui.painter(), egui::pos2(r.center().x, r.top() + 20.0)),
                        egui::Align2::CENTER_CENTER,
                        DIAS_CORTO[d],
                        font_bold(pal.fs(14.0)),
                        if activo || es_hoy {
                            pal.text_primary
                        } else {
                            pal.text_muted
                        },
                    );
                    let dot_col = if activo {
                        pal.accent
                    } else {
                        Color32::from_rgba_unmultiplied(128, 140, 160, 72)
                    };
                    ui.painter()
                        .circle_filled(egui::pos2(r.center().x, r.bottom() - 14.0), 3.3, dot_col);
                    if resp.clicked() {
                        tap_dia = Some(d);
                    }
                }
            });
        });

        ui.add_space(10.0);

        glass_card(ui, pal, 20.0, egui::vec2(16.0, 14.0), |ui| {
            ui.horizontal(|ui| {
                ui.label(rich_bold("HISTORIAL RECIENTE", pal.fs(11.0), pal.text_muted));
                if total_mins > 0 {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(rich_med(
                            format!("{total_mins} min acumulados"),
                            pal.fs(11.0),
                            pal.accent,
                        ));
                    });
                }
            });
            ui.add_space(8.0);
            if perfil.historial.is_empty() {
                ui.label(rich_reg(
                    "Aún no registras sesiones. Termina tu primer entrenamiento para verlo aquí.",
                    pal.fs(12.0),
                    pal.text_muted,
                ));
            } else {
                for (ri, reg) in perfil.historial.iter().take(4).enumerate() {
                    if ri > 0 {
                        let y = ui.cursor().top();
                        let x0 = ui.available_rect_before_wrap().left();
                        let x1 = ui.available_rect_before_wrap().right();
                        ui.painter().line_segment(
                            [egui::pos2(x0, y), egui::pos2(x1, y)],
                            Stroke::new(0.8, pal.glass_rim_bottom),
                        );
                        ui.add_space(6.0);
                    }
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(rich_bold(
                                format!("{} · {}", reg.dia_nombre, reg.rutina),
                                pal.fs(14.0),
                                pal.text_primary,
                            ));
                            ui.label(rich_reg(
                                format!(
                                    "{} · {} series · {} min",
                                    reg.fecha, reg.series_totales, reg.duracion_mins
                                ),
                                pal.fs(11.0),
                                pal.text_secondary,
                            ));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            badge_pill(
                                ui,
                                pal,
                                &format!("{} ej.", reg.ejercicios_hechos),
                                pal.success,
                                Color32::from_rgba_unmultiplied(
                                    pal.success.r(),
                                    pal.success.g(),
                                    pal.success.b(),
                                    26,
                                ),
                            );
                        });
                    });
                    ui.add_space(5.0);
                }
            }
        });

        if go_bienvenida {
            self.ir_a(Pantalla::Bienvenida);
        }
        if go_avatar {
            self.ir_a(Pantalla::Ajustes);
            self.modal_selector_avatar = true;
            self.escanear_galeria();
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
        ui.label(rich_bold("PLANIFICACIÓN", pal.fs(11.0), pal.text_muted));
        ui.label(rich_bold("Días de entrenamiento", pal.fs(24.0), pal.text_primary));
        ui.label(rich_reg(
            format!("Agenda semanal personalizada de {perfil_nombre}"),
            pal.fs(12.0),
            pal.text_secondary,
        ));
        ui.add_space(12.0);

        glass_card(ui, pal, 18.0, egui::vec2(14.0, 12.0), |ui| {
            ui.label(rich_bold("PLANTILLAS RÁPIDAS", pal.fs(11.0), pal.text_muted));
            ui.add_space(8.0);
            let mut aplicar = None;
            let hw = (ui.available_width() - 8.0) * 0.5;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if boton_cristal(ui, pal, "3 días Full Body", 34.0, hw, false).clicked() {
                    aplicar = Some(0);
                }
                if boton_cristal(ui, pal, "4 días Torso/Pierna", 34.0, hw, false).clicked() {
                    aplicar = Some(1);
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if boton_cristal(ui, pal, "5 días PPL", 34.0, hw, false).clicked() {
                    aplicar = Some(2);
                }
                if boton_cristal(ui, pal, "6 días En casa", 34.0, hw, false).clicked() {
                    aplicar = Some(3);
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
        let pw = ((w - 5.0 * 6.0) / 7.0).max(24.0);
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
                    pal.glass_surface_subtle
                };
                let stroke = Stroke::new(
                    if sel { 1.3 } else { 1.0 },
                    if sel { pal.accent } else { pal.glass_rim_side },
                );
                ui.painter().rect_filled(r, Rounding::same(12.0), fill);
                ui.painter().rect_stroke(r, Rounding::same(12.0), stroke);
                ui.painter().text(
                    snap_pos(ui.painter(), egui::pos2(r.center().x, r.top() + 20.0)),
                    egui::Align2::CENTER_CENTER,
                    DIAS_CORTO[d],
                    font_bold(pal.fs(14.0)),
                    if sel { pal.on_accent } else { pal.text_primary },
                );
                let dot_col = if sel {
                    pal.on_accent
                } else if activo {
                    pal.accent
                } else {
                    pal.text_muted
                };
                ui.painter()
                    .circle_filled(egui::pos2(r.center().x, r.bottom() - 14.0), 3.3, dot_col);
                if resp.clicked() {
                    nuevo_dia = d;
                }
            }
        });
        self.dia_seleccionado = nuevo_dia;

        ui.add_space(12.0);

        let d_cur = self.dia_seleccionado;
        let catalogo_snap: Vec<Ejercicio> = self.data.catalogo.clone();
        let activos_info: Vec<(u32, u32, u32)> = self.data.perfiles[idx]
            .ejercicios
            .iter()
            .filter(|c| c.activo)
            .map(|c| (c.ejercicio_id, c.series, c.valor))
            .collect();

        let mut changed = false;
        let mut ir_a_entrenar = false;

        if let Some(pd) = self.data.perfiles[idx]
            .plan_semanal
            .iter_mut()
            .find(|p| p.dia_idx == d_cur)
        {
            glass_card(ui, pal, 20.0, egui::vec2(16.0, 14.0), |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(rich_bold(DIAS_LARGO[d_cur], pal.fs(20.0), pal.text_primary));
                        ui.label(rich_med(
                            if pd.activo {
                                "Entrenamiento activo"
                            } else {
                                "Día de descanso"
                            },
                            pal.fs(12.0),
                            if pd.activo { pal.accent } else { pal.text_muted },
                        ));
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
                    ui.label(rich_bold("ENFOQUE", pal.fs(11.0), pal.text_muted));
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                        for nombre in [
                            "Full Body",
                            "Torso",
                            "Pierna",
                            "Pecho/Brazos",
                            "Espalda",
                            "Core/Cardio",
                        ] {
                            let sel = pd.nombre_rutina == nombre;
                            let bw = ancho_chip(ui, pal, nombre, 76.0);
                            if boton_cristal(ui, pal, nombre, 30.0, bw, sel).clicked() {
                                pd.nombre_rutina = nombre.into();
                                changed = true;
                            }
                        }
                    });

                    ui.add_space(12.0);
                    ui.label(rich_bold(
                        format!("EJERCICIOS ({})", pd.ejercicio_ids.len()),
                        pal.fs(11.0),
                        pal.text_muted,
                    ));
                    ui.add_space(6.0);

                    for ej in &catalogo_snap {
                        let Some(&(_, series, valor)) =
                            activos_info.iter().find(|(id, _, _)| *id == ej.id)
                        else {
                            continue;
                        };
                        let incluido = pd.ejercicio_ids.contains(&ej.id);
                        let row_col = if incluido {
                            pal.accent_glow
                        } else {
                            pal.glass_surface_subtle
                        };
                        let resp = egui::Frame::none()
                            .fill(row_col)
                            .stroke(Stroke::new(
                                if incluido { 1.2 } else { 1.0 },
                                if incluido {
                                    pal.accent_line
                                } else {
                                    pal.glass_rim_side
                                },
                            ))
                            .rounding(Rounding::same(13.0))
                            .inner_margin(egui::Margin::symmetric(12.0, 9.0))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(rich_bold(
                                            &ej.nombre,
                                            pal.fs(14.0),
                                            pal.text_primary,
                                        ));
                                        let u = if ej.tipo == TipoMedida::Repeticiones {
                                            "reps"
                                        } else {
                                            "seg"
                                        };
                                        ui.label(rich_reg(
                                            format!(
                                                "{} · {series}x{valor} {u}",
                                                ej.categoria.nombre()
                                            ),
                                            pal.fs(11.0),
                                            pal.text_secondary,
                                        ));
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let (cr, _) = ui.allocate_exact_size(
                                                egui::vec2(22.0, 22.0),
                                                Sense::hover(),
                                            );
                                            if incluido {
                                                ui.painter()
                                                    .circle_filled(cr.center(), 11.0, pal.accent);
                                                dibujar_icono(
                                                    ui.painter(),
                                                    cr.center(),
                                                    13.0,
                                                    Icono::Check,
                                                    pal.on_accent,
                                                );
                                            } else {
                                                ui.painter().circle_stroke(
                                                    cr.center(),
                                                    10.0,
                                                    Stroke::new(1.1, pal.text_muted),
                                                );
                                            }
                                        },
                                    );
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
                    ui.label(rich_reg(
                        "Activa el interruptor superior para asignar una rutina a este día.",
                        pal.fs(12.0),
                        pal.text_muted,
                    ));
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
        let total_act = self.perfil_activo().ejercicios_activos();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(rich_bold("CATÁLOGO", pal.fs(11.0), pal.text_muted));
                ui.label(rich_bold("Ejercicios", pal.fs(24.0), pal.text_primary));
                ui.label(rich_reg(
                    format!("{total_act} activos para {p_nombre}"),
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let bw = ancho_chip(ui, pal, "+ Crear", 84.0);
                if boton_cristal(ui, pal, "+ Crear", 34.0, bw, true).clicked() {
                    self.modal_nuevo_ejercicio = !self.modal_nuevo_ejercicio;
                    self.nuevo_ej_nombre.clear();
                }
            });
        });

        ui.add_space(10.0);

        if self.modal_nuevo_ejercicio {
            glass_card(ui, pal, 18.0, egui::vec2(14.0, 12.0), |ui| {
                ui.label(rich_bold("Nuevo ejercicio propio", pal.fs(14.0), pal.accent));
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.nuevo_ej_nombre)
                        .font(font_reg(pal.fs(14.0)))
                        .hint_text("Nombre (ej. Prensa, Remo barra...)")
                        .desired_width(ui.available_width())
                        .margin(egui::Margin::symmetric(10.0, 8.0)),
                );

                ui.add_space(8.0);
                ui.label(rich_bold("CATEGORÍA", pal.fs(11.0), pal.text_muted));
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                    for cat in CategoriaEjercicio::todos() {
                        let bw = ancho_chip(ui, pal, cat.nombre(), 68.0);
                        if boton_cristal(
                            ui,
                            pal,
                            cat.nombre(),
                            28.0,
                            bw,
                            self.nuevo_ej_cat == cat,
                        )
                        .clicked()
                        {
                            self.nuevo_ej_cat = cat;
                        }
                    }
                });
                ui.add_space(6.0);
                ui.label(rich_bold("MEDICIÓN", pal.fs(11.0), pal.text_muted));
                ui.add_space(4.0);
                let hw = (ui.available_width() - 8.0) * 0.5;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if boton_cristal(
                        ui,
                        pal,
                        "Repeticiones",
                        32.0,
                        hw,
                        self.nuevo_ej_tipo == TipoMedida::Repeticiones,
                    )
                    .clicked()
                    {
                        self.nuevo_ej_tipo = TipoMedida::Repeticiones;
                    }
                    if boton_cristal(
                        ui,
                        pal,
                        "Tiempo (seg)",
                        32.0,
                        hw,
                        self.nuevo_ej_tipo == TipoMedida::TiempoSegs,
                    )
                    .clicked()
                    {
                        self.nuevo_ej_tipo = TipoMedida::TiempoSegs;
                    }
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if boton_cristal(ui, pal, "Cancelar", 36.0, hw, false).clicked() {
                        self.modal_nuevo_ejercicio = false;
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
                                    valor: if self.nuevo_ej_tipo == TipoMedida::Repeticiones {
                                        12
                                    } else {
                                        45
                                    },
                                    descanso_secs: desc_def,
                                });
                            }
                            self.modal_nuevo_ejercicio = false;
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
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            let bw_all = ancho_chip(ui, pal, "Todos", 64.0);
            if boton_cristal(ui, pal, "Todos", 29.0, bw_all, self.filtro_cat.is_none()).clicked() {
                self.filtro_cat = None;
            }
            for cat in CategoriaEjercicio::todos() {
                let bw = ancho_chip(ui, pal, cat.nombre(), 68.0);
                if boton_cristal(ui, pal, cat.nombre(), 29.0, bw, self.filtro_cat == Some(cat))
                    .clicked()
                {
                    self.filtro_cat = Some(cat);
                }
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(rich_med(
                "Mostrar solo mis activos",
                pal.fs(12.0),
                pal.text_secondary,
            ));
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
                ui.ctx()
                    .animate_bool_with_time(egui::Id::new(("ej_acc", ej.id)), expandido, 0.20)
            } else if expandido {
                1.0
            } else {
                0.0
            };

            glass_card(ui, pal, 16.0, egui::vec2(14.0, 11.0), |ui| {
                ui.horizontal(|ui| {
                    let text_area = ui.vertical(|ui| {
                        ui.label(rich_bold(&ej.nombre, pal.fs(14.0), pal.text_primary));
                        let unidad = match ej.tipo {
                            TipoMedida::Repeticiones => "reps",
                            TipoMedida::TiempoSegs => "seg",
                        };
                        ui.label(rich_reg(
                            format!(
                                "{} · {}x{} {} · desc {}s",
                                ej.categoria.nombre(),
                                cfg.series,
                                cfg.valor,
                                unidad,
                                cfg.descanso_secs
                            ),
                            pal.fs(11.0),
                            pal.text_secondary,
                        ));
                    });
                    let click_info = ui.interact(
                        text_area.response.rect,
                        ui.id().with(("exp", ej.id)),
                        Sense::click(),
                    );
                    if click_info.clicked() {
                        self.ej_expandido = if expandido { None } else { Some(ej.id) };
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if switch_cristal(ui, pal, &mut cfg.activo, anim).changed() {
                            changed = true;
                        }
                        let (ch_rect, ch_resp) =
                            ui.allocate_exact_size(egui::vec2(22.0, 22.0), Sense::click());
                        dibujar_icono(
                            ui.painter(),
                            ch_rect.center(),
                            13.0,
                            Icono::ChevronDown,
                            if expandido {
                                pal.accent
                            } else {
                                pal.text_muted
                            },
                        );
                        if ch_resp.clicked() {
                            self.ej_expandido = if expandido { None } else { Some(ej.id) };
                        }
                    });
                });

                if exp_t > 0.05 {
                    ui.add_space(6.0 * exp_t);
                    let r_div = ui.available_rect_before_wrap();
                    let mid_x = r_div.center().x;
                    let half_w = (r_div.width() * 0.5) * exp_t;
                    ui.painter().line_segment(
                        [
                            egui::pos2(mid_x - half_w, r_div.top()),
                            egui::pos2(mid_x + half_w, r_div.top()),
                        ],
                        Stroke::new(0.8, pal.accent_line),
                    );
                    ui.add_space(6.0 * exp_t);

                    if exp_t > 0.35 {
                        ui.label(rich_reg(&ej.descripcion, pal.fs(12.0), pal.text_muted));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(rich_med("Series:", pal.fs(12.0), pal.text_secondary));
                            if boton_cristal(ui, pal, "-", 28.0, 36.0, false).clicked()
                                && cfg.series > 1
                            {
                                cfg.series -= 1;
                                changed = true;
                            }
                            ui.label(rich_bold(
                                format!("{}", cfg.series),
                                pal.fs(14.0),
                                pal.text_primary,
                            ));
                            if boton_cristal(ui, pal, "+", 28.0, 36.0, false).clicked()
                                && cfg.series < 20
                            {
                                cfg.series += 1;
                                changed = true;
                            }
                        });
                        ui.add_space(5.0);
                        ui.horizontal(|ui| {
                            let lbl = if ej.tipo == TipoMedida::Repeticiones {
                                "Reps:"
                            } else {
                                "Segs:"
                            };
                            let step = if ej.tipo == TipoMedida::Repeticiones {
                                1
                            } else {
                                5
                            };
                            ui.label(rich_med(lbl, pal.fs(12.0), pal.text_secondary));
                            if boton_cristal(ui, pal, "-", 28.0, 36.0, false).clicked()
                                && cfg.valor > step
                            {
                                cfg.valor -= step;
                                changed = true;
                            }
                            ui.label(rich_bold(
                                format!("{}", cfg.valor),
                                pal.fs(14.0),
                                pal.text_primary,
                            ));
                            if boton_cristal(ui, pal, "+", 28.0, 36.0, false).clicked()
                                && cfg.valor < 600
                            {
                                cfg.valor += step;
                                changed = true;
                            }
                        });
                        ui.add_space(5.0);
                        ui.horizontal(|ui| {
                            ui.label(rich_med("Descanso:", pal.fs(12.0), pal.text_secondary));
                            if boton_cristal(ui, pal, "-", 28.0, 36.0, false).clicked()
                                && cfg.descanso_secs > 15
                            {
                                cfg.descanso_secs -= 5;
                                changed = true;
                            }
                            ui.label(rich_bold(
                                format!("{}s", cfg.descanso_secs),
                                pal.fs(14.0),
                                pal.text_primary,
                            ));
                            if boton_cristal(ui, pal, "+", 28.0, 36.0, false).clicked()
                                && cfg.descanso_secs < 300
                            {
                                cfg.descanso_secs += 5;
                                changed = true;
                            }
                        });
                        if ej.personalizado {
                            ui.add_space(8.0);
                            let conf = self.confirmar_borrar_ej == Some(ej.id);
                            let txt = if conf {
                                "Confirmar eliminar"
                            } else {
                                "Eliminar ejercicio"
                            };
                            let bw = ancho_chip(ui, pal, txt, 148.0);
                            if boton_peligro(ui, pal, txt, 32.0, bw, conf).clicked() {
                                if conf {
                                    borrar_custom_id = Some(ej.id);
                                    self.confirmar_borrar_ej = None;
                                } else {
                                    self.confirmar_borrar_ej = Some(ej.id);
                                }
                            }
                        }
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
            self.ej_expandido = None;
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
            ui.spacing_mut().item_spacing.x = 8.0;
            let hoy_sel = self.modo_entreno_dia == Some(hoy);
            let libre_sel = self.modo_entreno_dia.is_none();
            let hw = (ui.available_width() - 8.0) * 0.5;
            if boton_cristal(ui, pal, "Rutina de hoy", 36.0, hw, hoy_sel).clicked() {
                self.modo_entreno_dia = Some(hoy);
                self.entreno_ej_idx = 0;
                self.series_hechas_ej = 0;
                self.preparar_tiempo_ejercicio_actual();
            }
            if boton_cristal(ui, pal, "Todos mis activos", 36.0, hw, libre_sel).clicked() {
                self.modo_entreno_dia = None;
                self.entreno_ej_idx = 0;
                self.series_hechas_ej = 0;
                self.preparar_tiempo_ejercicio_actual();
            }
        });

        ui.add_space(12.0);

        if cola.is_empty() {
            glass_card(ui, pal, 20.0, egui::vec2(18.0, 24.0), |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(rich_bold("Sin ejercicios activos", pal.fs(16.0), pal.text_primary));
                    ui.add_space(6.0);
                    ui.label(rich_reg(
                        "Activa ejercicios en la pestaña Días o Ejercicios.",
                        pal.fs(12.0),
                        pal.text_secondary,
                    ));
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
                let u = if ej.tipo == TipoMedida::Repeticiones {
                    "reps"
                } else {
                    "seg"
                };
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

        glass_card_hero(ui, pal, 22.0, egui::vec2(16.0, 18.0), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(rich_bold(ej_nombre, pal.fs(20.0), pal.text_primary));
                ui.add_space(2.0);
                ui.label(rich_med(ej_meta_txt, pal.fs(12.0), pal.text_secondary));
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

                let size_ring = ui.available_width().min(220.0);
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
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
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
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let lbl = if self.corriendo { "Pausar" } else { "Iniciar" };
                    if boton_cristal(ui, pal, lbl, 46.0, w_main, true).clicked() {
                        if self.restante.is_zero() {
                            self.restante = self.duracion_actual;
                        }
                        self.corriendo = !self.corriendo;
                        self.ultimo_tick = if self.corriendo {
                            Some(Instant::now())
                        } else {
                            None
                        };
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
                    ui.spacing_mut().item_spacing.x = 8.0;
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

        let mut jump_to: Option<usize> = None;
        let mut do_finish = false;

        glass_card(ui, pal, 20.0, egui::vec2(14.0, 12.0), |ui| {
            let ratio_target = self.ejercicios_completados.len() as f32 / cola.len().max(1) as f32;
            let ratio_anim = if anim {
                ui.ctx()
                    .animate_value_with_time(egui::Id::new("cola_prog"), ratio_target, 0.28)
            } else {
                ratio_target
            };

            ui.horizontal(|ui| {
                ui.label(rich_bold(
                    format!("SESIÓN ({}/{})", self.ejercicios_completados.len(), cola.len()),
                    pal.fs(11.0),
                    pal.text_muted,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(rich_med(
                        format!("{} series", self.series_totales_sesion),
                        pal.fs(11.0),
                        pal.accent,
                    ));
                });
            });
            ui.add_space(6.0);
            let (bar_rect, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), Sense::hover());
            ui.painter()
                .rect_filled(bar_rect, Rounding::same(3.0), pal.glass_surface_subtle);
            let fill_w = (bar_rect.width() * ratio_anim.clamp(0.0, 1.0)).max(0.0);
            if fill_w > 1.0 {
                let fill_r = egui::Rect::from_min_size(
                    bar_rect.left_top(),
                    egui::vec2(fill_w, bar_rect.height()),
                );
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
                    pal.glass_surface_subtle
                };
                let resp = egui::Frame::none()
                    .fill(fill)
                    .stroke(Stroke::new(
                        if actual { 1.2 } else { 1.0 },
                        if actual {
                            pal.accent_line
                        } else {
                            pal.glass_rim_side
                        },
                    ))
                    .rounding(Rounding::same(12.0))
                    .inner_margin(egui::Margin::symmetric(11.0, 8.0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(rich_bold(
                                format!("{}. {}", i + 1, nombre),
                                pal.fs(14.0),
                                pal.text_primary,
                            ));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if hecho {
                                        badge_pill(
                                            ui,
                                            pal,
                                            "Hecho",
                                            pal.success,
                                            Color32::from_rgba_unmultiplied(
                                                pal.success.r(),
                                                pal.success.g(),
                                                pal.success.b(),
                                                26,
                                            ),
                                        );
                                    } else if actual {
                                        badge_pill(
                                            ui,
                                            pal,
                                            "Actual",
                                            pal.accent,
                                            pal.accent_glow,
                                        );
                                    }
                                },
                            );
                        });
                    })
                    .response
                    .interact(Sense::click());
                if resp.clicked() {
                    jump_to = Some(i);
                }
                ui.add_space(5.0);
            }
            ui.add_space(6.0);
            let wf = ui.available_width();
            if boton_cristal(ui, pal, "Finalizar y guardar sesión", 44.0, wf, true).clicked() {
                do_finish = true;
            }
        });

        if let Some(i) = jump_to {
            self.entreno_ej_idx = i;
            self.series_hechas_ej = 0;
            self.preparar_tiempo_ejercicio_actual();
        }
        if do_finish {
            self.finalizar_sesion();
        }
    }

    fn vista_ajustes(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let anim = self.data.ajustes.animaciones_fluidas;
        let logo_tex = self.logo_tex.clone();
        let estado_txt = self.estado_guardado.clone();

        ui.label(rich_bold("PREFERENCIAS", pal.fs(11.0), pal.text_muted));
        ui.label(rich_bold("Ajustes y temas", pal.fs(24.0), pal.text_primary));
        ui.label(rich_reg(
            "Personaliza apariencia, imagen de perfil y colores",
            pal.fs(12.0),
            pal.text_secondary,
        ));
        ui.add_space(12.0);

        let idx = self.data.perfil_activo_idx();
        let perfil_id = self.data.perfiles[idx].id;
        let perfil_nombre = self.data.perfiles[idx].nombre.clone();
        let perfil_color = self.data.perfiles[idx].avatar_color_idx;
        let perfil_objetivo = self.data.perfiles[idx].objetivo;
        let perfil_nivel = self.data.perfiles[idx].nivel;
        let tiene_varios = self.data.perfiles.len() > 1;
        let tex_activo = self.textura_avatar(perfil_id);

        let mut changed = false;
        let mut abrir_avatar = false;

        glass_card(ui, pal, 20.0, egui::vec2(16.0, 14.0), |ui| {
            ui.label(rich_bold("PERSONA ACTIVA", pal.fs(11.0), pal.text_muted));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let (av_rect, av_resp) = ui.allocate_exact_size(egui::vec2(52.0, 52.0), Sense::click());
                dibujar_avatar_perfil(
                    ui.painter(),
                    av_rect.center(),
                    24.0,
                    perfil_color,
                    &perfil_nombre,
                    tex_activo.as_ref(),
                    pal.es_claro,
                );
                if av_resp.clicked() {
                    abrir_avatar = true;
                }
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(rich_bold(&perfil_nombre, pal.fs(20.0), pal.text_primary));
                    ui.label(rich_reg(
                        format!("{} · {}", perfil_objetivo.nombre(), perfil_nivel.nombre()),
                        pal.fs(12.0),
                        pal.text_secondary,
                    ));
                });
            });

            ui.add_space(10.0);
            let hw = (ui.available_width() - 8.0) * 0.5;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if boton_cristal(ui, pal, "Cambiar foto", 34.0, hw, false).clicked() {
                    abrir_avatar = true;
                }
                if boton_cristal(ui, pal, "Renombrar", 34.0, hw, false).clicked() {
                    self.modal_editar_nombre = !self.modal_editar_nombre;
                    self.edit_nombre_persona = perfil_nombre.clone();
                }
            });

            if self.modal_selector_avatar {
                self.render_selector_avatar(ui, pal, perfil_id);
            }

            if self.modal_editar_nombre {
                ui.add_space(8.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.edit_nombre_persona)
                        .font(font_reg(pal.fs(14.0)))
                        .desired_width(ui.available_width())
                        .margin(egui::Margin::symmetric(10.0, 8.0)),
                );
                ui.add_space(6.0);
                if boton_cristal(ui, pal, "Aplicar nombre", 34.0, ui.available_width(), true)
                    .clicked()
                {
                    let limpio = self.edit_nombre_persona.trim();
                    if !limpio.is_empty() {
                        self.data.perfiles[idx].nombre = limpio.into();
                        self.modal_editar_nombre = false;
                        changed = true;
                        self.notificar("Nombre actualizado");
                    }
                }
            }

            ui.add_space(10.0);
            ui.label(rich_bold("OBJETIVO", pal.fs(11.0), pal.text_muted));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for obj in ObjetivoPersona::todos() {
                    let sel = self.data.perfiles[idx].objetivo == obj;
                    let bw = ancho_chip(ui, pal, obj.nombre(), 76.0);
                    if boton_cristal(ui, pal, obj.nombre(), 30.0, bw, sel).clicked() {
                        self.data.perfiles[idx].objetivo = obj;
                        changed = true;
                    }
                }
            });

            ui.add_space(8.0);
            ui.label(rich_bold("NIVEL", pal.fs(11.0), pal.text_muted));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for nv in NivelPersona::todos() {
                    let sel = self.data.perfiles[idx].nivel == nv;
                    let bw = ancho_chip(ui, pal, nv.nombre(), 84.0);
                    if boton_cristal(ui, pal, nv.nombre(), 30.0, bw, sel).clicked() {
                        self.data.perfiles[idx].nivel = nv;
                        changed = true;
                    }
                }
            });

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if boton_cristal(ui, pal, "+ Nueva persona", 36.0, if tiene_varios { hw } else { ui.available_width() }, false).clicked() {
                    self.modal_nueva_persona = !self.modal_nueva_persona;
                    self.nuevo_nombre_persona.clear();
                    self.nuevo_avatar_color = self.data.perfiles.len() % 8;
                }
                if tiene_varios {
                    let lbl = if self.confirmar_borrar_perfil {
                        "Confirmar borrar"
                    } else {
                        "Borrar perfil"
                    };
                    if boton_peligro(ui, pal, lbl, 36.0, hw, self.confirmar_borrar_perfil).clicked()
                    {
                        if self.confirmar_borrar_perfil {
                            let del_id = self.data.perfiles[idx].id;
                            self.quitar_foto_perfil(del_id);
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

        if abrir_avatar {
            self.modal_selector_avatar = !self.modal_selector_avatar;
            if self.modal_selector_avatar {
                self.escanear_galeria();
            }
        }

        ui.add_space(12.0);

        glass_card(ui, pal, 20.0, egui::vec2(16.0, 14.0), |ui| {
            ui.label(rich_bold("TEMAS SÓLIDOS (12)", pal.fs(11.0), pal.text_muted));
            ui.add_space(8.0);
            let modos = ModoFondo::todos();
            let gap = 8.0;
            let tw = (ui.available_width() - gap) * 0.5;
            for pair in modos.chunks(2) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for &modo in pair {
                        let sel = self.data.ajustes.modo_fondo == modo;
                        if tarjeta_tema(ui, pal, modo, sel, tw).clicked() {
                            self.data.ajustes.modo_fondo = modo;
                            changed = true;
                        }
                    }
                });
                ui.add_space(gap);
            }

            ui.add_space(6.0);
            ui.label(rich_bold("COLOR DE ACENTO (14)", pal.fs(11.0), pal.text_muted));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for tema in TemaAcento::todos() {
                    let sel = self.data.ajustes.acento == tema;
                    let col = accent_swatch(tema, pal.es_claro);
                    let galley = ui.painter().layout_no_wrap(
                        tema.nombre().to_owned(),
                        font_reg(pal.fs(12.0)),
                        pal.text_primary,
                    );
                    let pill_w = (galley.size().x + 38.0).max(86.0);
                    let (r, resp) = ui.allocate_exact_size(egui::vec2(pill_w, 32.0), Sense::click());
                    let fill = if sel {
                        Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 38)
                    } else {
                        pal.glass_surface_subtle
                    };
                    ui.painter().rect_filled(r, Rounding::same(11.0), fill);
                    ui.painter().rect_stroke(
                        r,
                        Rounding::same(11.0),
                        Stroke::new(
                            if sel { 1.5 } else { 1.0 },
                            if sel { col } else { pal.glass_rim_side },
                        ),
                    );
                    ui.painter()
                        .circle_filled(egui::pos2(r.left() + 14.0, r.center().y), 5.5, col);
                    ui.painter().galley(
                        snap_pos(
                            ui.painter(),
                            egui::pos2(r.left() + 26.0, r.center().y - galley.size().y * 0.5),
                        ),
                        galley,
                        pal.text_primary,
                    );
                    if resp.clicked() {
                        self.data.ajustes.acento = tema;
                        changed = true;
                    }
                }
            });

            ui.add_space(12.0);
            ui.label(rich_med(
                format!(
                    "Contraste de tarjetas: {:.0}%",
                    self.data.ajustes.intensidad_cristal * 100.0
                ),
                pal.fs(12.0),
                pal.text_secondary,
            ));
            if ui
                .add(
                    egui::Slider::new(&mut self.data.ajustes.intensidad_cristal, 0.30..=1.0)
                        .show_value(false),
                )
                .changed()
            {
                changed = true;
            }

            ui.add_space(8.0);
            ui.label(rich_med(
                format!(
                    "Tamaño de fuente Roboto: {:.0}%",
                    self.data.ajustes.escala_texto * 100.0
                ),
                pal.fs(12.0),
                pal.text_secondary,
            ));
            ui.add_space(4.0);
            let third = (ui.available_width() - 12.0) / 3.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (lbl, val) in [("Pequeña", 0.92_f32), ("Normal", 1.00_f32), ("Grande", 1.12_f32)]
                {
                    let sel = (self.data.ajustes.escala_texto - val).abs() < 0.03;
                    if boton_cristal(ui, pal, lbl, 30.0, third, sel).clicked() {
                        self.data.ajustes.escala_texto = val;
                        changed = true;
                    }
                }
            });
            ui.add_space(4.0);
            if ui
                .add(
                    egui::Slider::new(&mut self.data.ajustes.escala_texto, 0.88..=1.22)
                        .show_value(false),
                )
                .changed()
            {
                changed = true;
            }
        });

        ui.add_space(12.0);

        glass_card(ui, pal, 20.0, egui::vec2(16.0, 14.0), |ui| {
            ui.label(rich_bold(
                "ENTRENAMIENTO Y RENDIMIENTO",
                pal.fs(11.0),
                pal.text_muted,
            ));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(rich_med("Animaciones fluidas", pal.fs(12.0), pal.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if switch_cristal(ui, pal, &mut self.data.ajustes.animaciones_fluidas, anim)
                        .changed()
                    {
                        changed = true;
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(rich_med(
                    "Resplandor sutil en el fondo",
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if switch_cristal(ui, pal, &mut self.data.ajustes.fondo_animado, anim)
                        .changed()
                    {
                        changed = true;
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(rich_med(
                    "Auto-iniciar descanso tras serie",
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if switch_cristal(ui, pal, &mut self.data.ajustes.auto_descanso, anim)
                        .changed()
                    {
                        changed = true;
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(rich_med(
                    "Mostrar bienvenida al abrir",
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if switch_cristal(ui, pal, &mut self.data.ajustes.mostrar_bienvenida, anim)
                        .changed()
                    {
                        changed = true;
                    }
                });
            });

            ui.add_space(10.0);
            ui.label(rich_med(
                format!(
                    "Descanso por defecto: {} seg",
                    self.data.ajustes.descanso_default_secs
                ),
                pal.fs(12.0),
                pal.text_secondary,
            ));
            if ui
                .add(egui::Slider::new(
                    &mut self.data.ajustes.descanso_default_secs,
                    15..=180,
                ))
                .changed()
            {
                changed = true;
            }

            ui.add_space(6.0);
            ui.label(rich_med(
                format!("Zona horaria (UTC): {:+}", self.data.ajustes.zona_horaria_horas),
                pal.fs(12.0),
                pal.text_secondary,
            ));
            if ui
                .add(egui::Slider::new(
                    &mut self.data.ajustes.zona_horaria_horas,
                    -12..=14,
                ))
                .changed()
            {
                changed = true;
            }

            ui.add_space(6.0);
            ui.label(rich_med(
                format!("Margen superior (cámara): {:.0}", self.data.ajustes.margen_superior),
                pal.fs(12.0),
                pal.text_secondary,
            ));
            if ui
                .add(egui::Slider::new(
                    &mut self.data.ajustes.margen_superior,
                    0.0..=80.0,
                ))
                .changed()
            {
                changed = true;
            }

            ui.add_space(4.0);
            ui.label(rich_med(
                format!(
                    "Margen inferior (botones/gestos): {:.0}",
                    self.data.ajustes.margen_inferior
                ),
                pal.fs(12.0),
                pal.text_secondary,
            ));
            ui.label(rich_reg(
                "48–60 recomendado si usas navegación de 3 botones",
                pal.fs(11.0),
                pal.text_muted,
            ));
            if ui
                .add(egui::Slider::new(
                    &mut self.data.ajustes.margen_inferior,
                    0.0..=80.0,
                ))
                .changed()
            {
                changed = true;
            }
        });

        ui.add_space(12.0);

        let mut do_save = false;
        let mut do_reset = false;
        let conf_reset = self.confirmar_reset_todo;

        glass_card(ui, pal, 20.0, egui::vec2(16.0, 14.0), |ui| {
            ui.horizontal(|ui| {
                let (lr, _) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), Sense::hover());
                dibujar_logo(ui.painter(), logo_tex.as_ref(), lr.center(), 46.0, pal);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.label(rich_bold("Fitness Glass v3.1.0", pal.fs(16.0), pal.text_primary));
                    ui.label(rich_med(estado_txt, pal.fs(11.0), pal.success));
                    ui.label(rich_reg(
                        "Roboto · Guardado atómico con respaldo (.bak)",
                        pal.fs(11.0),
                        pal.text_muted,
                    ));
                });
            });
            ui.add_space(10.0);
            let hw = (ui.available_width() - 8.0) * 0.5;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if boton_cristal(ui, pal, "Guardar ahora", 38.0, hw, true).clicked() {
                    do_save = true;
                }
                let r_lbl = if conf_reset {
                    "Confirmar reset"
                } else {
                    "Restablecer todo"
                };
                if boton_peligro(ui, pal, r_lbl, 38.0, hw, conf_reset).clicked() {
                    do_reset = true;
                }
            });
        });

        if do_save {
            self.guardar_ahora();
            self.notificar("Cambios guardados");
        }
        if do_reset {
            if self.confirmar_reset_todo {
                self.data = data::datos_iniciales();
                self.avatar_tex.clear();
                self.confirmar_reset_todo = false;
                self.ultimo_estilo_key = None;
                self.guardar_ahora();
                self.notificar("App restablecida");
            } else {
                self.confirmar_reset_todo = true;
            }
        }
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

        let target_idx = items
            .iter()
            .position(|(p, _, _)| *p == self.pantalla)
            .unwrap_or(0) as f32;
        let anim_idx = if self.data.ajustes.animaciones_fluidas {
            ui.ctx()
                .animate_value_with_time(egui::Id::new("dock_pill_pos"), target_idx, 0.22)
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
            let r = Rounding::same(22.0);

            painter.rect_filled(
                rect.translate(egui::vec2(0.0, 2.5)),
                r,
                pal.glass_shadow_soft,
            );
            painter.rect_filled(rect, r, pal.dock_fill);
            painter.rect_stroke(rect, r, Stroke::new(1.0, pal.glass_rim_side));

            let tab_w = bar_w / items.len() as f32;
            let pill_rect = egui::Rect::from_min_size(
                egui::pos2(rect.left() + anim_idx * tab_w + 5.0, rect.top() + 5.0),
                egui::vec2(tab_w - 10.0, 54.0),
            );
            painter.rect_filled(pill_rect, Rounding::same(16.0), pal.accent_glow);
            painter.rect_stroke(
                pill_rect,
                Rounding::same(16.0),
                Stroke::new(1.0, pal.accent_line),
            );

            for (i, (pant, lbl, ic)) in items.iter().enumerate() {
                let tab_rect = egui::Rect::from_min_size(
                    egui::pos2(rect.left() + i as f32 * tab_w, rect.top()),
                    egui::vec2(tab_w, 64.0),
                );
                let resp = ui.interact(tab_rect, ui.id().with(("nav", i)), Sense::click());
                let activo = self.pantalla == *pant;
                let col = if activo {
                    if pal.es_claro {
                        pal.accent
                    } else {
                        pal.accent_soft
                    }
                } else {
                    pal.text_muted
                };
                let lift = if activo { -2.0 } else { 0.0 };
                dibujar_icono(
                    painter,
                    egui::pos2(tab_rect.center().x, tab_rect.center().y - 8.0 + lift),
                    if activo { 22.0 } else { 20.0 },
                    *ic,
                    col,
                );
                painter.text(
                    snap_pos(painter, egui::pos2(tab_rect.center().x, tab_rect.center().y + 15.0)),
                    egui::Align2::CENTER_CENTER,
                    *lbl,
                    if activo {
                        font_bold(pal.fs(11.0))
                    } else {
                        font_reg(pal.fs(11.0))
                    },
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
        ui.add_space(self.data.ajustes.margen_inferior + 8.0);
    }

    fn dibujar_toast_flotante(&self, ctx: &egui::Context, pal: &Palette) {
        let Some((msg, ts)) = &self.aviso else {
            return;
        };
        let age = ts.elapsed().as_secs_f32();
        let fade = if age < 0.20 {
            age / 0.20
        } else if age > 2.50 {
            ((3.0 - age) / 0.50).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if fade <= 0.01 {
            return;
        }
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("toast_overlay"),
        ));
        let screen = ctx.screen_rect();
        let text_col = Color32::from_rgba_unmultiplied(
            pal.text_primary.r(),
            pal.text_primary.g(),
            pal.text_primary.b(),
            (255.0 * fade) as u8,
        );
        let galley = painter.layout_no_wrap(msg.clone(), font_reg(pal.fs(12.0)), text_col);
        let pill_w = (galley.size().x + 34.0).min(screen.width() - 32.0);
        let pill_h = galley.size().y + 18.0;
        let top_y = screen.top() + self.data.ajustes.margen_superior + 6.0 + (1.0 - fade) * -10.0;
        let pill = egui::Rect::from_center_size(
            egui::pos2(screen.center().x, top_y + pill_h * 0.5),
            egui::vec2(pill_w, pill_h),
        );
        let r = Rounding::same(pill_h * 0.5);

        painter.rect_filled(
            pill.translate(egui::vec2(0.0, 3.0)),
            r,
            Color32::from_rgba_unmultiplied(0, 0, 0, (48.0 * fade) as u8),
        );
        let bg = pal.dock_fill;
        painter.rect_filled(
            pill,
            r,
            Color32::from_rgba_unmultiplied(bg.r(), bg.g(), bg.b(), (244.0 * fade) as u8),
        );
        painter.rect_stroke(
            pill,
            r,
            Stroke::new(
                1.1,
                Color32::from_rgba_unmultiplied(
                    pal.accent.r(),
                    pal.accent.g(),
                    pal.accent.b(),
                    (175.0 * fade) as u8,
                ),
            ),
        );
        painter.galley(
            snap_pos(&painter, pill.center() - galley.size() * 0.5),
            galley,
            text_col,
        );
    }
}

impl eframe::App for FitnessGlassApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.actualizar_reloj();
        self.sincronizar_avatares(ctx);
        self.cargar_siguiente_miniatura(ctx);

        if self.sucio {
            self.guardar_ahora();
        }
        if let Some((_, ts)) = &self.aviso {
            if ts.elapsed() > Duration::from_secs(3) {
                self.aviso = None;
            }
        }

        let anim = self.data.ajustes.animaciones_fluidas;
        let anim_fx = anim && self.data.ajustes.fondo_animado;
        let pal = Palette::from_ajustes(&self.data.ajustes);

        let style_key = (
            self.data.ajustes.modo_fondo as u8,
            self.data.ajustes.acento as u8,
            self.data.ajustes.intensidad_cristal.to_bits(),
            self.data.ajustes.escala_texto.to_bits(),
        );
        if self.ultimo_estilo_key != Some(style_key) {
            aplicar_estilo_global(ctx, &pal);
            self.ultimo_estilo_key = Some(style_key);
        }

        let trans_elapsed = self.pantalla_inicio.elapsed().as_secs_f32();
        let trans_p = if anim {
            (trans_elapsed / 0.24).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let trans_ease = 1.0 - (1.0 - trans_p).powi(3);

        if self.corriendo || trans_p < 1.0 || self.aviso.is_some() {
            ctx.request_repaint_after(Duration::from_millis(if anim { 16 } else { 100 }));
        } else if anim_fx {
            ctx.request_repaint_after(Duration::from_millis(50));
        }

        let full_rect = ctx.screen_rect();
        let time = ctx.input(|i| i.time);
        let bg_painter = ctx.layer_painter(egui::LayerId::background());
        dibujar_fondo_solido(&bg_painter, full_rect, time, &pal, anim_fx);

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
                ui.add_space((1.0 - trans_ease) * 10.0);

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

        self.dibujar_toast_flotante(ctx, &pal);

        if anim && trans_p < 1.0 {
            let fg_painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("screen_fade_veil"),
            ));
            let alpha = ((1.0 - trans_ease) * if pal.es_claro { 54.0 } else { 72.0 }) as u8;
            fg_painter.rect_filled(
                full_rect,
                Rounding::same(0.0),
                Color32::from_rgba_unmultiplied(
                    pal.bg_solid.r(),
                    pal.bg_solid.g(),
                    pal.bg_solid.b(),
                    alpha,
                ),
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
        Box::new(move |cc| {
            theme::configurar_fuentes(&cc.egui_ctx);
            let logo_tex = theme::cargar_textura_logo(&cc.egui_ctx);
            Ok(Box::new(FitnessGlassApp::new(data_dir, logo_tex)))
        }),
    );
}
