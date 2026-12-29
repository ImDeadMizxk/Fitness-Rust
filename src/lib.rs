mod data;
mod models;
mod theme;

use eframe::egui::{
    self, Align2, Color32, Margin, Pos2, Rect, Rounding, Sense, Shape, Stroke, TextureHandle, Vec2,
};
use models::{
    AppData, CategoriaEjercicio, ConfigEjercicio, DIAS_CORTO, DIAS_LARGO, Ejercicio, NivelPersona,
    ObjetivoPersona, RegistroSesion, TipoMedida,
};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use theme::{Icono, Palette};

const DATA_FILE: &str = "fitness_glass_data.json";
const DATA_TMP: &str = "fitness_glass_data.json.tmp";
const LEGACY_FILES: [&str; 3] = ["ejercicios_data.json", "fitness_data.json", "datos.json"];
const PICKED_READY: &str = "picked_avatar_ready.jpg";
const PICKED_ERR: &str = "picked_avatar.err";
const CROP_SRC: &str = "avatar_crop_src.jpg";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Inicio,
    Dias,
    Ejercicios,
    Entreno,
    Ajustes,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TecladoTarget {
    PerfilNombre,
    RutinaDia(usize),
    NuevoEjNombre,
    NuevoEjDesc,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EntrenoModo {
    Ejercicio,
    Descanso,
    Completado,
}

struct EntrenoState {
    dia_idx: usize,
    item_idx: usize,
    serie_actual: u32,
    modo: EntrenoModo,
    corriendo: bool,
    restante: f32,
    total_fase: f32,
    inicio_sesion: Option<Instant>,
    ultimo_tick: Option<Instant>,
    series_hechas_total: u32,
    ejercicios_completados: Vec<u32>,
    guardado_registro: bool,
}

impl EntrenoState {
    fn new(dia_idx: usize) -> Self {
        Self {
            dia_idx,
            item_idx: 0,
            serie_actual: 1,
            modo: EntrenoModo::Ejercicio,
            corriendo: false,
            restante: 0.0,
            total_fase: 0.0,
            inicio_sesion: None,
            ultimo_tick: None,
            series_hechas_total: 0,
            ejercicios_completados: Vec::new(),
            guardado_registro: false,
        }
    }
}

struct CropState {
    perfil_id: u32,
    src_path: PathBuf,
    tex: TextureHandle,
    img_w: u32,
    img_h: u32,
    zoom: f32,
    cx: f32,
    cy: f32,
    interactuando: bool,
}

struct SplashState {
    inicio: Instant,
    duracion: f32,
    activo: bool,
}

struct Toast {
    msg: String,
    es_error: bool,
    expira: Instant,
}

struct FitnessApp {
    data: AppData,
    files_dir: PathBuf,
    #[cfg(target_os = "android")]
    android_app: Option<winit::platform::android::activity::AndroidApp>,

    tab: Tab,
    dia_sel_dias: usize,
    dia_sel_entreno: usize,
    entreno: EntrenoState,

    filtro_cat: Option<CategoriaEjercicio>,
    mostrar_form_nuevo_ej: bool,
    nuevo_ej_nombre: String,
    nuevo_ej_desc: String,
    nuevo_ej_cat: CategoriaEjercicio,
    nuevo_ej_tipo: TipoMedida,
    nuevo_ej_dif: usize,

    mostrar_form_nuevo_perfil: bool,
    nuevo_perfil_nombre: String,
    teclado_target: Option<TecladoTarget>,
    confirm_borrar_perfil: bool,
    mostrar_confirm_reset: bool,

    // Fotos y galería
    esperando_galeria_perfil: Option<u32>,
    ultimo_poll_galeria: Instant,
    crop: Option<CropState>,
    avatar_textures: HashMap<u32, (String, TextureHandle)>,
    avatar_rev: u64,
    logo_tex: Option<TextureHandle>,

    // Animación y guardado automático
    splash: SplashState,
    toast: Option<Toast>,
    dirty: bool,
    dirty_since: Option<Instant>,
    ultimo_guardado: Option<Instant>,
    error_guardado: Option<String>,
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let app_for_loop = app.clone();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("Fitness Glass"),
        event_loop_builder: Some(Box::new(move |builder| {
            use winit::platform::android::EventLoopBuilderExtAndroid;
            builder.with_android_app(app_for_loop.clone());
        })),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Fitness Glass",
        options,
        Box::new(move |cc| Ok(Box::new(FitnessApp::new(cc, Some(app))))),
    );
}

#[cfg(target_os = "android")]
fn solicitar_galeria_android(
    app: &winit::platform::android::activity::AndroidApp,
) -> Result<(), String> {
    let vm_ptr = app.vm_as_ptr() as *mut jni::sys::JavaVM;
    let act_ptr = app.activity_as_ptr() as jni::sys::jobject;
    if vm_ptr.is_null() || act_ptr.is_null() {
        return Err("Puente Android no disponible.".into());
    }
    let vm = unsafe { jni::JavaVM::from_raw(vm_ptr) }.map_err(|e| format!("Error JVM: {e}"))?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|e| format!("Error JNI: {e}"))?;
    let activity = unsafe { jni::objects::JObject::from_raw(act_ptr) };
    let call_res = env.call_method(&activity, "solicitarGaleria", "()V", &[]);
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
        return Err("Android no pudo abrir la galería.".into());
    }
    call_res
        .map(|_| ())
        .map_err(|e| format!("No se pudo lanzar la galería: {e}"))
}

fn fecha_desde_dias(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

fn hoy_local(zona_horaria_horas: i32) -> (usize, String) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let local = secs + (zona_horaria_horas as i64) * 3600;
    let days = local.div_euclid(86_400);
    let dia_idx = ((days + 3).rem_euclid(7)) as usize;
    let (y, m, d) = fecha_desde_dias(days);
    (dia_idx, format!("{d:02}/{m:02}/{y}"))
}

fn cargar_datos(files_dir: &Path) -> AppData {
    let main_path = files_dir.join(DATA_FILE);
    if let Ok(txt) = std::fs::read_to_string(&main_path) {
        if let Ok(mut parsed) = serde_json::from_str::<AppData>(&txt) {
            parsed.sanitize();
            return parsed;
        }
    }
    for leg in LEGACY_FILES {
        let p = files_dir.join(leg);
        if let Ok(txt) = std::fs::read_to_string(&p) {
            if let Ok(mut parsed) = serde_json::from_str::<AppData>(&txt) {
                parsed.sanitize();
                return parsed;
            }
        }
    }
    data::datos_iniciales()
}

fn guardar_datos_en(files_dir: &Path, data: &AppData) -> Result<(), String> {
    std::fs::create_dir_all(files_dir).map_err(|e| format!("Carpeta: {e}"))?;
    let json = serde_json::to_string_pretty(data).map_err(|e| format!("JSON: {e}"))?;
    let tmp = files_dir.join(DATA_TMP);
    let dst = files_dir.join(DATA_FILE);
    std::fs::write(&tmp, json.as_bytes()).map_err(|e| format!("Escritura: {e}"))?;
    if std::fs::rename(&tmp, &dst).is_err() {
        std::fs::write(&dst, json.as_bytes()).map_err(|e| format!("Guardado: {e}"))?;
        let _ = std::fs::remove_file(&tmp);
    }
    Ok(())
}

fn formato_mm_ss(segs: f32) -> String {
    let s = segs.max(0.0).ceil() as u32;
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn ancho_pill(ui: &egui::Ui, texto: &str, size: f32, pad_x: f32, min_w: f32) -> f32 {
    let g = ui
        .painter()
        .layout_no_wrap(texto.to_owned(), theme::font_bold(size), Color32::WHITE);
    (g.size().x + pad_x * 2.0).max(min_w)
}

impl FitnessApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        #[cfg(target_os = "android")] android_app: Option<
            winit::platform::android::activity::AndroidApp,
        >,
        #[cfg(not(target_os = "android"))] _android_app: Option<()>,
    ) -> Self {
        theme::configurar_fuentes(&cc.egui_ctx);

        #[cfg(target_os = "android")]
        let files_dir = android_app
            .as_ref()
            .and_then(|a| a.internal_data_path())
            .unwrap_or_else(|| PathBuf::from("/data/data/com.evan.ejercicios/files"));

        #[cfg(not(target_os = "android"))]
        let files_dir = PathBuf::from(".");

        let _ = std::fs::create_dir_all(&files_dir);
        let data = cargar_datos(&files_dir);
        let (hoy_idx, _) = hoy_local(data.ajustes.zona_horaria_horas);
        let logo_tex = theme::cargar_textura_logo(&cc.egui_ctx);
        let mostrar_splash = data.ajustes.mostrar_bienvenida;

        let mut app = Self {
            data,
            files_dir,
            #[cfg(target_os = "android")]
            android_app,
            tab: Tab::Inicio,
            dia_sel_dias: hoy_idx,
            dia_sel_entreno: hoy_idx,
            entreno: EntrenoState::new(hoy_idx),
            filtro_cat: None,
            mostrar_form_nuevo_ej: false,
            nuevo_ej_nombre: String::new(),
            nuevo_ej_desc: String::new(),
            nuevo_ej_cat: CategoriaEjercicio::Pecho,
            nuevo_ej_tipo: TipoMedida::Repeticiones,
            nuevo_ej_dif: 1,
            mostrar_form_nuevo_perfil: false,
            nuevo_perfil_nombre: String::new(),
            teclado_target: None,
            confirm_borrar_perfil: false,
            mostrar_confirm_reset: false,
            esperando_galeria_perfil: None,
            ultimo_poll_galeria: Instant::now(),
            crop: None,
            avatar_textures: HashMap::new(),
            avatar_rev: 1,
            logo_tex,
            splash: SplashState {
                inicio: Instant::now(),
                duracion: 2.6,
                activo: mostrar_splash,
            },
            toast: None,
            dirty: false,
            dirty_since: None,
            ultimo_guardado: Some(Instant::now()),
            error_guardado: None,
        };
        app.preparar_ejercicio_entreno();
        app
    }

    fn mostrar_toast(&mut self, msg: impl Into<String>, es_error: bool) {
        self.toast = Some(Toast {
            msg: msg.into(),
            es_error,
            expira: Instant::now() + Duration::from_secs(if es_error { 4 } else { 2 }),
        });
    }

    fn marcar_cambios(&mut self, inmediato: bool) {
        self.dirty = true;
        if self.dirty_since.is_none() {
            self.dirty_since = Some(Instant::now());
        }
        if inmediato {
            self.guardar_ahora_interno();
        }
    }

    fn guardar_ahora_interno(&mut self) {
        match guardar_datos_en(&self.files_dir, &self.data) {
            Ok(()) => {
                self.dirty = false;
                self.dirty_since = None;
                self.ultimo_guardado = Some(Instant::now());
                self.error_guardado = None;
            }
            Err(e) => {
                self.error_guardado = Some(e.clone());
                self.mostrar_toast(format!("Error guardando: {e}"), true);
            }
        }
    }

    fn procesar_autoguardado(&mut self, ctx: &egui::Context) {
        if self.dirty {
            if let Some(t0) = self.dirty_since {
                let transcurrido = t0.elapsed();
                if transcurrido >= Duration::from_millis(260) {
                    self.guardar_ahora_interno();
                } else {
                    ctx.request_repaint_after(Duration::from_millis(120));
                }
            }
        }
    }

    fn abrir_galeria_perfil(&mut self, perfil_id: u32) {
        let _ = std::fs::remove_file(self.files_dir.join(PICKED_ERR));
        let _ = std::fs::remove_file(self.files_dir.join(PICKED_READY));
        self.esperando_galeria_perfil = Some(perfil_id);

        #[cfg(target_os = "android")]
        {
            if let Some(ref a) = self.android_app {
                if let Err(e) = solicitar_galeria_android(a) {
                    self.esperando_galeria_perfil = None;
                    self.mostrar_toast(e, true);
                }
            } else {
                self.esperando_galeria_perfil = None;
                self.mostrar_toast("Actividad Android no iniciada.", true);
            }
        }
        #[cfg(not(target_os = "android"))]
        {
            self.esperando_galeria_perfil = None;
            self.mostrar_toast("La galería nativa funciona en el APK de Android.", true);
        }
    }

    fn revisar_galeria_pendiente(&mut self, ctx: &egui::Context) {
        let intervalo = if self.esperando_galeria_perfil.is_some() {
            Duration::from_millis(220)
        } else {
            Duration::from_millis(950)
        };

        if self.ultimo_poll_galeria.elapsed() < intervalo {
            if self.esperando_galeria_perfil.is_some() {
                ctx.request_repaint_after(Duration::from_millis(220));
            }
            return;
        }
        self.ultimo_poll_galeria = Instant::now();

        let err_path = self.files_dir.join(PICKED_ERR);
        if err_path.exists() {
            if let Ok(msg) = std::fs::read_to_string(&err_path) {
                let m = msg.trim().to_owned();
                if !m.is_empty() {
                    self.mostrar_toast(m, true);
                }
            }
            let _ = std::fs::remove_file(&err_path);
            self.esperando_galeria_perfil = None;
        }

        let ready_path = self.files_dir.join(PICKED_READY);
        if ready_path.exists() {
            let crop_path = self.files_dir.join(CROP_SRC);
            let _ = std::fs::remove_file(&crop_path);
            if std::fs::rename(&ready_path, &crop_path).is_err() {
                if std::fs::copy(&ready_path, &crop_path).is_ok() {
                    let _ = std::fs::remove_file(&ready_path);
                }
            }
            let key = format!("crop_preview_{}", self.avatar_rev);
            self.avatar_rev += 1;
            if let Some((tex, img_w, img_h)) =
                theme::cargar_preview_foto(ctx, &key, &crop_path, 1024)
            {
                let perfil_id = self
                    .esperando_galeria_perfil
                    .unwrap_or(self.data.perfil_activo_id);
                self.crop = Some(CropState {
                    perfil_id,
                    src_path: crop_path,
                    tex,
                    img_w,
                    img_h,
                    zoom: 1.0,
                    cx: 0.5,
                    cy: 0.5,
                    interactuando: false,
                });
            } else {
                let _ = std::fs::remove_file(&crop_path);
                self.mostrar_toast("No se pudo abrir la imagen seleccionada.", true);
            }
            self.esperando_galeria_perfil = None;
        }

        if self.esperando_galeria_perfil.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn obtener_textura_avatar(&mut self, ctx: &egui::Context, perfil_id: u32) -> Option<TextureHandle> {
        let path_str = self
            .data
            .perfiles
            .iter()
            .find(|p| p.id == perfil_id)
            .and_then(|p| p.avatar_path.clone())?;

        if let Some((cached_path, tex)) = self.avatar_textures.get(&perfil_id) {
            if cached_path == &path_str {
                return Some(tex.clone());
            }
        }

        let p = Path::new(&path_str);
        if !p.exists() {
            self.avatar_textures.remove(&perfil_id);
            return None;
        }
        let key = format!("avatar_{perfil_id}_{}", self.avatar_rev);
        if let Some(tex) = theme::cargar_avatar_circular(ctx, &key, p) {
            self.avatar_textures.insert(perfil_id, (path_str, tex.clone()));
            Some(tex)
        } else {
            None
        }
    }

    fn aplicar_recorte_avatar(&mut self, perfil_id: u32, src: &Path, zoom: f32, cx: f32, cy: f32) {
        let dest_name = format!("avatar_perfil_{perfil_id}_{}.png", self.avatar_rev);
        self.avatar_rev += 1;
        let dest_path = self.files_dir.join(&dest_name);

        match theme::procesar_y_guardar_avatar_encuadre(src, &dest_path, zoom, cx, cy) {
            Ok(()) => {
                let mut viejo: Option<String> = None;
                if let Some(p) = self.data.perfiles.iter_mut().find(|p| p.id == perfil_id) {
                    viejo = p.avatar_path.replace(dest_path.to_string_lossy().into_owned());
                }
                if let Some(v) = viejo {
                    let vp = PathBuf::from(v);
                    if vp != dest_path {
                        let _ = std::fs::remove_file(vp);
                    }
                }
                self.avatar_textures.remove(&perfil_id);
                let _ = std::fs::remove_file(src);
                self.marcar_cambios(true);
                self.mostrar_toast("Foto de perfil actualizada", false);
            }
            Err(e) => {
                self.mostrar_toast(e, true);
            }
        }
    }

    fn quitar_foto_perfil(&mut self, perfil_id: u32) {
        let mut viejo = None;
        if let Some(p) = self.data.perfiles.iter_mut().find(|p| p.id == perfil_id) {
            viejo = p.avatar_path.take();
        }
        if let Some(v) = viejo {
            let _ = std::fs::remove_file(v);
        }
        self.avatar_textures.remove(&perfil_id);
        self.marcar_cambios(true);
        self.mostrar_toast("Foto eliminada", false);
    }

    fn restablecer_todo(&mut self) {
        for p in &self.data.perfiles {
            if let Some(ref path) = p.avatar_path {
                let _ = std::fs::remove_file(path);
            }
        }
        let _ = std::fs::remove_file(self.files_dir.join(CROP_SRC));
        let _ = std::fs::remove_file(self.files_dir.join(PICKED_READY));
        let _ = std::fs::remove_file(self.files_dir.join(PICKED_ERR));
        self.avatar_textures.clear();
        self.crop = None;
        self.teclado_target = None;
        self.confirm_borrar_perfil = false;
        self.mostrar_confirm_reset = false;
        self.data = data::datos_iniciales();
        let (hoy_idx, _) = hoy_local(self.data.ajustes.zona_horaria_horas);
        self.dia_sel_dias = hoy_idx;
        self.dia_sel_entreno = hoy_idx;
        self.entreno = EntrenoState::new(hoy_idx);
        self.preparar_ejercicio_entreno();
        self.marcar_cambios(true);
        self.mostrar_toast("Todos los ajustes y datos fueron restablecidos", false);
    }

    fn ejercicios_del_dia(&self, dia_idx: usize) -> Vec<(Ejercicio, ConfigEjercicio)> {
        let p_idx = self.data.perfil_activo_idx();
        let perfil = &self.data.perfiles[p_idx];
        let Some(plan) = perfil.plan_semanal.get(dia_idx) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for id in &plan.ejercicio_ids {
            if let Some(ej) = self.data.buscar_ejercicio(*id) {
                let cfg = perfil
                    .ejercicios
                    .iter()
                    .find(|c| c.ejercicio_id == *id)
                    .cloned()
                    .unwrap_or(ConfigEjercicio {
                        ejercicio_id: *id,
                        activo: true,
                        series: 3,
                        valor: match ej.tipo {
                            TipoMedida::Repeticiones => 12,
                            TipoMedida::TiempoSegs => 45,
                        },
                        descanso_secs: self.data.ajustes.descanso_default_secs,
                    });
                out.push((ej.clone(), cfg));
            }
        }
        out
    }

    fn preparar_ejercicio_entreno(&mut self) {
        let items = self.ejercicios_del_dia(self.entreno.dia_idx);
        if items.is_empty() {
            self.entreno.modo = EntrenoModo::Ejercicio;
            self.entreno.corriendo = false;
            self.entreno.restante = 0.0;
            self.entreno.total_fase = 0.0;
            return;
        }
        if self.entreno.item_idx >= items.len() {
            self.entreno.item_idx = items.len() - 1;
        }
        let (ej, cfg) = &items[self.entreno.item_idx];
        self.entreno.modo = EntrenoModo::Ejercicio;
        self.entreno.corriendo = false;
        self.entreno.ultimo_tick = None;
        if ej.tipo == TipoMedida::TiempoSegs {
            self.entreno.restante = cfg.valor as f32;
            self.entreno.total_fase = cfg.valor as f32;
        } else {
            self.entreno.restante = 0.0;
            self.entreno.total_fase = cfg.valor as f32;
        }
    }

    fn registrar_sesion_completa(&mut self) {
        if self.entreno.guardado_registro {
            return;
        }
        let (_, fecha) = hoy_local(self.data.ajustes.zona_horaria_horas);
        let p_idx = self.data.perfil_activo_idx();
        let dia_idx = self.entreno.dia_idx.min(6);
        let rutina = self.data.perfiles[p_idx]
            .plan_semanal
            .get(dia_idx)
            .map(|d| d.nombre_rutina.clone())
            .unwrap_or_else(|| "Entreno".into());
        let duracion = self
            .entreno
            .inicio_sesion
            .map(|i| (i.elapsed().as_secs() / 60).max(1) as u32)
            .unwrap_or(1);
        let hechos = self.entreno.ejercicios_completados.len().max(1);
        let reg = RegistroSesion {
            fecha,
            dia_nombre: DIAS_LARGO[dia_idx].into(),
            rutina,
            ejercicios_hechos: hechos,
            series_totales: self.entreno.series_hechas_total.max(1),
            duracion_mins: duracion,
        };
        self.data.perfiles[p_idx].historial.insert(0, reg);
        if self.data.perfiles[p_idx].historial.len() > 60 {
            self.data.perfiles[p_idx].historial.truncate(60);
        }
        self.entreno.guardado_registro = true;
        self.marcar_cambios(true);
        self.mostrar_toast("Sesión completada y guardada", false);
    }

    fn avanzar_serie(&mut self) {
        let items = self.ejercicios_del_dia(self.entreno.dia_idx);
        if items.is_empty() {
            return;
        }
        if self.entreno.inicio_sesion.is_none() {
            self.entreno.inicio_sesion = Some(Instant::now());
        }
        let (ej, cfg) = items[self.entreno.item_idx].clone();
        self.entreno.series_hechas_total += 1;

        if self.entreno.serie_actual < cfg.series {
            self.entreno.serie_actual += 1;
            if self.data.ajustes.auto_descanso {
                self.entreno.modo = EntrenoModo::Descanso;
                self.entreno.restante = cfg.descanso_secs as f32;
                self.entreno.total_fase = cfg.descanso_secs as f32;
                self.entreno.corriendo = true;
                self.entreno.ultimo_tick = Some(Instant::now());
            } else {
                self.entreno.modo = EntrenoModo::Ejercicio;
                self.entreno.corriendo = false;
                self.entreno.restante = if ej.tipo == TipoMedida::TiempoSegs {
                    cfg.valor as f32
                } else {
                    0.0
                };
            }
        } else {
            if !self.entreno.ejercicios_completados.contains(&ej.id) {
                self.entreno.ejercicios_completados.push(ej.id);
            }
            if self.entreno.item_idx + 1 < items.len() {
                self.entreno.item_idx += 1;
                self.entreno.serie_actual = 1;
                if self.data.ajustes.auto_descanso {
                    self.entreno.modo = EntrenoModo::Descanso;
                    self.entreno.restante = cfg.descanso_secs as f32;
                    self.entreno.total_fase = cfg.descanso_secs as f32;
                    self.entreno.corriendo = true;
                    self.entreno.ultimo_tick = Some(Instant::now());
                } else {
                    self.preparar_ejercicio_entreno();
                }
            } else {
                self.entreno.modo = EntrenoModo::Completado;
                self.entreno.corriendo = false;
                self.entreno.restante = 0.0;
                self.registrar_sesion_completa();
            }
        }
    }

    fn tick_entreno(&mut self, ctx: &egui::Context) {
        if !self.entreno.corriendo {
            return;
        }
        let now = Instant::now();
        let dt = self
            .entreno
            .ultimo_tick
            .map(|p| (now - p).as_secs_f32().clamp(0.0, 0.5))
            .unwrap_or(0.0);
        self.entreno.ultimo_tick = Some(now);

        if self.entreno.modo == EntrenoModo::Descanso {
            self.entreno.restante -= dt;
            if self.entreno.restante <= 0.0 {
                self.preparar_ejercicio_entreno();
                self.mostrar_toast("Descanso listo. Siguiente serie", false);
            }
        } else if self.entreno.modo == EntrenoModo::Ejercicio {
            let items = self.ejercicios_del_dia(self.entreno.dia_idx);
            if let Some((ej, _)) = items.get(self.entreno.item_idx) {
                if ej.tipo == TipoMedida::TiempoSegs {
                    self.entreno.restante -= dt;
                    if self.entreno.restante <= 0.0 {
                        self.avanzar_serie();
                    }
                }
            }
        }
        ctx.request_repaint_after(Duration::from_millis(120));
    }

    fn render_dock(&mut self, ui: &mut egui::Ui, pal: &Palette) {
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
                painter.rect_filled(
                    pill_r,
                    Rounding::same(20.0),
                    Color32::from_rgba_unmultiplied(
                        pal.accent.r(),
                        pal.accent.g(),
                        pal.accent.b(),
                        if pal.es_claro { 34 } else { 42 },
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
                self.tab = *tab_id;
                self.teclado_target = None;
                self.confirm_borrar_perfil = false;
            }
        }

        ui.add_space((m_bot + 10.0).max(10.0));
    }

    fn render_inicio(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &Palette) {
        let (hoy_idx, hoy_fecha) = hoy_local(self.data.ajustes.zona_horaria_horas);
        let p_idx = self.data.perfil_activo_idx();
        let perfil_id = self.data.perfiles[p_idx].id;
        let perfil_nombre = self.data.perfiles[p_idx].nombre.clone();
        let perfil_color = self.data.perfiles[p_idx].avatar_color_idx;
        let tiene_nombre = self.data.perfiles[p_idx].tiene_nombre_personalizado();
        let tex_avatar = self.obtener_textura_avatar(ctx, perfil_id);

        // Encabezado estilo Rustify
        ui.horizontal(|ui| {
            let (av_rect, av_resp) = ui.allocate_exact_size(egui::vec2(52.0, 52.0), Sense::click());
            theme::dibujar_avatar_perfil(
                ui.painter(),
                av_rect.center(),
                24.0,
                perfil_color,
                &perfil_nombre,
                tex_avatar.as_ref(),
                pal.es_claro,
            );
            // Pequeño indicador de editar foto
            let cam_c = egui::pos2(av_rect.right() - 8.0, av_rect.bottom() - 8.0);
            ui.painter().circle_filled(cam_c, 9.0, pal.accent);
            theme::dibujar_icono(ui.painter(), cam_c, 10.0, Icono::Imagen, pal.on_accent);
            if av_resp.clicked() {
                self.abrir_galeria_perfil(perfil_id);
            }

            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let saludo = if tiene_nombre {
                    format!("Hola, {perfil_nombre}")
                } else {
                    "Fitness Glass".into()
                };
                ui.label(theme::rich_bold(saludo, pal.fs(21.0), pal.text_primary));
                ui.label(theme::rich_reg(
                    format!("{} · {}", DIAS_LARGO[hoy_idx], hoy_fecha),
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
            });
        });

        ui.add_space(12.0);

        // Selector de perfiles en cápsulas estilo filtros Rustify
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
                self.tab = Tab::Ajustes;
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
                    self.tab = Tab::Entreno;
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
                    self.tab = Tab::Dias;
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
                self.tab = Tab::Dias;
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

    fn render_dias(&mut self, ui: &mut egui::Ui, pal: &Palette) {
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

    fn render_ejercicios(&mut self, ui: &mut egui::Ui, pal: &Palette) {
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

    fn render_entreno(&mut self, ui: &mut egui::Ui, pal: &Palette, time: f64) {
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

    fn render_ajustes(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, pal: &Palette) {
        let mut changed = false;

        ui.horizontal(|ui| {
            ui.label(theme::rich_bold("Ajustes", pal.fs(22.0), pal.text_primary));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (txt, fg) = if self.error_guardado.is_some() {
                    ("Error al guardar", pal.danger)
                } else if self.dirty {
                    ("Guardando...", pal.warning)
                } else {
                    ("Guardado automático", pal.success)
                };
                theme::badge_pill(
                    ui,
                    pal,
                    txt,
                    fg,
                    Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 24),
                );
            });
        });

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
        let mut toggle_kb_perfil = false;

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
            ui.horizontal(|ui| {
                let tw = (ui.available_width() - 86.0).max(120.0);
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut p_mut.nombre)
                            .desired_width(tw)
                            .font(theme::font_reg(pal.fs(14.0)))
                            .hint_text("Ej. Tú nombre"),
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
                    self.teclado_target == Some(TecladoTarget::PerfilNombre),
                )
                .clicked()
                {
                    toggle_kb_perfil = true;
                }
            });

            ui.add_space(8.0);
            ui.label(theme::rich_reg("Color de aro", pal.fs(12.0), pal.text_secondary));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                for i in 0..8 {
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
                            (nid as usize) % 8,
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
        if toggle_kb_perfil {
            self.teclado_target = if self.teclado_target == Some(TecladoTarget::PerfilNombre) {
                None
            } else {
                Some(TecladoTarget::PerfilNombre)
            };
        }

        ui.add_space(12.0);

        // === APARIENCIA (TEMAS + ACENTOS + SLIDERS RUSTIFY) ===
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
                    ui.label(theme::rich_bold(
                        format!("{:.0}%", self.data.ajustes.intensidad_cristal * 100.0),
                        pal.fs(12.0),
                        pal.text_primary,
                    ));
                });
            });
            if theme::slider_rustify(
                ui,
                pal,
                &mut self.data.ajustes.intensidad_cristal,
                0.30,
                1.0,
                false,
            )
            .changed()
            {
                changed = true;
            }

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg(
                    "Tamaño de texto",
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(theme::rich_bold(
                        format!("{:.0}%", self.data.ajustes.escala_texto * 100.0),
                        pal.fs(12.0),
                        pal.text_primary,
                    ));
                });
            });
            if theme::slider_rustify(
                ui,
                pal,
                &mut self.data.ajustes.escala_texto,
                0.88,
                1.22,
                false,
            )
            .changed()
            {
                changed = true;
            }

            ui.add_space(8.0);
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

            ui.add_space(8.0);
            let mut d_val = self.data.ajustes.descanso_default_secs as f32;
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg("Descanso base", pal.fs(12.0), pal.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(theme::rich_bold(
                        format!("{} seg", self.data.ajustes.descanso_default_secs),
                        pal.fs(12.0),
                        pal.accent,
                    ));
                });
            });
            if theme::slider_rustify(ui, pal, &mut d_val, 15.0, 240.0, true).changed() {
                self.data.ajustes.descanso_default_secs = ((d_val / 5.0).round() * 5.0) as u32;
                changed = true;
            }

            ui.add_space(6.0);
            let mut z_val = self.data.ajustes.zona_horaria_horas as f32;
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg("Zona horaria", pal.fs(12.0), pal.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(theme::rich_bold(
                        format!("UTC {:+}", self.data.ajustes.zona_horaria_horas),
                        pal.fs(12.0),
                        pal.text_primary,
                    ));
                });
            });
            if theme::slider_rustify(ui, pal, &mut z_val, -12.0, 14.0, false).changed() {
                self.data.ajustes.zona_horaria_horas = z_val.round() as i32;
                changed = true;
            }

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg("Margen superior", pal.fs(12.0), pal.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(theme::rich_bold(
                        format!("{:.0} px", self.data.ajustes.margen_superior),
                        pal.fs(12.0),
                        pal.text_primary,
                    ));
                });
            });
            if theme::slider_rustify(
                ui,
                pal,
                &mut self.data.ajustes.margen_superior,
                0.0,
                80.0,
                false,
            )
            .changed()
            {
                changed = true;
            }

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(theme::rich_reg(
                    "Margen inferior (barra Android)",
                    pal.fs(12.0),
                    pal.text_secondary,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(theme::rich_bold(
                        format!("{:.0} px", self.data.ajustes.margen_inferior),
                        pal.fs(12.0),
                        pal.text_primary,
                    ));
                });
            });
            if theme::slider_rustify(
                ui,
                pal,
                &mut self.data.ajustes.margen_inferior,
                0.0,
                80.0,
                false,
            )
            .changed()
            {
                changed = true;
            }
        });

        ui.add_space(12.0);

        // === DATOS (SIN BOTÓN GUARDAR AHORA — CON RESTABLECER TODO + AVISO) ===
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

    fn render_teclado_virtual(&mut self, ctx: &egui::Context, pal: &Palette) {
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

    fn render_modal_recorte(&mut self, ctx: &egui::Context, pal: &Palette) {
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

    fn render_modal_reset(&mut self, ctx: &egui::Context, pal: &Palette) {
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

    fn render_splash(&mut self, ctx: &egui::Context, pal: &Palette) {
        if !self.splash.activo {
            return;
        }
        let elapsed = self.splash.inicio.elapsed().as_secs_f32();
        let dur = self.splash.duracion;
        if elapsed >= dur {
            self.splash.activo = false;
            return;
        }
        ctx.request_repaint();

        let p_idx = self.data.perfil_activo_idx();
        let tiene_nombre = self.data.perfiles[p_idx].tiene_nombre_personalizado();
        let perfil_id = self.data.perfiles[p_idx].id;
        let perfil_nom = self.data.perfiles[p_idx].nombre.clone();
        let perfil_col = self.data.perfiles[p_idx].avatar_color_idx;
        let tex_avatar = if tiene_nombre {
            self.obtener_textura_avatar(ctx, perfil_id)
        } else {
            None
        };

        // Desvanecimiento global al salir (2.15s -> 2.60s)
        let exit_alpha = if elapsed > dur - 0.45 {
            1.0 - ease_in_out((elapsed - (dur - 0.45)) / 0.45)
        } else {
            1.0
        };
        let with_a = |c: Color32, f: f32| -> Color32 {
            Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * f * exit_alpha) as u8)
        };

        let screen = ctx.screen_rect();
        let mut saltar = false;

        egui::Area::new(egui::Id::new("splash_bienvenida"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::ZERO)
            .interactable(true)
            .show(ctx, |ui| {
                let resp = ui.allocate_response(screen.size(), Sense::click());
                if resp.clicked() && elapsed > 0.30 {
                    saltar = true;
                }

                let painter = ui.painter();
                painter.rect_filled(screen, Rounding::ZERO, with_a(pal.bg_solid, 1.0));

                let center = screen.center() - egui::vec2(0.0, 26.0);

                // Etapa 1: Resplandor cálido + Logo + arco durazno (0.0 -> 0.65s)
                let t1 = ease_out_cubic(elapsed / 0.58);
                theme::dibujar_glow_radial(
                    painter,
                    center - egui::vec2(0.0, 28.0),
                    screen.width() * (0.28 + 0.32 * t1),
                    with_a(pal.accent, 0.24 * t1),
                );

                let logo_sz = 90.0 * (0.72 + 0.28 * t1);
                let logo_c = center - egui::vec2(0.0, 56.0);
                let arc_t = ease_in_out((elapsed - 0.08) / 0.72);
                if arc_t > 0.01 {
                    let segs = 40;
                    let r_arc = logo_sz * 0.62;
                    let pts: Vec<Pos2> = (0..=segs)
                        .map(|i| {
                            let f = i as f32 / segs as f32;
                            let ang = -PI * 0.5 + f * arc_t * TAU;
                            egui::pos2(logo_c.x + ang.cos() * r_arc, logo_c.y + ang.sin() * r_arc)
                        })
                        .collect();
                    painter.add(Shape::line(pts, Stroke::new(2.4, with_a(pal.accent, 0.85))));
                }
                if exit_alpha > 0.02 {
                    theme::dibujar_logo(painter, self.logo_tex.as_ref(), logo_c, logo_sz, pal);
                }

                // Etapa 2: "BIENVENIDO A" (0.45s -> 0.95s)
                let t2 = ease_out_cubic((elapsed - 0.45) / 0.48);
                if t2 > 0.01 {
                    let y2 = center.y + 22.0 + (1.0 - t2) * 14.0;
                    painter.text(
                        theme::snap_pos(painter, egui::pos2(center.x, y2)),
                        Align2::CENTER_CENTER,
                        "BIENVENIDO A",
                        theme::font_bold(pal.fs(12.0)),
                        with_a(pal.accent, t2),
                    );
                }

                // Etapa 3: "Fitness Glass" + subrayado de acento (0.68s -> 1.25s)
                let t3 = ease_out_cubic((elapsed - 0.68) / 0.50);
                if t3 > 0.01 {
                    let y3 = center.y + 52.0 + (1.0 - t3) * 16.0;
                    painter.text(
                        theme::snap_pos(painter, egui::pos2(center.x, y3)),
                        Align2::CENTER_CENTER,
                        "Fitness Glass",
                        theme::font_bold(pal.fs(28.0)),
                        with_a(pal.text_primary, t3),
                    );
                    let line_w = 88.0 * ease_out_cubic((elapsed - 0.88) / 0.40);
                    if line_w > 2.0 {
                        let ly = y3 + 22.0;
                        painter.line_segment(
                            [
                                egui::pos2(center.x - line_w * 0.5, ly),
                                egui::pos2(center.x + line_w * 0.5, ly),
                            ],
                            Stroke::new(2.2, with_a(pal.accent, t3)),
                        );
                    }
                }

                // Etapa 4: SOLO si ya puso un nombre personalizado
                if tiene_nombre {
                    let t4 = ease_out_cubic((elapsed - 1.05) / 0.48);
                    if t4 > 0.01 {
                        let g = painter.layout_no_wrap(
                            perfil_nom.clone(),
                            theme::font_bold(pal.fs(16.0)),
                            Color32::WHITE,
                        );
                        let pill_w = (g.size().x + 68.0).clamp(132.0, screen.width() - 60.0);
                        let pill_h = 46.0;
                        let py = center.y + 114.0 + (1.0 - t4) * 16.0;
                        let prect =
                            Rect::from_center_size(egui::pos2(center.x, py), egui::vec2(pill_w, pill_h));
                        painter.rect_filled(prect, Rounding::same(23.0), with_a(pal.glass_fill_elevated, t4));
                        painter.rect_stroke(
                            prect,
                            Rounding::same(23.0),
                            Stroke::new(1.0, with_a(pal.accent_line, t4)),
                        );
                        if t4 * exit_alpha > 0.25 {
                            theme::dibujar_avatar_perfil(
                                painter,
                                egui::pos2(prect.left() + 24.0, prect.center().y),
                                15.0,
                                perfil_col,
                                &perfil_nom,
                                tex_avatar.as_ref(),
                                pal.es_claro,
                            );
                        }
                        painter.text(
                            theme::snap_pos(painter, egui::pos2(prect.left() + 48.0, prect.center().y)),
                            Align2::LEFT_CENTER,
                            &perfil_nom,
                            theme::font_bold(pal.fs(16.0)),
                            with_a(pal.text_primary, t4),
                        );
                    }
                }
            });

        if saltar {
            self.splash.activo = false;
        }
    }

    fn render_toast(&mut self, ctx: &egui::Context, pal: &Palette) {
        let Some(ref t) = self.toast else {
            return;
        };
        if Instant::now() >= t.expira {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(250));
        let top_y = self.data.ajustes.margen_superior + 12.0;
        let bg = if t.es_error {
            pal.danger
        } else {
            pal.pill_active_bg
        };
        let fg = if t.es_error {
            Color32::WHITE
        } else {
            pal.pill_active_fg
        };
        egui::Area::new(egui::Id::new("toast_overlay"))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .anchor(Align2::CENTER_TOP, egui::vec2(0.0, top_y))
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(bg)
                    .rounding(Rounding::same(99.0))
                    .inner_margin(Margin::symmetric(16.0, 9.0))
                    .show(ui, |ui| {
                        ui.label(theme::rich_bold(&t.msg, pal.fs(12.0), fg));
                    });
            });
    }
}

impl eframe::App for FitnessApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.revisar_galeria_pendiente(ctx);
        self.tick_entreno(ctx);
        self.procesar_autoguardado(ctx);

        let pal = Palette::from_ajustes(&self.data.ajustes);
        theme::aplicar_estilo_global(ctx, &pal);

        let time = ctx.input(|i| i.time);
        let screen = ctx.screen_rect();
        theme::dibujar_fondo_solido(
            &ctx.layer_painter(egui::LayerId::background()),
            screen,
            time,
            &pal,
            self.data.ajustes.fondo_animado,
        );

        // Barra inferior flotante estilo Rustify
        egui::TopBottomPanel::bottom("dock_bottom_panel")
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
            .show_separator_line(false)
            .show(ctx, |ui| {
                self.render_dock(ui, &pal);
            });

        // Contenido principal desplazable
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                let m_top = self.data.ajustes.margen_superior + 10.0;
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::none()
                            .inner_margin(Margin {
                                left: 14.0,
                                right: 14.0,
                                top: m_top,
                                bottom: 18.0,
                            })
                            .show(ui, |ui| match self.tab {
                                Tab::Inicio => self.render_inicio(ui, ctx, &pal),
                                Tab::Dias => self.render_dias(ui, &pal),
                                Tab::Ejercicios => self.render_ejercicios(ui, &pal),
                                Tab::Entreno => self.render_entreno(ui, &pal, time),
                                Tab::Ajustes => self.render_ajustes(ui, ctx, &pal),
                            });
                    });
            });

        // Capas superiores: teclado opcional, recorte circular, confirmación reset, bienvenida y aviso
        self.render_teclado_virtual(ctx, &pal);
        self.render_modal_recorte(ctx, &pal);
        self.render_modal_reset(ctx, &pal);
        self.render_splash(ctx, &pal);
        self.render_toast(ctx, &pal);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.dirty {
            self.guardar_ahora_interno();
        }
    }
}
