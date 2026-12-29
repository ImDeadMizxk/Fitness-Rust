use crate::data;
use crate::models::{AppData, CategoriaEjercicio, ConfigEjercicio, DIAS_LARGO, Ejercicio, RegistroSesion, TipoMedida};
use crate::theme;
use eframe::egui::{self, Color32, TextureHandle};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DATA_FILE: &str = "fitness_glass_data.json";
const DATA_TMP: &str = "fitness_glass_data.json.tmp";
const LEGACY_FILES: [&str; 3] = ["ejercicios_data.json", "fitness_data.json", "datos.json"];
const PICKED_READY: &str = "picked_avatar_ready.jpg";
const PICKED_ERR: &str = "picked_avatar.err";
const CROP_SRC: &str = "avatar_crop_src.jpg";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tab {
    Inicio,
    Dias,
    Ejercicios,
    Entreno,
    Ajustes,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TecladoTarget {
    PerfilNombre,
    RutinaDia(usize),
    NuevoEjNombre,
    NuevoEjDesc,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EntrenoModo {
    Ejercicio,
    Descanso,
    Completado,
}

pub(crate) struct EntrenoState {
    pub(crate) dia_idx: usize,
    pub(crate) item_idx: usize,
    pub(crate) serie_actual: u32,
    pub(crate) modo: EntrenoModo,
    pub(crate) corriendo: bool,
    pub(crate) restante: f32,
    pub(crate) total_fase: f32,
    pub(crate) inicio_sesion: Option<Instant>,
    pub(crate) ultimo_tick: Option<Instant>,
    pub(crate) series_hechas_total: u32,
    pub(crate) ejercicios_completados: Vec<u32>,
    pub(crate) guardado_registro: bool,
}

impl EntrenoState {
    pub(crate) fn new(dia_idx: usize) -> Self {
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

pub(crate) struct CropState {
    pub(crate) perfil_id: u32,
    pub(crate) src_path: PathBuf,
    pub(crate) tex: TextureHandle,
    pub(crate) img_w: u32,
    pub(crate) img_h: u32,
    pub(crate) zoom: f32,
    pub(crate) cx: f32,
    pub(crate) cy: f32,
    pub(crate) interactuando: bool,
}

pub(crate) struct SplashState {
    pub(crate) inicio: Instant,
    pub(crate) duracion: f32,
    pub(crate) activo: bool,
}

pub(crate) struct Toast {
    pub(crate) msg: String,
    pub(crate) es_error: bool,
    pub(crate) expira: Instant,
}

pub(crate) struct FitnessApp {
    pub(crate) data: AppData,
    pub(crate) files_dir: PathBuf,
    #[cfg(target_os = "android")]
    pub(crate) android_app: Option<winit::platform::android::activity::AndroidApp>,

    pub(crate) tab: Tab,
    pub(crate) tab_cambio: Instant,
    pub(crate) onboarding_activo: bool,
    pub(crate) onboarding_nombre: String,
    pub(crate) dia_sel_dias: usize,
    pub(crate) dia_sel_entreno: usize,
    pub(crate) entreno: EntrenoState,

    pub(crate) filtro_cat: Option<CategoriaEjercicio>,
    pub(crate) mostrar_form_nuevo_ej: bool,
    pub(crate) nuevo_ej_nombre: String,
    pub(crate) nuevo_ej_desc: String,
    pub(crate) nuevo_ej_cat: CategoriaEjercicio,
    pub(crate) nuevo_ej_tipo: TipoMedida,
    pub(crate) nuevo_ej_dif: usize,

    pub(crate) mostrar_form_nuevo_perfil: bool,
    pub(crate) nuevo_perfil_nombre: String,
    pub(crate) teclado_target: Option<TecladoTarget>,
    pub(crate) confirm_borrar_perfil: bool,
    pub(crate) mostrar_confirm_reset: bool,

    // Fotos y galería
    pub(crate) esperando_galeria_perfil: Option<u32>,
    pub(crate) ultimo_poll_galeria: Instant,
    pub(crate) crop: Option<CropState>,
    pub(crate) avatar_textures: HashMap<u32, (String, TextureHandle)>,
    pub(crate) avatar_rev: u64,
    pub(crate) logo_tex: Option<TextureHandle>,

    // Animación y guardado automático
    pub(crate) splash: SplashState,
    pub(crate) toast: Option<Toast>,
    pub(crate) dirty: bool,
    pub(crate) dirty_since: Option<Instant>,
    pub(crate) ultimo_guardado: Option<Instant>,
    pub(crate) error_guardado: Option<String>,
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

pub(crate) fn hoy_local(zona_horaria_horas: i32) -> (usize, String) {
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

pub(crate) fn formato_mm_ss(segs: f32) -> String {
    let s = segs.max(0.0).ceil() as u32;
    format!("{:02}:{:02}", s / 60, s % 60)
}

pub(crate) fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub(crate) fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(crate) fn ancho_pill(ui: &egui::Ui, texto: &str, size: f32, pad_x: f32, min_w: f32) -> f32 {
    let g = ui
        .painter()
        .layout_no_wrap(texto.to_owned(), theme::font_bold(size), Color32::WHITE);
    (g.size().x + pad_x * 2.0).max(min_w)
}

impl FitnessApp {
    pub(crate) fn new(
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
        let p_ini = data.perfil_activo_idx();
        let onboarding_activo = !data.perfiles[p_ini].tiene_nombre_personalizado()
            && data.perfiles[p_ini].avatar_path.is_none();

        let mut app = Self {
            data,
            files_dir,
            #[cfg(target_os = "android")]
            android_app,
            tab: Tab::Inicio,
            tab_cambio: Instant::now(),
            onboarding_activo,
            onboarding_nombre: String::new(),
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

    pub(crate) fn cambiar_tab(&mut self, nueva: Tab) {
        if self.tab != nueva {
            self.tab = nueva;
            self.tab_cambio = Instant::now();
            self.teclado_target = None;
            self.confirm_borrar_perfil = false;
        }
    }

    pub(crate) fn mostrar_toast(&mut self, msg: impl Into<String>, es_error: bool) {
        self.toast = Some(Toast {
            msg: msg.into(),
            es_error,
            expira: Instant::now() + Duration::from_secs(if es_error { 4 } else { 2 }),
        });
    }

    pub(crate) fn marcar_cambios(&mut self, inmediato: bool) {
        self.dirty = true;
        if self.dirty_since.is_none() {
            self.dirty_since = Some(Instant::now());
        }
        if inmediato {
            self.guardar_ahora_interno();
        }
    }

    pub(crate) fn guardar_ahora_interno(&mut self) {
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

    pub(crate) fn procesar_autoguardado(&mut self, ctx: &egui::Context) {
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

    pub(crate) fn abrir_galeria_perfil(&mut self, perfil_id: u32) {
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

    pub(crate) fn revisar_galeria_pendiente(&mut self, ctx: &egui::Context) {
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

    pub(crate) fn obtener_textura_avatar(
        &mut self,
        ctx: &egui::Context,
        perfil_id: u32,
    ) -> Option<TextureHandle> {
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

    pub(crate) fn aplicar_recorte_avatar(
        &mut self,
        perfil_id: u32,
        src: &Path,
        zoom: f32,
        cx: f32,
        cy: f32,
    ) {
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

    pub(crate) fn quitar_foto_perfil(&mut self, perfil_id: u32) {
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

    pub(crate) fn restablecer_todo(&mut self) {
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
        self.onboarding_activo = true;
        self.onboarding_nombre.clear();
        self.preparar_ejercicio_entreno();
        self.marcar_cambios(true);
        self.mostrar_toast("Todos los ajustes y datos fueron restablecidos", false);
    }

    pub(crate) fn ejercicios_del_dia(&self, dia_idx: usize) -> Vec<(Ejercicio, ConfigEjercicio)> {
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

    pub(crate) fn preparar_ejercicio_entreno(&mut self) {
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

    pub(crate) fn registrar_sesion_completa(&mut self) {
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

    pub(crate) fn avanzar_serie(&mut self) {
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

    pub(crate) fn tick_entreno(&mut self, ctx: &egui::Context) {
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
}
