pub mod data;
pub mod models;
pub mod theme;

use crate::models::{
    AppData, CategoriaEjercicio, ModoFondo, NivelPersona, ObjetivoPersona, PerfilPersona,
    RegistroSesion, TemaAcento, TipoMedida, DIAS_CORTO, DIAS_LARGO,
};
use crate::theme::{
    accent_swatch, anillo_temporizador, aplicar_estilo_global, badge_pill, boton_cristal,
    boton_peligro, boton_pill, cargar_avatar_circular, cargar_preview_foto, cargar_textura_logo,
    configurar_fuentes, dibujar_avatar_perfil, dibujar_fondo_solido, dibujar_icono, dibujar_logo,
    dibujar_mascara_circular_recorte, ease_out_back, ease_out_cubic, font_bold, font_reg,
    glass_card, glass_card_custom, glass_card_hero, procesar_y_guardar_avatar_encuadre, rich_bold,
    rich_med, rich_reg, slider_glass, slider_seguro, snap_pos, switch_cristal, tarjeta_tema,
    Icono, Palette,
};
use eframe::egui::{
    self, Align, Align2, Color32, Layout, Margin, Rect, Rounding, Sense, Stroke, TextureHandle,
    Vec2,
};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DATA_FILE: &str = "fitness_glass_data.json";
const DATA_TMP: &str = "fitness_glass_data.tmp";
const LEGACY_FILES: [&str; 3] = ["rutina_data.json", "ejercicios_data.json", "data.json"];

const PICKED_AVATAR_READY: &str = "picked_avatar_ready.jpg";
const PICKED_AVATAR_ERR: &str = "picked_avatar.err";
const PICKED_TEXT_READY: &str = "picked_text_ready.txt";
const AVATARS_DIR: &str = "avatars";

const AUTOSAVE_DELAY_SECS: f32 = 0.45;
const SPLASH_DURATION_SECS: f32 = 1.85;
const MAX_TEXT_LEN: usize = 42;

#[cfg(target_os = "android")]
mod android_bridge {
    use jni::objects::{JObject, JValue};
    use jni::JavaVM;
    use std::sync::OnceLock;
    use winit::platform::android::activity::AndroidApp;

    struct JniBridge {
        vm_ptr: usize,
        activity_ptr: usize,
    }

    static BRIDGE: OnceLock<JniBridge> = OnceLock::new();

    pub fn init(app: &AndroidApp) {
        let _ = BRIDGE.set(JniBridge {
            vm_ptr: app.vm_as_ptr() as usize,
            activity_ptr: app.activity_as_ptr() as usize,
        });
    }

    pub fn solicitar_galeria() -> Result<(), String> {
        let bridge = BRIDGE.get().ok_or("Puente Android no inicializado")?;
        if bridge.vm_ptr == 0 || bridge.activity_ptr == 0 {
            return Err("Contexto Android inválido".into());
        }
        unsafe {
            let vm = JavaVM::from_raw(bridge.vm_ptr as *mut jni::sys::JavaVM)
                .map_err(|e| format!("JNI VM: {e}"))?;
            let mut env = vm
                .attach_current_thread()
                .map_err(|e| format!("JNI attach: {e}"))?;
            let activity = JObject::from_raw(bridge.activity_ptr as *mut _);
            let res = env.call_method(&activity, "solicitarGaleria", "()V", &[]);
            std::mem::forget(activity);
            res.map_err(|e| {
                let _ = env.exception_clear();
                format!("No se pudo abrir la galería: {e}")
            })?;
        }
        Ok(())
    }

    pub fn solicitar_texto_nativo(
        titulo: &str,
        hint: &str,
        actual: &str,
        tag: &str,
    ) -> Result<(), String> {
        let bridge = BRIDGE.get().ok_or("Puente Android no inicializado")?;
        if bridge.vm_ptr == 0 || bridge.activity_ptr == 0 {
            return Err("Contexto Android inválido".into());
        }
        unsafe {
            let vm = JavaVM::from_raw(bridge.vm_ptr as *mut jni::sys::JavaVM)
                .map_err(|e| format!("JNI VM: {e}"))?;
            let mut env = vm
                .attach_current_thread()
                .map_err(|e| format!("JNI attach: {e}"))?;
            let activity = JObject::from_raw(bridge.activity_ptr as *mut _);
            let o_titulo: JObject = env
                .new_string(titulo)
                .map_err(|e| format!("JNI str: {e}"))?
                .into();
            let o_hint: JObject = env
                .new_string(hint)
                .map_err(|e| format!("JNI str: {e}"))?
                .into();
            let o_actual: JObject = env
                .new_string(actual)
                .map_err(|e| format!("JNI str: {e}"))?
                .into();
            let o_tag: JObject = env
                .new_string(tag)
                .map_err(|e| format!("JNI str: {e}"))?
                .into();
            let res = env.call_method(
                &activity,
                "solicitarTextoNativo",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V",
                &[
                    JValue::Object(&o_titulo),
                    JValue::Object(&o_hint),
                    JValue::Object(&o_actual),
                    JValue::Object(&o_tag),
                ],
            );
            std::mem::forget(activity);
            res.map_err(|e| {
                let _ = env.exception_clear();
                format!("No se pudo abrir el teclado: {e}")
            })?;
        }
        Ok(())
    }

    pub fn es_android() -> bool {
        true
    }
}

#[cfg(not(target_os = "android"))]
mod android_bridge {
    pub fn solicitar_galeria() -> Result<(), String> {
        Err("La galería nativa solo está disponible en Android.".into())
    }

    pub fn solicitar_texto_nativo(
        _titulo: &str,
        _hint: &str,
        _actual: &str,
        _tag: &str,
    ) -> Result<(), String> {
        Ok(())
    }

    pub fn es_android() -> bool {
        false
    }
}

fn fecha_hora_local(offset_horas: i32) -> (String, usize) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let local_secs = secs + (offset_horas as i64) * 3600;
    let days = local_secs.div_euclid(86_400);
    // 1970-01-01 fue jueves (idx 3 en L=0..D=6)
    let weekday_idx = ((days + 3).rem_euclid(7)) as usize;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (format!("{:02}/{:02}/{}", d, m, year), weekday_idx)
}

fn timestamp_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn formato_mmss(total_secs: u32) -> String {
    let m = total_secs / 60;
    let s = total_secs % 60;
    format!("{:02}:{:02}", m, s)
}

fn truncar_texto(s: &str, max_chars: usize) -> String {
    let clean: String = s
        .chars()
        .filter(|c| *c != '\n' && *c != '\r')
        .collect();
    let trimmed = clean.trim();
    if trimmed.chars().count() <= max_chars {
        trimmed.to_owned()
    } else {
        trimmed.chars().take(max_chars).collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tab {
    Inicio,
    Dias,
    Ejercicios,
    Entreno,
    Ajustes,
}

impl Tab {
    fn todos() -> [Tab; 5] {
        [
            Tab::Inicio,
            Tab::Dias,
            Tab::Ejercicios,
            Tab::Entreno,
            Tab::Ajustes,
        ]
    }

    fn index(self) -> usize {
        match self {
            Tab::Inicio => 0,
            Tab::Dias => 1,
            Tab::Ejercicios => 2,
            Tab::Entreno => 3,
            Tab::Ajustes => 4,
        }
    }

    fn nombre(self) -> &'static str {
        match self {
            Tab::Inicio => "Inicio",
            Tab::Dias => "Días",
            Tab::Ejercicios => "Ejercicios",
            Tab::Entreno => "Entreno",
            Tab::Ajustes => "Ajustes",
        }
    }

    fn icono(self) -> Icono {
        match self {
            Tab::Inicio => Icono::Inicio,
            Tab::Dias => Icono::Dias,
            Tab::Ejercicios => Icono::Ejercicios,
            Tab::Entreno => Icono::Entreno,
            Tab::Ajustes => Icono::Ajustes,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TextTarget {
    OnboardingNombre,
    EditarPerfilNombre,
    NuevoPerfilNombre,
    EditarRutinaDia(usize),
    NuevoEjNombre,
    NuevoEjDesc,
}

impl TextTarget {
    fn to_tag(self) -> String {
        match self {
            TextTarget::OnboardingNombre => "onboarding_nombre".into(),
            TextTarget::EditarPerfilNombre => "editar_perfil_nombre".into(),
            TextTarget::NuevoPerfilNombre => "nuevo_perfil_nombre".into(),
            TextTarget::EditarRutinaDia(d) => format!("editar_rutina_dia_{d}"),
            TextTarget::NuevoEjNombre => "nuevo_ej_nombre".into(),
            TextTarget::NuevoEjDesc => "nuevo_ej_desc".into(),
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        match tag.trim() {
            "onboarding_nombre" => Some(TextTarget::OnboardingNombre),
            "editar_perfil_nombre" => Some(TextTarget::EditarPerfilNombre),
            "nuevo_perfil_nombre" => Some(TextTarget::NuevoPerfilNombre),
            "nuevo_ej_nombre" => Some(TextTarget::NuevoEjNombre),
            "nuevo_ej_desc" => Some(TextTarget::NuevoEjDesc),
            other => other
                .strip_prefix("editar_rutina_dia_")
                .and_then(|n| n.parse::<usize>().ok())
                .filter(|d| *d < 7)
                .map(TextTarget::EditarRutinaDia),
        }
    }
}

struct AvatarCropState {
    source_path: PathBuf,
    tex: TextureHandle,
    orig_w: u32,
    orig_h: u32,
    zoom: f32,
    cx: f32,
    cy: f32,
    opened_at: Instant,
}

struct NuevoEjercicioForm {
    abierto: bool,
    nombre: String,
    descripcion: String,
    categoria: CategoriaEjercicio,
    tipo: TipoMedida,
    dificultad: String,
    opened_at: Instant,
}

impl Default for NuevoEjercicioForm {
    fn default() -> Self {
        Self {
            abierto: false,
            nombre: String::new(),
            descripcion: String::new(),
            categoria: CategoriaEjercicio::Pecho,
            tipo: TipoMedida::Repeticiones,
            dificultad: "Media".into(),
            opened_at: Instant::now(),
        }
    }
}

struct NuevoPerfilForm {
    abierto: bool,
    nombre: String,
    objetivo: ObjetivoPersona,
    nivel: NivelPersona,
    avatar_color_idx: usize,
    opened_at: Instant,
}

impl Default for NuevoPerfilForm {
    fn default() -> Self {
        Self {
            abierto: false,
            nombre: String::new(),
            objetivo: ObjetivoPersona::Fuerza,
            nivel: NivelPersona::Intermedio,
            avatar_color_idx: 1,
            opened_at: Instant::now(),
        }
    }
}

struct SesionActiva {
    dia_idx: usize,
    rutina_nombre: String,
    ejercicio_ids: Vec<u32>,
    indice_actual: usize,
    serie_actual: u32,
    en_descanso: bool,
    descanso_total: u32,
    descanso_restante: f32,
    pausado: bool,
    series_completadas_total: u32,
    ejercicios_completados_total: usize,
    iniciada_at: Instant,
    ultimo_tick: Instant,
}

struct ToastMsg {
    texto: String,
    es_error: bool,
    creado_at: Instant,
    duracion: f32,
}

pub struct FitnessGlassApp {
    data_dir: PathBuf,
    data: AppData,
    tab: Tab,
    tab_entered_at: Instant,
    dock_anim_idx: f32,
    dia_seleccionado: usize,
    dia_entreno_sel: usize,
    filtro_categoria: Option<CategoriaEjercicio>,
    mostrar_inactivos_dia: bool,
    ej_expandido_id: Option<u32>,
    logo_tex: Option<TextureHandle>,
    avatar_cache: HashMap<u32, (String, TextureHandle)>,
    crop_state: Option<AvatarCropState>,
    esperando_galeria: bool,
    esperando_texto: bool,
    onboarding_nombre: String,
    onboarding_objetivo: ObjetivoPersona,
    onboarding_nivel: NivelPersona,
    onboarding_error: Option<String>,
    onboarding_opened_at: Instant,
    mostrar_splash: bool,
    splash_started_at: Instant,
    confirm_reset_abierto: bool,
    confirm_reset_at: Instant,
    confirm_del_perfil: Option<u32>,
    nuevo_ej: NuevoEjercicioForm,
    nuevo_perfil: NuevoPerfilForm,
    sesion: Option<SesionActiva>,
    toast: Option<ToastMsg>,
    dirty: bool,
    dirty_since: Option<Instant>,
    fecha_hoy: String,
    dia_hoy_idx: usize,
    ultimo_check_fecha: Instant,
    ultimo_check_android: Instant,
    app_started_at: Instant,
    fuentes_listas: bool,
}

impl FitnessGlassApp {
    pub fn from_data_dir(data_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&data_dir);
        let mut data = Self::cargar_datos(&data_dir);
        data.sanitize();

        let (fecha_hoy, dia_hoy_idx) = fecha_hora_local(data.ajustes.zona_horaria_horas);
        let now = Instant::now();

        let idx = data.perfil_activo_idx();
        let onboarding_nombre = if data.perfiles[idx].tiene_nombre_personalizado() {
            data.perfiles[idx].nombre.clone()
        } else {
            String::new()
        };
        let onboarding_objetivo = data.perfiles[idx].objetivo;
        let onboarding_nivel = data.perfiles[idx].nivel;
        let mostrar_splash = data.ajustes.onboarding_completado && data.ajustes.mostrar_bienvenida;

        Self {
            data_dir,
            data,
            tab: Tab::Inicio,
            tab_entered_at: now,
            dock_anim_idx: 0.0,
            dia_seleccionado: dia_hoy_idx,
            dia_entreno_sel: dia_hoy_idx,
            filtro_categoria: None,
            mostrar_inactivos_dia: false,
            ej_expandido_id: None,
            logo_tex: None,
            avatar_cache: HashMap::new(),
            crop_state: None,
            esperando_galeria: false,
            esperando_texto: false,
            onboarding_nombre,
            onboarding_objetivo,
            onboarding_nivel,
            onboarding_error: None,
            onboarding_opened_at: now,
            mostrar_splash,
            splash_started_at: now,
            confirm_reset_abierto: false,
            confirm_reset_at: now,
            confirm_del_perfil: None,
            nuevo_ej: NuevoEjercicioForm::default(),
            nuevo_perfil: NuevoPerfilForm::default(),
            sesion: None,
            toast: None,
            dirty: false,
            dirty_since: None,
            fecha_hoy,
            dia_hoy_idx,
            ultimo_check_fecha: now,
            ultimo_check_android: now,
            app_started_at: now,
            fuentes_listas: false,
        }
    }

    fn cargar_datos(data_dir: &Path) -> AppData {
        let principal = data_dir.join(DATA_FILE);
        if let Ok(raw) = fs::read_to_string(&principal) {
            if let Ok(parsed) = serde_json::from_str::<AppData>(&raw) {
                return parsed;
            }
        }
        for legacy in LEGACY_FILES {
            let p = data_dir.join(legacy);
            if let Ok(raw) = fs::read_to_string(&p) {
                if let Ok(mut parsed) = serde_json::from_str::<AppData>(&raw) {
                    // Respeta los datos migrados sin volver a pedir onboarding si ya tenía nombre
                    if parsed
                        .perfiles
                        .iter()
                        .any(|pf| pf.tiene_nombre_personalizado() || pf.avatar_path.is_some())
                    {
                        parsed.ajustes.onboarding_completado = true;
                    }
                    return parsed;
                }
            }
        }
        crate::data::datos_iniciales()
    }

    fn guardar_datos_atomico(&mut self) {
        let json = match serde_json::to_string_pretty(&self.data) {
            Ok(s) => s,
            Err(e) => {
                self.toast(format!("Error al preparar datos: {e}"), true);
                return;
            }
        };
        let _ = fs::create_dir_all(&self.data_dir);
        let tmp_path = self.data_dir.join(DATA_TMP);
        let final_path = self.data_dir.join(DATA_FILE);

        let write_ok = (|| -> std::io::Result<()> {
            use std::io::Write;
            let mut f = fs::File::create(&tmp_path)?;
            f.write_all(json.as_bytes())?;
            f.flush()?;
            f.sync_all()?;
            Ok(())
        })();

        if let Err(e) = write_ok {
            self.toast(format!("No se pudo guardar: {e}"), true);
            return;
        }
        if let Err(e) = fs::rename(&tmp_path, &final_path) {
            let _ = fs::copy(&tmp_path, &final_path);
            let _ = fs::remove_file(&tmp_path);
            if !final_path.exists() {
                self.toast(format!("Error al finalizar guardado: {e}"), true);
                return;
            }
        }
        self.dirty = false;
        self.dirty_since = None;
    }

    fn marcar_sucio(&mut self) {
        self.dirty = true;
        self.dirty_since = Some(Instant::now());
    }

    fn maybe_autosave(&mut self) {
        if self.dirty {
            if let Some(t) = self.dirty_since {
                if t.elapsed().as_secs_f32() >= AUTOSAVE_DELAY_SECS {
                    self.guardar_datos_atomico();
                }
            }
        }
    }

    fn anim_prog(&self, started: Instant, dur_secs: f32) -> f32 {
        if !self.data.ajustes.animaciones_fluidas || dur_secs <= 0.001 {
            return 1.0;
        }
        (started.elapsed().as_secs_f32() / dur_secs).clamp(0.0, 1.0)
    }

    fn toast(&mut self, texto: impl Into<String>, es_error: bool) {
        self.toast = Some(ToastMsg {
            texto: texto.into(),
            es_error,
            creado_at: Instant::now(),
            duracion: if es_error { 3.6 } else { 2.4 },
        });
    }

    fn cambiar_tab(&mut self, nueva: Tab) {
        if self.tab != nueva {
            self.tab = nueva;
            self.tab_entered_at = Instant::now();
            self.confirm_del_perfil = None;
        }
    }

    fn solicitar_texto(&mut self, target: TextTarget, titulo: &str, hint: &str, actual: &str) {
        if !android_bridge::es_android() {
            return;
        }
        self.esperando_texto = true;
        if let Err(e) = android_bridge::solicitar_texto_nativo(titulo, hint, actual, &target.to_tag())
        {
            self.esperando_texto = false;
            self.toast(e, true);
        }
    }

    fn solicitar_galeria(&mut self) {
        self.esperando_galeria = true;
        if let Err(e) = android_bridge::solicitar_galeria() {
            self.esperando_galeria = false;
            self.toast(e, true);
        }
    }

    fn poll_android_files(&mut self, ctx: &egui::Context) {
        let ready_txt = self.data_dir.join(PICKED_TEXT_READY);
        if ready_txt.exists() {
            if let Ok(raw) = fs::read_to_string(&ready_txt) {
                let _ = fs::remove_file(&ready_txt);
                self.esperando_texto = false;
                if let Some((tag, val)) = raw.split_once('\n') {
                    self.aplicar_texto_recibido(tag, val);
                }
            }
        }

        let err_avatar = self.data_dir.join(PICKED_AVATAR_ERR);
        if err_avatar.exists() {
            let msg = fs::read_to_string(&err_avatar).unwrap_or_else(|_| "Error al abrir foto.".into());
            let _ = fs::remove_file(&err_avatar);
            self.esperando_galeria = false;
            self.toast(msg.trim(), true);
        }

        let ready_avatar = self.data_dir.join(PICKED_AVATAR_READY);
        if ready_avatar.exists() && self.crop_state.is_none() {
            self.esperando_galeria = false;
            match cargar_preview_foto(ctx, "crop_preview_tex", &ready_avatar, 1024) {
                Some((tex, orig_w, orig_h)) => {
                    self.crop_state = Some(AvatarCropState {
                        source_path: ready_avatar,
                        tex,
                        orig_w,
                        orig_h,
                        zoom: 1.0,
                        cx: 0.5,
                        cy: 0.5,
                        opened_at: Instant::now(),
                    });
                }
                None => {
                    let _ = fs::remove_file(&ready_avatar);
                    self.toast("No se pudo abrir la vista previa de la foto.", true);
                }
            }
        }
    }

    fn aplicar_texto_recibido(&mut self, tag: &str, raw_val: &str) {
        let Some(target) = TextTarget::from_tag(tag) else {
            return;
        };
        let max_len = if matches!(target, TextTarget::NuevoEjDesc) {
            110
        } else {
            MAX_TEXT_LEN
        };
        let limpio = truncar_texto(raw_val, max_len);

        match target {
            TextTarget::OnboardingNombre => {
                self.onboarding_nombre = limpio;
                self.onboarding_error = None;
            }
            TextTarget::EditarPerfilNombre => {
                if limpio.is_empty() {
                    self.toast("El nombre no puede quedar vacío.", true);
                    return;
                }
                let idx = self.data.perfil_activo_idx();
                self.data.perfiles[idx].nombre = limpio;
                self.marcar_sucio();
                self.toast("Nombre actualizado", false);
            }
            TextTarget::NuevoPerfilNombre => {
                self.nuevo_perfil.nombre = limpio;
            }
            TextTarget::EditarRutinaDia(dia_idx) => {
                let idx = self.data.perfil_activo_idx();
                if let Some(pd) = self.data.perfiles[idx].plan_semanal.get_mut(dia_idx) {
                    pd.nombre_rutina = if limpio.is_empty() {
                        "Entreno".into()
                    } else {
                        limpio
                    };
                    self.marcar_sucio();
                }
            }
            TextTarget::NuevoEjNombre => {
                self.nuevo_ej.nombre = limpio;
            }
            TextTarget::NuevoEjDesc => {
                self.nuevo_ej.descripcion = limpio;
            }
        }
    }

    fn sincronizar_avatars(&mut self, ctx: &egui::Context) {
        let mut presentes = Vec::with_capacity(self.data.perfiles.len());
        for perfil in &self.data.perfiles {
            presentes.push(perfil.id);
            match &perfil.avatar_path {
                Some(path_str) if !path_str.is_empty() => {
                    let ya_ok = self
                        .avatar_cache
                        .get(&perfil.id)
                        .map(|(p, _)| p == path_str)
                        .unwrap_or(false);
                    if !ya_ok {
                        let p = PathBuf::from(path_str);
                        if p.exists() {
                            if let Some(tex) = cargar_avatar_circular(
                                ctx,
                                &format!("avatar_perfil_{}_{}", perfil.id, timestamp_ms()),
                                &p,
                            ) {
                                self.avatar_cache
                                    .insert(perfil.id, (path_str.clone(), tex));
                            }
                        } else {
                            self.avatar_cache.remove(&perfil.id);
                        }
                    }
                }
                _ => {
                    self.avatar_cache.remove(&perfil.id);
                }
            }
        }
        self.avatar_cache.retain(|id, _| presentes.contains(id));
    }

    fn avatar_tex_clonado(&self, perfil_id: u32) -> Option<TextureHandle> {
        self.avatar_cache.get(&perfil_id).map(|(_, t)| t.clone())
    }

    fn guardar_recorte_avatar(&mut self, ctx: &egui::Context) {
        let Some(crop) = self.crop_state.take() else {
            return;
        };
        let idx = self.data.perfil_activo_idx();
        let perfil_id = self.data.perfiles[idx].id;
        let viejo_path = self.data.perfiles[idx].avatar_path.clone();

        let dir = self.data_dir.join(AVATARS_DIR);
        let _ = fs::create_dir_all(&dir);
        let destino = dir.join(format!("perfil_{}_{}.png", perfil_id, timestamp_ms()));

        match procesar_y_guardar_avatar_encuadre(&crop.source_path, &destino, crop.zoom, crop.cx, crop.cy) {
            Ok(()) => {
                if let Some(old) = viejo_path {
                    let op = PathBuf::from(old);
                    if op != destino && op.exists() {
                        let _ = fs::remove_file(op);
                    }
                }
                let _ = fs::remove_file(&crop.source_path);
                let path_str = destino.to_string_lossy().to_string();
                self.data.perfiles[idx].avatar_path = Some(path_str.clone());
                self.avatar_cache.remove(&perfil_id);
                if let Some(tex) = cargar_avatar_circular(
                    ctx,
                    &format!("avatar_perfil_{}_{}", perfil_id, timestamp_ms()),
                    &destino,
                ) {
                    self.avatar_cache.insert(perfil_id, (path_str, tex));
                }
                self.guardar_datos_atomico();
                self.toast("Foto de perfil guardada", false);
            }
            Err(e) => {
                let _ = fs::remove_file(&crop.source_path);
                self.toast(e, true);
            }
        }
    }

    fn quitar_avatar_perfil(&mut self, perfil_id: u32) {
        if let Some(p) = self.data.perfiles.iter_mut().find(|pf| pf.id == perfil_id) {
            if let Some(old) = p.avatar_path.take() {
                let _ = fs::remove_file(old);
            }
            self.avatar_cache.remove(&perfil_id);
            self.guardar_datos_atomico();
            self.toast("Foto de perfil eliminada", false);
        }
    }

    fn iniciar_entreno(&mut self, dia_idx: usize) {
        let idx = self.data.perfil_activo_idx();
        let pd = &self.data.perfiles[idx].plan_semanal[dia_idx.min(6)];
        let ids: Vec<u32> = pd.ejercicio_ids.clone();
        if ids.is_empty() {
            self.toast("Este día no tiene ejercicios. Añádelos en Días.", true);
            return;
        }
        let rutina_nombre = if pd.nombre_rutina.trim().is_empty() {
            DIAS_LARGO[dia_idx.min(6)].to_owned()
        } else {
            pd.nombre_rutina.clone()
        };
        let now = Instant::now();
        self.sesion = Some(SesionActiva {
            dia_idx: dia_idx.min(6),
            rutina_nombre,
            ejercicio_ids: ids,
            indice_actual: 0,
            serie_actual: 1,
            en_descanso: false,
            descanso_total: self.data.ajustes.descanso_default_secs,
            descanso_restante: 0.0,
            pausado: false,
            series_completadas_total: 0,
            ejercicios_completados_total: 0,
            iniciada_at: now,
            ultimo_tick: now,
        });
        self.cambiar_tab(Tab::Entreno);
    }

    fn config_ejercicio_actual(&self, ej_id: u32) -> (u32, u32, u32) {
        let idx = self.data.perfil_activo_idx();
        self.data.perfiles[idx]
            .ejercicios
            .iter()
            .find(|c| c.ejercicio_id == ej_id)
            .map(|c| (c.series, c.valor, c.descanso_secs))
            .unwrap_or((3, 12, self.data.ajustes.descanso_default_secs))
    }

    fn avanzar_serie_entreno(&mut self) {
        let auto_desc = self.data.ajustes.auto_descanso;
        let Some(ref ses) = self.sesion else {
            return;
        };
        let Some(&ej_id) = ses.ejercicio_ids.get(ses.indice_actual) else {
            self.finalizar_entreno(true);
            return;
        };
        let (series_meta, _valor, desc_secs) = self.config_ejercicio_actual(ej_id);

        let mut terminar = false;
        if let Some(ref mut s) = self.sesion {
            s.series_completadas_total += 1;
            if s.serie_actual < series_meta {
                s.serie_actual += 1;
                if auto_desc {
                    s.en_descanso = true;
                    s.descanso_total = desc_secs.max(10);
                    s.descanso_restante = s.descanso_total as f32;
                    s.pausado = false;
                    s.ultimo_tick = Instant::now();
                }
            } else {
                s.ejercicios_completados_total += 1;
                if s.indice_actual + 1 < s.ejercicio_ids.len() {
                    s.indice_actual += 1;
                    s.serie_actual = 1;
                    if auto_desc {
                        s.en_descanso = true;
                        s.descanso_total = desc_secs.max(10);
                        s.descanso_restante = s.descanso_total as f32;
                        s.pausado = false;
                        s.ultimo_tick = Instant::now();
                    }
                } else {
                    terminar = true;
                }
            }
        }
        if terminar {
            self.finalizar_entreno(true);
        }
    }

    fn saltar_descanso(&mut self) {
        if let Some(ref mut s) = self.sesion {
            s.en_descanso = false;
            s.descanso_restante = 0.0;
            s.pausado = false;
        }
    }

    fn ajustar_descanso_entreno(&mut self, delta: i32) {
        if let Some(ref mut s) = self.sesion {
            let nuevo = (s.descanso_restante as i32 + delta).clamp(5, 300) as f32;
            s.descanso_restante = nuevo;
            if nuevo > s.descanso_total as f32 {
                s.descanso_total = nuevo as u32;
            }
        }
    }

    fn finalizar_entreno(&mut self, guardar_en_historial: bool) {
        let Some(s) = self.sesion.take() else {
            return;
        };
        if guardar_en_historial && s.series_completadas_total > 0 {
            let duracion_mins = (s.iniciada_at.elapsed().as_secs() / 60).max(1) as u32;
            let ej_hechos = if s.ejercicios_completados_total > 0 {
                s.ejercicios_completados_total
            } else {
                1
            };
            let idx = self.data.perfil_activo_idx();
            self.data.perfiles[idx].historial.insert(
                0,
                RegistroSesion {
                    fecha: self.fecha_hoy.clone(),
                    dia_nombre: DIAS_LARGO[s.dia_idx.min(6)].to_owned(),
                    rutina: s.rutina_nombre,
                    ejercicios_hechos: ej_hechos,
                    series_totales: s.series_completadas_total,
                    duracion_mins,
                },
            );
            self.data.perfiles[idx].historial.truncate(60);
            self.guardar_datos_atomico();
            self.toast("Entrenamiento guardado en el historial", false);
        } else {
            self.toast("Sesión cerrada", false);
        }
        self.cambiar_tab(Tab::Inicio);
    }

    fn tick_temporizador(&mut self, ctx: &egui::Context) {
        let mut descanso_terminado = false;
        if let Some(ref mut s) = self.sesion {
            let now = Instant::now();
            let dt = now.duration_since(s.ultimo_tick).as_secs_f32().min(0.5);
            s.ultimo_tick = now;
            if s.en_descanso && !s.pausado {
                s.descanso_restante -= dt;
                if s.descanso_restante <= 0.0 {
                    s.en_descanso = false;
                    s.descanso_restante = 0.0;
                    descanso_terminado = true;
                }
                ctx.request_repaint_after(Duration::from_millis(50));
            }
        }
        if descanso_terminado {
            self.toast("Descanso terminado — ¡Siguiente serie!", false);
        }
    }

    fn resetear_todo(&mut self) {
        let av_dir = self.data_dir.join(AVATARS_DIR);
        if av_dir.exists() {
            let _ = fs::remove_dir_all(&av_dir);
        }
        self.avatar_cache.clear();
        self.sesion = None;
        self.crop_state = None;
        self.confirm_reset_abierto = false;
        self.confirm_del_perfil = None;
        self.nuevo_ej = NuevoEjercicioForm::default();
        self.nuevo_perfil = NuevoPerfilForm::default();
        self.data = crate::data::datos_iniciales();
        self.data.sanitize();
        self.onboarding_nombre.clear();
        self.onboarding_objetivo = ObjetivoPersona::Fuerza;
        self.onboarding_nivel = NivelPersona::Intermedio;
        self.onboarding_error = None;
        self.onboarding_opened_at = Instant::now();
        self.mostrar_splash = false;
        self.tab = Tab::Inicio;
        self.tab_entered_at = Instant::now();
        self.guardar_datos_atomico();
        self.toast("Datos restablecidos", false);
    }

    fn completar_onboarding(&mut self) {
        let nombre = self.onboarding_nombre.trim().to_owned();
        if nombre.is_empty() {
            self.onboarding_error = Some("Escribe tu nombre para continuar.".into());
            return;
        }
        let idx = self.data.perfil_activo_idx();
        self.data.perfiles[idx].nombre = nombre;
        self.data.perfiles[idx].objetivo = self.onboarding_objetivo;
        self.data.perfiles[idx].nivel = self.onboarding_nivel;
        self.data.ajustes.onboarding_completado = true;
        self.onboarding_error = None;
        self.tab = Tab::Inicio;
        self.tab_entered_at = Instant::now();
        self.guardar_datos_atomico();
        let saludo = format!("¡Bienvenido, {}!", self.data.perfiles[idx].nombre);
        self.toast(saludo, false);
    }

    fn render_splash(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, pal: &Palette) {
        let elapsed = self.splash_started_at.elapsed().as_secs_f32();
        let total_dur = if self.data.ajustes.animaciones_fluidas {
            SPLASH_DURATION_SECS
        } else {
            0.35
        };
        if elapsed >= total_dur {
            self.mostrar_splash = false;
            self.tab_entered_at = Instant::now();
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(16));

        let t_logo = ease_out_back((elapsed / 0.55).clamp(0.0, 1.0));
        let t_title = ease_out_cubic(((elapsed - 0.18) / 0.45).clamp(0.0, 1.0));
        let t_sub = ease_out_cubic(((elapsed - 0.42) / 0.45).clamp(0.0, 1.0));
        let fade_out = if elapsed > total_dur - 0.35 {
            1.0 - ((elapsed - (total_dur - 0.35)) / 0.35).clamp(0.0, 1.0)
        } else {
            1.0
        };

        let rect = ui.max_rect();
        let center = rect.center() - egui::vec2(0.0, 26.0);
        let painter = ui.painter();

        let logo_size = 96.0 * (0.65 + 0.35 * t_logo);
        let logo_center = center - egui::vec2(0.0, 68.0);
        dibujar_logo(painter, self.logo_tex.as_ref(), logo_center, logo_size, pal);

        let a_title = (255.0 * t_title * fade_out) as u8;
        let title_col = Color32::from_rgba_unmultiplied(
            pal.text_primary.r(),
            pal.text_primary.g(),
            pal.text_primary.b(),
            a_title,
        );
        let title_pos = egui::pos2(center.x, center.y + 12.0 + (1.0 - t_title) * 14.0);
        painter.text(
            snap_pos(painter, title_pos),
            Align2::CENTER_CENTER,
            "Bienvenido a Fitness Glass",
            font_bold(pal.fs(24.0)),
            title_col,
        );

        let idx = self.data.perfil_activo_idx();
        let perfil = &self.data.perfiles[idx];
        if perfil.tiene_nombre_personalizado() {
            let av_tex = self.avatar_tex_clonado(perfil.id);
            let av_pos = egui::pos2(center.x, center.y + 68.0 + (1.0 - t_sub) * 16.0);
            if t_sub > 0.1 {
                dibujar_avatar_perfil(
                    painter,
                    av_pos,
                    24.0 * t_sub,
                    perfil.avatar_color_idx,
                    &perfil.nombre,
                    av_tex.as_ref(),
                    pal.es_claro,
                );
                let a_sub = (255.0 * t_sub * fade_out) as u8;
                let sub_col = Color32::from_rgba_unmultiplied(
                    pal.accent.r(),
                    pal.accent.g(),
                    pal.accent.b(),
                    a_sub,
                );
                painter.text(
                    snap_pos(painter, av_pos + egui::vec2(0.0, 42.0)),
                    Align2::CENTER_CENTER,
                    &perfil.nombre,
                    font_bold(pal.fs(16.0)),
                    sub_col,
                );
            }
        }
    }

    fn render_onboarding(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, pal: &Palette) {
        let t_in = self.anim_prog(self.onboarding_opened_at, 0.55);
        if t_in < 1.0 {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        let ease = ease_out_cubic(t_in);
        let top_pad = self.data.ajustes.margen_superior + 14.0;
        let bot_pad = self.data.ajustes.margen_inferior + 16.0;

        let idx = self.data.perfil_activo_idx();
        let perfil_id = self.data.perfiles[idx].id;
        let av_idx = self.data.perfiles[idx].avatar_color_idx;
        let tiene_foto = self.data.perfiles[idx].avatar_path.is_some();
        let av_tex = self.avatar_tex_clonado(perfil_id);

        let mut accion_galeria = false;
        let mut accion_quitar_foto = false;
        let mut accion_editar_nombre = false;
        let mut accion_comenzar = false;
        let mut accion_omitir = false;

        ui.push_id("onboarding_scroll", |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(top_pad + (1.0 - ease) * 18.0);
                    egui::Frame::none()
                        .inner_margin(Margin::symmetric(18.0, 0.0))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                let logo_sz = 64.0 * (0.8 + 0.2 * ease_out_back(t_in));
                                let (lr, _) = ui.allocate_exact_size(
                                    Vec2::splat(logo_sz + 6.0),
                                    Sense::hover(),
                                );
                                dibujar_logo(
                                    ui.painter(),
                                    self.logo_tex.as_ref(),
                                    lr.center(),
                                    logo_sz,
                                    pal,
                                );
                                ui.add_space(10.0);
                                ui.label(rich_bold(
                                    "Bienvenido a Fitness Glass",
                                    pal.fs(23.0),
                                    pal.text_primary,
                                ));
                                ui.add_space(4.0);
                                ui.label(rich_reg(
                                    "Personaliza tu perfil para empezar a entrenar.",
                                    pal.fs(13.0),
                                    pal.text_secondary,
                                ));
                            });

                            ui.add_space(20.0);

                            glass_card(ui, pal, 22.0, egui::vec2(18.0, 20.0), |ui| {
                                ui.vertical_centered(|ui| {
                                    ui.label(rich_bold(
                                        "Tu foto de perfil",
                                        pal.fs(14.0),
                                        pal.text_primary,
                                    ));
                                    ui.add_space(12.0);

                                    let (av_rect, av_resp) = ui.allocate_exact_size(
                                        Vec2::splat(110.0),
                                        Sense::click(),
                                    );
                                    let nom_preview = if self.onboarding_nombre.trim().is_empty() {
                                        "A"
                                    } else {
                                        self.onboarding_nombre.trim()
                                    };
                                    dibujar_avatar_perfil(
                                        ui.painter(),
                                        av_rect.center(),
                                        50.0,
                                        av_idx,
                                        nom_preview,
                                        av_tex.as_ref(),
                                        pal.es_claro,
                                    );
                                    let badge_c = egui::pos2(
                                        av_rect.right() - 18.0,
                                        av_rect.bottom() - 18.0,
                                    );
                                    ui.painter().circle_filled(badge_c, 15.0, pal.accent);
                                    dibujar_icono(
                                        ui.painter(),
                                        badge_c,
                                        15.0,
                                        Icono::Imagen,
                                        pal.on_accent,
                                    );
                                    if av_resp.clicked() {
                                        accion_galeria = true;
                                    }

                                    ui.add_space(12.0);
                                    ui.horizontal(|ui| {
                                        let w_tot = ui.available_width();
                                        if tiene_foto {
                                            let w_btn = (w_tot - 10.0) * 0.62;
                                            if boton_pill(ui, pal, "Cambiar foto", 36.0, w_btn, false)
                                                .clicked()
                                            {
                                                accion_galeria = true;
                                            }
                                            ui.add_space(8.0);
                                            let w_q = (w_tot - 10.0) * 0.38;
                                            if boton_peligro(ui, pal, "Quitar", 36.0, w_q, false)
                                                .clicked()
                                            {
                                                accion_quitar_foto = true;
                                            }
                                        } else if boton_pill(
                                            ui,
                                            pal,
                                            "Elegir foto de galería",
                                            38.0,
                                            w_tot.min(220.0),
                                            false,
                                        )
                                        .clicked()
                                        {
                                            accion_galeria = true;
                                        }
                                    });
                                    if self.esperando_galeria {
                                        ui.add_space(6.0);
                                        ui.label(rich_reg(
                                            "Abriendo galería...",
                                            pal.fs(12.0),
                                            pal.accent,
                                        ));
                                    }
                                });

                                ui.add_space(20.0);
                                ui.label(rich_bold("Tu nombre", pal.fs(14.0), pal.text_primary));
                                ui.add_space(6.0);

                                if android_bridge::es_android() {
                                    let mostrado = if self.onboarding_nombre.trim().is_empty() {
                                        "Ej. Alex"
                                    } else {
                                        self.onboarding_nombre.trim()
                                    };
                                    let es_hint = self.onboarding_nombre.trim().is_empty();
                                    let (rect, resp) = ui.allocate_exact_size(
                                        egui::vec2(ui.available_width(), 46.0),
                                        Sense::click(),
                                    );
                                    let rim = if self.onboarding_error.is_some() {
                                        pal.danger
                                    } else if resp.is_pointer_button_down_on() {
                                        pal.accent
                                    } else {
                                        pal.glass_rim_side
                                    };
                                    ui.painter().rect_filled(
                                        rect,
                                        Rounding::same(14.0),
                                        pal.input_fill,
                                    );
                                    ui.painter().rect_stroke(
                                        rect,
                                        Rounding::same(14.0),
                                        Stroke::new(1.1, rim),
                                    );
                                    ui.painter().text(
                                        snap_pos(
                                            ui.painter(),
                                            egui::pos2(rect.left() + 14.0, rect.center().y),
                                        ),
                                        Align2::LEFT_CENTER,
                                        mostrado,
                                        font_reg(pal.fs(15.0)),
                                        if es_hint {
                                            pal.text_muted
                                        } else {
                                            pal.text_primary
                                        },
                                    );
                                    dibujar_icono(
                                        ui.painter(),
                                        egui::pos2(rect.right() - 22.0, rect.center().y),
                                        17.0,
                                        Icono::Editar,
                                        pal.accent,
                                    );
                                    if resp.clicked() {
                                        accion_editar_nombre = true;
                                    }
                                } else {
                                    let te = egui::TextEdit::singleline(&mut self.onboarding_nombre)
                                        .hint_text("Ej. Alex")
                                        .desired_width(ui.available_width())
                                        .margin(Margin::symmetric(12.0, 10.0));
                                    if ui.add(te).changed() {
                                        self.onboarding_error = None;
                                    }
                                }

                                if let Some(err) = &self.onboarding_error {
                                    ui.add_space(6.0);
                                    ui.label(rich_med(err, pal.fs(12.0), pal.danger));
                                }

                                ui.add_space(18.0);
                                ui.label(rich_bold("Objetivo", pal.fs(13.0), pal.text_secondary));
                                ui.add_space(6.0);
                                let objs = ObjetivoPersona::todos();
                                let w_obj = (ui.available_width() - 6.0 * 3.0) / 4.0;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    for o in objs {
                                        if boton_pill(
                                            ui,
                                            pal,
                                            o.nombre(),
                                            32.0,
                                            w_obj,
                                            self.onboarding_objetivo == o,
                                        )
                                        .clicked()
                                        {
                                            self.onboarding_objetivo = o;
                                        }
                                    }
                                });

                                ui.add_space(14.0);
                                ui.label(rich_bold("Nivel", pal.fs(13.0), pal.text_secondary));
                                ui.add_space(6.0);
                                let nivs = NivelPersona::todos();
                                let w_niv = (ui.available_width() - 6.0 * 2.0) / 3.0;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    for n in nivs {
                                        if boton_pill(
                                            ui,
                                            pal,
                                            n.nombre(),
                                            32.0,
                                            w_niv,
                                            self.onboarding_nivel == n,
                                        )
                                        .clicked()
                                        {
                                            self.onboarding_nivel = n;
                                        }
                                    }
                                });
                            });

                            ui.add_space(18.0);
                            if boton_cristal(ui, pal, "Comenzar", 48.0, ui.available_width(), true)
                                .clicked()
                            {
                                accion_comenzar = true;
                            }
                            ui.add_space(10.0);
                            ui.vertical_centered(|ui| {
                                let (r_om, resp_om) = ui.allocate_exact_size(
                                    egui::vec2(160.0, 32.0),
                                    Sense::click(),
                                );
                                ui.painter().text(
                                    snap_pos(ui.painter(), r_om.center()),
                                    Align2::CENTER_CENTER,
                                    "Configurar después",
                                    font_reg(pal.fs(13.0)),
                                    pal.text_muted,
                                );
                                if resp_om.clicked() {
                                    accion_omitir = true;
                                }
                            });
                            ui.add_space(bot_pad);
                        });
                });
        });

        if accion_galeria {
            self.solicitar_galeria();
        }
        if accion_quitar_foto {
            self.quitar_avatar_perfil(perfil_id);
        }
        if accion_editar_nombre {
            let actual = self.onboarding_nombre.clone();
            self.solicitar_texto(
                TextTarget::OnboardingNombre,
                "Tu nombre",
                "Ej. Alex",
                &actual,
            );
        }
        if accion_comenzar {
            self.completar_onboarding();
        }
        if accion_omitir {
            self.data.ajustes.onboarding_completado = true;
            self.guardar_datos_atomico();
            self.tab_entered_at = Instant::now();
        }
    }
}

impl eframe::App for FitnessGlassApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.fuentes_listas {
            configurar_fuentes(ctx);
            self.logo_tex = cargar_textura_logo(ctx);
            self.fuentes_listas = true;
        }

        if self.ultimo_check_fecha.elapsed() >= Duration::from_secs(30) {
            let (f, d) = fecha_hora_local(self.data.ajustes.zona_horaria_horas);
            self.fecha_hoy = f;
            self.dia_hoy_idx = d;
            self.ultimo_check_fecha = Instant::now();
        }

        if self.ultimo_check_android.elapsed() >= Duration::from_millis(120) {
            self.poll_android_files(ctx);
            self.ultimo_check_android = Instant::now();
        }
        if self.esperando_galeria || self.esperando_texto {
            ctx.request_repaint_after(Duration::from_millis(180));
        }

        self.sincronizar_avatars(ctx);
        self.tick_temporizador(ctx);
        self.maybe_autosave();

        if let Some(ref t) = self.toast {
            if t.creado_at.elapsed().as_secs_f32() >= t.duracion {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(32));
            }
        }

        let pal = Palette::from_ajustes(&self.data.ajustes);
        aplicar_estilo_global(ctx, &pal);

        if self.data.ajustes.fondo_animado {
            ctx.request_repaint_after(Duration::from_millis(60));
        }

        let now_secs = self.app_started_at.elapsed().as_secs_f64();

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let full_rect = ui.max_rect();
                dibujar_fondo_solido(
                    ui.painter(),
                    full_rect,
                    now_secs,
                    &pal,
                    self.data.ajustes.fondo_animado,
                );

                if self.mostrar_splash {
                    self.render_splash(ctx, ui, &pal);
                    return;
                }

                if !self.data.ajustes.onboarding_completado {
                    self.render_onboarding(ctx, ui, &pal);
                    return;
                }

                let top_pad = self.data.ajustes.margen_superior;
                let bot_pad = self.data.ajustes.margen_inferior;
                let dock_h = 62.0;
                let dock_bottom_gap = 12.0 + bot_pad;
                let content_bottom_reserve = dock_h + dock_bottom_gap + 14.0;

                // Animación suave al cambiar de pestaña
                let t_tab = self.anim_prog(self.tab_entered_at, 0.28);
                if t_tab < 1.0 {
                    ctx.request_repaint_after(Duration::from_millis(16));
                }
                let slide_y = (1.0 - ease_out_cubic(t_tab)) * 12.0;

                let content_rect = Rect::from_min_max(
                    egui::pos2(full_rect.left(), full_rect.top() + top_pad),
                    egui::pos2(full_rect.right(), full_rect.bottom() - content_bottom_reserve),
                );

                ui.allocate_ui_at_rect(
                    content_rect.translate(egui::vec2(0.0, slide_y)),
                    |ui| {
                        self.render_header(ui, &pal);
                        ui.add_space(6.0);
                        match self.tab {
                            Tab::Inicio => self.render_tab_inicio(ui, &pal),
                            Tab::Dias => self.render_tab_dias(ui, &pal),
                            Tab::Ejercicios => self.render_tab_ejercicios(ui, &pal),
                            Tab::Entreno => self.render_tab_entreno(ui, &pal, now_secs),
                            Tab::Ajustes => self.render_tab_ajustes(ui, &pal),
                        }
                    },
                );

                self.render_dock(ctx, ui, full_rect, dock_h, dock_bottom_gap, &pal);
            });

        if self.crop_state.is_some() {
            self.render_modal_crop_avatar(ctx, &pal);
        } else if self.confirm_reset_abierto {
            self.render_modal_confirm_reset(ctx, &pal);
        } else if self.nuevo_ej.abierto {
            self.render_modal_nuevo_ejercicio(ctx, &pal);
        } else if self.nuevo_perfil.abierto {
            self.render_modal_nuevo_perfil(ctx, &pal);
        }

        if self.toast.is_some() {
            self.render_toast(ctx, &pal);
        }
    }
}

impl FitnessGlassApp {
    fn render_header(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let idx = self.data.perfil_activo_idx();
        let perfil_id = self.data.perfiles[idx].id;
        let perfil_nombre = self.data.perfiles[idx].nombre.clone();
        let perfil_av_idx = self.data.perfiles[idx].avatar_color_idx;
        let av_tex = self.avatar_tex_clonado(perfil_id);

        let mut ir_ajustes = false;
        egui::Frame::none()
            .inner_margin(Margin::symmetric(16.0, 6.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (lr, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    dibujar_logo(ui.painter(), self.logo_tex.as_ref(), lr.center(), 28.0, pal);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(rich_bold("Fitness Glass", pal.fs(16.0), pal.text_primary));
                        ui.label(rich_reg(
                            format!("{} · {}", DIAS_LARGO[self.dia_hoy_idx], self.fecha_hoy),
                            pal.fs(11.0),
                            pal.text_muted,
                        ));
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (av_r, av_resp) =
                            ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
                        dibujar_avatar_perfil(
                            ui.painter(),
                            av_r.center(),
                            17.0,
                            perfil_av_idx,
                            &perfil_nombre,
                            av_tex.as_ref(),
                            pal.es_claro,
                        );
                        if av_resp.clicked() {
                            ir_ajustes = true;
                        }
                    });
                });
            });

        if ir_ajustes {
            self.cambiar_tab(Tab::Ajustes);
        }
    }

    fn render_tab_inicio(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let idx = self.data.perfil_activo_idx();
        let perfil = &self.data.perfiles[idx];
        let nombre_saludo = if perfil.tiene_nombre_personalizado() {
            format!("Hola, {}", perfil.nombre)
        } else {
            "Hola".to_owned()
        };
        let dias_activos = perfil.dias_activos();
        let ej_activos = perfil.ejercicios_activos();
        let total_series = perfil.total_series_historial();
        let total_mins = perfil.total_minutos_historial();
        let plan_hoy = perfil.plan_semanal[self.dia_hoy_idx].clone();
        let historial: Vec<RegistroSesion> = perfil.historial.iter().take(6).cloned().collect();
        let hay_sesion = self.sesion.is_some();

        let mut accion_iniciar_hoy = false;
        let mut accion_ir_entreno = false;
        let mut accion_ir_dias = false;

        ui.push_id("scroll_inicio", |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::none()
                        .inner_margin(Margin::symmetric(16.0, 4.0))
                        .show(ui, |ui| {
                            ui.label(rich_bold(&nombre_saludo, pal.fs(24.0), pal.text_primary));
                            ui.label(rich_reg(
                                "Resumen de tu plan y actividad reciente.",
                                pal.fs(13.0),
                                pal.text_secondary,
                            ));
                            ui.add_space(12.0);

                            glass_card_hero(ui, pal, 20.0, egui::vec2(16.0, 16.0), |ui| {
                                ui.horizontal(|ui| {
                                    badge_pill(
                                        ui,
                                        pal,
                                        if plan_hoy.activo { "HOY" } else { "DESCANSO" },
                                        if plan_hoy.activo {
                                            pal.accent
                                        } else {
                                            pal.text_secondary
                                        },
                                        if plan_hoy.activo {
                                            pal.accent_glow
                                        } else {
                                            pal.pill_idle_bg
                                        },
                                    );
                                    ui.add_space(6.0);
                                    ui.label(rich_bold(
                                        DIAS_LARGO[self.dia_hoy_idx],
                                        pal.fs(14.0),
                                        pal.text_primary,
                                    ));
                                });
                                ui.add_space(8.0);
                                let titulo_hoy = if plan_hoy.activo {
                                    &plan_hoy.nombre_rutina
                                } else {
                                    "Día de recuperación"
                                };
                                ui.label(rich_bold(titulo_hoy, pal.fs(20.0), pal.text_primary));
                                ui.add_space(4.0);
                                let desc_hoy = if plan_hoy.activo {
                                    format!(
                                        "{} ejercicios programados para hoy.",
                                        plan_hoy.ejercicio_ids.len()
                                    )
                                } else {
                                    "Puedes descansar o elegir otro día en Días.".to_owned()
                                };
                                ui.label(rich_reg(desc_hoy, pal.fs(13.0), pal.text_secondary));
                                ui.add_space(12.0);

                                if hay_sesion {
                                    if boton_cristal(
                                        ui,
                                        pal,
                                        "Volver al entreno activo",
                                        44.0,
                                        ui.available_width(),
                                        true,
                                    )
                                    .clicked()
                                    {
                                        accion_ir_entreno = true;
                                    }
                                } else if plan_hoy.activo && !plan_hoy.ejercicio_ids.is_empty() {
                                    if boton_cristal(
                                        ui,
                                        pal,
                                        "Empezar entrenamiento",
                                        44.0,
                                        ui.available_width(),
                                        true,
                                    )
                                    .clicked()
                                    {
                                        accion_iniciar_hoy = true;
                                    }
                                } else if boton_pill(
                                    ui,
                                    pal,
                                    "Configurar rutina de hoy",
                                    42.0,
                                    ui.available_width(),
                                    false,
                                )
                                .clicked()
                                {
                                    accion_ir_dias = true;
                                }
                            });

                            ui.add_space(12.0);
                            let w_half = (ui.available_width() - 10.0) * 0.5;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                ui.allocate_ui(egui::vec2(w_half, 78.0), |ui| {
                                    glass_card(ui, pal, 16.0, egui::vec2(14.0, 12.0), |ui| {
                                        ui.label(rich_bold(
                                            format!("{dias_activos}/7"),
                                            pal.fs(22.0),
                                            pal.accent,
                                        ));
                                        ui.label(rich_reg(
                                            "Días activos",
                                            pal.fs(12.0),
                                            pal.text_secondary,
                                        ));
                                    });
                                });
                                ui.allocate_ui(egui::vec2(w_half, 78.0), |ui| {
                                    glass_card(ui, pal, 16.0, egui::vec2(14.0, 12.0), |ui| {
                                        ui.label(rich_bold(
                                            format!("{ej_activos}"),
                                            pal.fs(22.0),
                                            pal.text_primary,
                                        ));
                                        ui.label(rich_reg(
                                            "Ejercicios activos",
                                            pal.fs(12.0),
                                            pal.text_secondary,
                                        ));
                                    });
                                });
                            });

                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                ui.allocate_ui(egui::vec2(w_half, 78.0), |ui| {
                                    glass_card(ui, pal, 16.0, egui::vec2(14.0, 12.0), |ui| {
                                        ui.label(rich_bold(
                                            format!("{total_series}"),
                                            pal.fs(22.0),
                                            pal.text_primary,
                                        ));
                                        ui.label(rich_reg(
                                            "Series totales",
                                            pal.fs(12.0),
                                            pal.text_secondary,
                                        ));
                                    });
                                });
                                ui.allocate_ui(egui::vec2(w_half, 78.0), |ui| {
                                    glass_card(ui, pal, 16.0, egui::vec2(14.0, 12.0), |ui| {
                                        ui.label(rich_bold(
                                            format!("{total_mins} min"),
                                            pal.fs(22.0),
                                            pal.text_primary,
                                        ));
                                        ui.label(rich_reg(
                                            "Tiempo total",
                                            pal.fs(12.0),
                                            pal.text_secondary,
                                        ));
                                    });
                                });
                            });

                            ui.add_space(16.0);
                            ui.label(rich_bold(
                                "Historial reciente",
                                pal.fs(16.0),
                                pal.text_primary,
                            ));
                            ui.add_space(8.0);
                            if historial.is_empty() {
                                glass_card(ui, pal, 16.0, egui::vec2(16.0, 16.0), |ui| {
                                    ui.label(rich_reg(
                                        "Aún no has completado sesiones. Cuando termines un entreno aparecerá aquí.",
                                        pal.fs(13.0),
                                        pal.text_secondary,
                                    ));
                                });
                            } else {
                                for reg in &historial {
                                    glass_card(ui, pal, 16.0, egui::vec2(14.0, 12.0), |ui| {
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.label(rich_bold(
                                                    &reg.rutina,
                                                    pal.fs(14.0),
                                                    pal.text_primary,
                                                ));
                                                ui.label(rich_reg(
                                                    format!("{} · {}", reg.dia_nombre, reg.fecha),
                                                    pal.fs(12.0),
                                                    pal.text_muted,
                                                ));
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    badge_pill(
                                                        ui,
                                                        pal,
                                                        &format!(
                                                            "{} ser · {}m",
                                                            reg.series_totales, reg.duracion_mins
                                                        ),
                                                        pal.accent,
                                                        pal.accent_glow,
                                                    );
                                                },
                                            );
                                        });
                                    });
                                    ui.add_space(8.0);
                                }
                            }
                            ui.add_space(12.0);
                        });
                });
        });

        if accion_iniciar_hoy {
            self.iniciar_entreno(self.dia_hoy_idx);
        }
        if accion_ir_entreno {
            self.cambiar_tab(Tab::Entreno);
        }
        if accion_ir_dias {
            self.dia_seleccionado = self.dia_hoy_idx;
            self.cambiar_tab(Tab::Dias);
        }
    }

    fn render_tab_dias(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let mut dirty = false;
        let mut accion_editar_nombre: Option<(usize, String)> = None;
        let mut accion_iniciar_dia: Option<usize> = None;

        let idx = self.data.perfil_activo_idx();
        let dia = self.dia_seleccionado.min(6);
        let plan_dia = self.data.perfiles[idx].plan_semanal[dia].clone();
        let mut dia_activo = plan_dia.activo;
        let mut ids_en_dia = plan_dia.ejercicio_ids.clone();

        ui.push_id("scroll_dias", |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::none()
                        .inner_margin(Margin::symmetric(16.0, 4.0))
                        .show(ui, |ui| {
                            ui.label(rich_bold("Plan semanal", pal.fs(22.0), pal.text_primary));
                            ui.add_space(10.0);

                            let w_dia = (ui.available_width() - 5.0 * 6.0) / 7.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;
                                for (i, lbl) in DIAS_CORTO.iter().enumerate() {
                                    if boton_pill(
                                        ui,
                                        pal,
                                        lbl,
                                        38.0,
                                        w_dia,
                                        self.dia_seleccionado == i,
                                    )
                                    .clicked()
                                    {
                                        self.dia_seleccionado = i;
                                    }
                                }
                            });

                            ui.add_space(12.0);

                            glass_card(ui, pal, 18.0, egui::vec2(16.0, 14.0), |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(rich_bold(
                                            DIAS_LARGO[dia],
                                            pal.fs(18.0),
                                            pal.text_primary,
                                        ));
                                        ui.label(rich_reg(
                                            if dia_activo {
                                                "Día de entrenamiento"
                                            } else {
                                                "Día de descanso"
                                            },
                                            pal.fs(12.0),
                                            pal.text_secondary,
                                        ));
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if switch_cristal(
                                            ui,
                                            pal,
                                            &mut dia_activo,
                                            self.data.ajustes.animaciones_fluidas,
                                        )
                                        .changed()
                                        {
                                            dirty = true;
                                        }
                                    });
                                });

                                ui.add_space(12.0);
                                ui.label(rich_reg(
                                    "Nombre de la rutina",
                                    pal.fs(12.0),
                                    pal.text_secondary,
                                ));
                                ui.add_space(4.0);
                                if android_bridge::es_android() {
                                    let (rect, resp) = ui.allocate_exact_size(
                                        egui::vec2(ui.available_width(), 42.0),
                                        Sense::click(),
                                    );
                                    ui.painter().rect_filled(
                                        rect,
                                        Rounding::same(12.0),
                                        pal.input_fill,
                                    );
                                    ui.painter().rect_stroke(
                                        rect,
                                        Rounding::same(12.0),
                                        Stroke::new(1.0, pal.glass_rim_side),
                                    );
                                    ui.painter().text(
                                        snap_pos(
                                            ui.painter(),
                                            egui::pos2(rect.left() + 12.0, rect.center().y),
                                        ),
                                        Align2::LEFT_CENTER,
                                        &plan_dia.nombre_rutina,
                                        font_reg(pal.fs(14.0)),
                                        pal.text_primary,
                                    );
                                    dibujar_icono(
                                        ui.painter(),
                                        egui::pos2(rect.right() - 20.0, rect.center().y),
                                        16.0,
                                        Icono::Editar,
                                        pal.accent,
                                    );
                                    if resp.clicked() {
                                        accion_editar_nombre =
                                            Some((dia, plan_dia.nombre_rutina.clone()));
                                    }
                                } else if let Some(pd) =
                                    self.data.perfiles[idx].plan_semanal.get_mut(dia)
                                {
                                    let te = egui::TextEdit::singleline(&mut pd.nombre_rutina)
                                        .desired_width(ui.available_width())
                                        .margin(Margin::symmetric(10.0, 8.0));
                                    if ui.add(te).changed() {
                                        dirty = true;
                                    }
                                }

                                if dia_activo && !ids_en_dia.is_empty() {
                                    ui.add_space(12.0);
                                    if boton_cristal(
                                        ui,
                                        pal,
                                        &format!("Entrenar {} ahora", DIAS_LARGO[dia]),
                                        40.0,
                                        ui.available_width(),
                                        true,
                                    )
                                    .clicked()
                                    {
                                        accion_iniciar_dia = Some(dia);
                                    }
                                }
                            });

                            ui.add_space(14.0);
                            ui.horizontal(|ui| {
                                ui.label(rich_bold(
                                    format!("Ejercicios del día ({})", ids_en_dia.len()),
                                    pal.fs(15.0),
                                    pal.text_primary,
                                ));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let lbl = if self.mostrar_inactivos_dia {
                                        "Ocultar otros"
                                    } else {
                                        "Ver todos"
                                    };
                                    if boton_pill(ui, pal, lbl, 28.0, 106.0, self.mostrar_inactivos_dia)
                                        .clicked()
                                    {
                                        self.mostrar_inactivos_dia = !self.mostrar_inactivos_dia;
                                    }
                                });
                            });
                            ui.add_space(8.0);

                            let catalogo = self.data.catalogo.clone();
                            let mut to_toggle: Option<u32> = None;
                            for ej in &catalogo {
                                let en_dia = ids_en_dia.contains(&ej.id);
                                if !en_dia && !self.mostrar_inactivos_dia {
                                    continue;
                                }
                                let fill = if en_dia {
                                    pal.glass_fill_hero
                                } else {
                                    pal.glass_fill
                                };
                                let border = if en_dia {
                                    pal.accent_line
                                } else {
                                    pal.glass_rim_side
                                };
                                glass_card_custom(
                                    ui,
                                    pal,
                                    fill,
                                    border,
                                    14.0,
                                    egui::vec2(14.0, 10.0),
                                    |ui| {
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.label(rich_bold(
                                                    &ej.nombre,
                                                    pal.fs(14.0),
                                                    pal.text_primary,
                                                ));
                                                ui.label(rich_reg(
                                                    ej.categoria.nombre(),
                                                    pal.fs(11.0),
                                                    pal.text_muted,
                                                ));
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if boton_pill(
                                                        ui,
                                                        pal,
                                                        if en_dia { "Quitar" } else { "Añadir" },
                                                        30.0,
                                                        74.0,
                                                        en_dia,
                                                    )
                                                    .clicked()
                                                    {
                                                        to_toggle = Some(ej.id);
                                                    }
                                                },
                                            );
                                        });
                                    },
                                );
                                ui.add_space(6.0);
                            }

                            if let Some(eid) = to_toggle {
                                if let Some(pos) = ids_en_dia.iter().position(|x| *x == eid) {
                                    ids_en_dia.remove(pos);
                                } else {
                                    ids_en_dia.push(eid);
                                }
                                dirty = true;
                            }
                            ui.add_space(12.0);
                        });
                });
        });

        if dirty {
            self.data.perfiles[idx].plan_semanal[dia].activo = dia_activo;
            self.data.perfiles[idx].plan_semanal[dia].ejercicio_ids = ids_en_dia;
            self.marcar_sucio();
        }
        if let Some((d, actual)) = accion_editar_nombre {
            self.solicitar_texto(
                TextTarget::EditarRutinaDia(d),
                &format!("Rutina de {}", DIAS_LARGO[d]),
                "Ej. Pecho y tríceps",
                &actual,
            );
        }
        if let Some(d) = accion_iniciar_dia {
            self.iniciar_entreno(d);
        }
    }

    fn render_tab_ejercicios(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let idx = self.data.perfil_activo_idx();
        let mut dirty = false;
        let mut abrir_nuevo = false;

        ui.push_id("scroll_ejercicios", |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::none()
                        .inner_margin(Margin::symmetric(16.0, 4.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(rich_bold("Ejercicios", pal.fs(22.0), pal.text_primary));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if boton_cristal(ui, pal, "+ Nuevo", 34.0, 94.0, true).clicked()
                                    {
                                        abrir_nuevo = true;
                                    }
                                });
                            });
                            ui.add_space(10.0);

                            egui::ScrollArea::horizontal()
                                .id_source("cat_chips_scroll")
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        if boton_pill(
                                            ui,
                                            pal,
                                            "Todos",
                                            30.0,
                                            68.0,
                                            self.filtro_categoria.is_none(),
                                        )
                                        .clicked()
                                        {
                                            self.filtro_categoria = None;
                                        }
                                        for cat in CategoriaEjercicio::todos() {
                                            if boton_pill(
                                                ui,
                                                pal,
                                                cat.nombre(),
                                                30.0,
                                                78.0,
                                                self.filtro_categoria == Some(cat),
                                            )
                                            .clicked()
                                            {
                                                self.filtro_categoria = Some(cat);
                                            }
                                        }
                                    });
                                });

                            ui.add_space(12.0);
                            ui.label(rich_reg(
                                "Toca un ejercicio para ajustar series, objetivo y descanso con - / + o deslizando la perilla.",
                                pal.fs(12.0),
                                pal.text_muted,
                            ));
                            ui.add_space(8.0);

                            let anim_on = self.data.ajustes.animaciones_fluidas;
                            let catalogo = self.data.catalogo.clone();

                            for ej in &catalogo {
                                if let Some(fc) = self.filtro_categoria {
                                    if ej.categoria != fc {
                                        continue;
                                    }
                                }
                                let Some(cfg_pos) = self.data.perfiles[idx]
                                    .ejercicios
                                    .iter()
                                    .position(|c| c.ejercicio_id == ej.id)
                                else {
                                    continue;
                                };
                                let expandido = self.ej_expandido_id == Some(ej.id);
                                let cfg = &mut self.data.perfiles[idx].ejercicios[cfg_pos];
                                let unidad = match ej.tipo {
                                    TipoMedida::Repeticiones => "reps",
                                    TipoMedida::TiempoSegs => "seg",
                                };

                                glass_card(ui, pal, 16.0, egui::vec2(14.0, 12.0), |ui| {
                                    ui.horizontal(|ui| {
                                        let (_, click_resp) = ui.allocate_exact_size(
                                            egui::vec2(ui.available_width() - 62.0, 38.0),
                                            Sense::click(),
                                        );
                                        let r_txt = click_resp.rect;
                                        ui.painter().text(
                                            snap_pos(
                                                ui.painter(),
                                                egui::pos2(r_txt.left(), r_txt.top() + 10.0),
                                            ),
                                            Align2::LEFT_CENTER,
                                            &ej.nombre,
                                            font_bold(pal.fs(14.0)),
                                            pal.text_primary,
                                        );
                                        ui.painter().text(
                                            snap_pos(
                                                ui.painter(),
                                                egui::pos2(r_txt.left(), r_txt.top() + 28.0),
                                            ),
                                            Align2::LEFT_CENTER,
                                            format!(
                                                "{} · {}×{} {} · {}s desc.",
                                                ej.categoria.nombre(),
                                                cfg.series,
                                                cfg.valor,
                                                unidad,
                                                cfg.descanso_secs
                                            ),
                                            font_reg(pal.fs(11.0)),
                                            pal.text_secondary,
                                        );
                                        if click_resp.clicked() {
                                            self.ej_expandido_id =
                                                if expandido { None } else { Some(ej.id) };
                                        }
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if switch_cristal(ui, pal, &mut cfg.activo, anim_on)
                                                    .changed()
                                                {
                                                    dirty = true;
                                                }
                                            },
                                        );
                                    });

                                    if expandido {
                                        ui.add_space(10.0);
                                        if !ej.descripcion.trim().is_empty() {
                                            ui.label(rich_reg(
                                                &ej.descripcion,
                                                pal.fs(12.0),
                                                pal.text_muted,
                                            ));
                                            ui.add_space(8.0);
                                        }

                                        // Series
                                        ui.horizontal(|ui| {
                                            ui.label(rich_med(
                                                format!("Series: {}", cfg.series),
                                                pal.fs(13.0),
                                                pal.text_primary,
                                            ));
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if boton_pill(ui, pal, "+", 28.0, 36.0, false)
                                                        .clicked()
                                                    {
                                                        cfg.series = (cfg.series + 1).min(20);
                                                        dirty = true;
                                                    }
                                                    ui.add_space(4.0);
                                                    if boton_pill(ui, pal, "-", 28.0, 36.0, false)
                                                        .clicked()
                                                    {
                                                        cfg.series = cfg.series.saturating_sub(1).max(1);
                                                        dirty = true;
                                                    }
                                                },
                                            );
                                        });
                                        let mut s_f = cfg.series as f32;
                                        if slider_seguro(ui, pal, &mut s_f, 1.0, 20.0, true)
                                            .changed()
                                        {
                                            cfg.series = s_f.round() as u32;
                                            dirty = true;
                                        }

                                        // Repeticiones / Tiempo
                                        ui.add_space(4.0);
                                        let (v_max, v_step) = match ej.tipo {
                                            TipoMedida::Repeticiones => (100.0, 1u32),
                                            TipoMedida::TiempoSegs => (300.0, 5u32),
                                        };
                                        ui.horizontal(|ui| {
                                            ui.label(rich_med(
                                                format!("Objetivo: {} {}", cfg.valor, unidad),
                                                pal.fs(13.0),
                                                pal.text_primary,
                                            ));
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if boton_pill(ui, pal, "+", 28.0, 36.0, false)
                                                        .clicked()
                                                    {
                                                        cfg.valor =
                                                            (cfg.valor + v_step).min(v_max as u32);
                                                        dirty = true;
                                                    }
                                                    ui.add_space(4.0);
                                                    if boton_pill(ui, pal, "-", 28.0, 36.0, false)
                                                        .clicked()
                                                    {
                                                        cfg.valor = cfg
                                                            .valor
                                                            .saturating_sub(v_step)
                                                            .max(1);
                                                        dirty = true;
                                                    }
                                                },
                                            );
                                        });
                                        let mut v_f = cfg.valor as f32;
                                        if slider_seguro(ui, pal, &mut v_f, 1.0, v_max, true)
                                            .changed()
                                        {
                                            cfg.valor = v_f.round() as u32;
                                            dirty = true;
                                        }

                                        // Descanso
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            ui.label(rich_med(
                                                format!("Descanso: {} seg", cfg.descanso_secs),
                                                pal.fs(13.0),
                                                pal.text_primary,
                                            ));
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if boton_pill(ui, pal, "+5", 28.0, 42.0, false)
                                                        .clicked()
                                                    {
                                                        cfg.descanso_secs =
                                                            (cfg.descanso_secs + 5).min(300);
                                                        dirty = true;
                                                    }
                                                    ui.add_space(4.0);
                                                    if boton_pill(ui, pal, "-5", 28.0, 42.0, false)
                                                        .clicked()
                                                    {
                                                        cfg.descanso_secs = cfg
                                                            .descanso_secs
                                                            .saturating_sub(5)
                                                            .max(10);
                                                        dirty = true;
                                                    }
                                                },
                                            );
                                        });
                                        let mut d_f = cfg.descanso_secs as f32;
                                        if slider_seguro(ui, pal, &mut d_f, 10.0, 300.0, true)
                                            .changed()
                                        {
                                            cfg.descanso_secs = ((d_f / 5.0).round() * 5.0) as u32;
                                            dirty = true;
                                        }
                                    }
                                });
                                ui.add_space(8.0);
                            }
                            ui.add_space(12.0);
                        });
                });
        });

        if dirty {
            self.marcar_sucio();
        }
        if abrir_nuevo {
            self.nuevo_ej = NuevoEjercicioForm {
                abierto: true,
                opened_at: Instant::now(),
                ..Default::default()
            };
        }
    }

    fn render_tab_entreno(&mut self, ui: &mut egui::Ui, pal: &Palette, now_secs: f64) {
        let mut accion_iniciar: Option<usize> = None;
        let mut accion_avanzar = false;
        let mut accion_saltar = false;
        let mut accion_toggle_pausa = false;
        let mut accion_delta_desc: i32 = 0;
        let mut accion_terminar = false;

        ui.push_id("scroll_entreno", |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::none()
                        .inner_margin(Margin::symmetric(16.0, 4.0))
                        .show(ui, |ui| {
                            if let Some(ref s) = self.sesion {
                                let ej_id = s
                                    .ejercicio_ids
                                    .get(s.indice_actual)
                                    .copied()
                                    .unwrap_or(0);
                                let ej = self.data.buscar_ejercicio(ej_id).cloned();
                                let (series_meta, valor_meta, _desc_def) =
                                    self.config_ejercicio_actual(ej_id);

                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(rich_bold(
                                            &s.rutina_nombre,
                                            pal.fs(20.0),
                                            pal.text_primary,
                                        ));
                                        ui.label(rich_reg(
                                            format!(
                                                "Ejercicio {} de {}",
                                                s.indice_actual + 1,
                                                s.ejercicio_ids.len()
                                            ),
                                            pal.fs(12.0),
                                            pal.text_secondary,
                                        ));
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if boton_peligro(ui, pal, "Finalizar", 32.0, 88.0, false)
                                            .clicked()
                                        {
                                            accion_terminar = true;
                                        }
                                    });
                                });
                                ui.add_space(14.0);

                                glass_card_hero(ui, pal, 22.0, egui::vec2(16.0, 18.0), |ui| {
                                    ui.vertical_centered(|ui| {
                                        let nombre_ej = ej
                                            .as_ref()
                                            .map(|e| e.nombre.as_str())
                                            .unwrap_or("Ejercicio");
                                        let unidad = ej
                                            .as_ref()
                                            .map(|e| match e.tipo {
                                                TipoMedida::Repeticiones => "reps",
                                                TipoMedida::TiempoSegs => "seg",
                                            })
                                            .unwrap_or("reps");

                                        ui.label(rich_bold(
                                            nombre_ej,
                                            pal.fs(20.0),
                                            pal.text_primary,
                                        ));
                                        ui.add_space(4.0);
                                        ui.label(rich_reg(
                                            format!(
                                                "Serie {} de {} · Objetivo: {} {}",
                                                s.serie_actual, series_meta, valor_meta, unidad
                                            ),
                                            pal.fs(13.0),
                                            pal.text_secondary,
                                        ));
                                        ui.add_space(14.0);

                                        if s.en_descanso {
                                            let prog = (s.descanso_restante
                                                / s.descanso_total.max(1) as f32)
                                                .clamp(0.0, 1.0);
                                            let txt = formato_mmss(
                                                s.descanso_restante.ceil().max(0.0) as u32,
                                            );
                                            anillo_temporizador(
                                                ui,
                                                pal,
                                                prog,
                                                &txt,
                                                if s.pausado { "PAUSADO" } else { "DESCANSO" },
                                                pal.accent,
                                                220.0,
                                                now_secs,
                                                !s.pausado,
                                            );
                                            ui.add_space(14.0);
                                            ui.horizontal(|ui| {
                                                let w3 = (ui.available_width() - 16.0) / 3.0;
                                                ui.spacing_mut().item_spacing.x = 8.0;
                                                if boton_pill(ui, pal, "-10s", 38.0, w3, false)
                                                    .clicked()
                                                {
                                                    accion_delta_desc = -10;
                                                }
                                                if boton_pill(
                                                    ui,
                                                    pal,
                                                    if s.pausado { "Reanudar" } else { "Pausar" },
                                                    38.0,
                                                    w3,
                                                    s.pausado,
                                                )
                                                .clicked()
                                                {
                                                    accion_toggle_pausa = true;
                                                }
                                                if boton_pill(ui, pal, "+10s", 38.0, w3, false)
                                                    .clicked()
                                                {
                                                    accion_delta_desc = 10;
                                                }
                                            });
                                            ui.add_space(10.0);
                                            if boton_cristal(
                                                ui,
                                                pal,
                                                "Saltar descanso",
                                                44.0,
                                                ui.available_width(),
                                                true,
                                            )
                                            .clicked()
                                            {
                                                accion_saltar = true;
                                            }
                                        } else {
                                            let prog = (s.serie_actual.saturating_sub(1) as f32)
                                                / series_meta.max(1) as f32;
                                            anillo_temporizador(
                                                ui,
                                                pal,
                                                prog,
                                                &format!("{}/{}", s.serie_actual, series_meta),
                                                "EN SERIE",
                                                pal.accent,
                                                220.0,
                                                now_secs,
                                                true,
                                            );
                                            ui.add_space(16.0);
                                            if boton_cristal(
                                                ui,
                                                pal,
                                                "Completar serie",
                                                46.0,
                                                ui.available_width(),
                                                true,
                                            )
                                            .clicked()
                                            {
                                                accion_avanzar = true;
                                            }
                                        }
                                    });
                                });
                            } else {
                                ui.label(rich_bold(
                                    "Iniciar entrenamiento",
                                    pal.fs(22.0),
                                    pal.text_primary,
                                ));
                                ui.add_space(10.0);
                                let w_dia = (ui.available_width() - 5.0 * 6.0) / 7.0;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 5.0;
                                    for (i, lbl) in DIAS_CORTO.iter().enumerate() {
                                        if boton_pill(
                                            ui,
                                            pal,
                                            lbl,
                                            38.0,
                                            w_dia,
                                            self.dia_entreno_sel == i,
                                        )
                                        .clicked()
                                        {
                                            self.dia_entreno_sel = i;
                                        }
                                    }
                                });
                                ui.add_space(12.0);
                                let idx = self.data.perfil_activo_idx();
                                let pd = &self.data.perfiles[idx].plan_semanal
                                    [self.dia_entreno_sel.min(6)];
                                glass_card_hero(ui, pal, 20.0, egui::vec2(16.0, 16.0), |ui| {
                                    ui.label(rich_bold(
                                        DIAS_LARGO[self.dia_entreno_sel.min(6)],
                                        pal.fs(18.0),
                                        pal.text_primary,
                                    ));
                                    ui.label(rich_reg(
                                        format!(
                                            "{} · {} ejercicios",
                                            pd.nombre_rutina,
                                            pd.ejercicio_ids.len()
                                        ),
                                        pal.fs(13.0),
                                        pal.text_secondary,
                                    ));
                                    ui.add_space(12.0);
                                    if boton_cristal(
                                        ui,
                                        pal,
                                        "Empezar ahora",
                                        44.0,
                                        ui.available_width(),
                                        true,
                                    )
                                    .clicked()
                                    {
                                        accion_iniciar = Some(self.dia_entreno_sel.min(6));
                                    }
                                });
                            }
                            ui.add_space(12.0);
                        });
                });
        });

        if let Some(d) = accion_iniciar {
            self.iniciar_entreno(d);
        }
        if accion_avanzar {
            self.avanzar_serie_entreno();
        }
        if accion_saltar {
            self.saltar_descanso();
        }
        if accion_toggle_pausa {
            if let Some(ref mut s) = self.sesion {
                s.pausado = !s.pausado;
                s.ultimo_tick = Instant::now();
            }
        }
        if accion_delta_desc != 0 {
            self.ajustar_descanso_entreno(accion_delta_desc);
        }
        if accion_terminar {
            self.finalizar_entreno(true);
        }
    }

    fn render_tab_ajustes(&mut self, ui: &mut egui::Ui, pal: &Palette) {
        let mut dirty = false;
        let mut accion_galeria = false;
        let mut accion_quitar_foto = false;
        let mut accion_editar_nombre: Option<String> = None;
        let mut accion_nuevo_perfil = false;
        let mut accion_activar_perfil: Option<u32> = None;
        let mut accion_borrar_perfil: Option<u32> = None;
        let mut accion_abrir_reset = false;
        let mut accion_ver_splash = false;

        let idx = self.data.perfil_activo_idx();
        let perfil_activo_id = self.data.perfiles[idx].id;
        let perfil_activo_nombre = self.data.perfiles[idx].nombre.clone();
        let perfil_activo_av = self.data.perfiles[idx].avatar_color_idx;
        let tiene_foto = self.data.perfiles[idx].avatar_path.is_some();
        let av_tex = self.avatar_tex_clonado(perfil_activo_id);
        let perfiles_snap: Vec<PerfilPersona> = self.data.perfiles.clone();
        let anim_on = self.data.ajustes.animaciones_fluidas;

        ui.push_id("scroll_ajustes", |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::none()
                        .inner_margin(Margin::symmetric(16.0, 4.0))
                        .show(ui, |ui| {
                            ui.label(rich_bold("Ajustes", pal.fs(22.0), pal.text_primary));
                            ui.add_space(10.0);

                            // Perfil activo
                            glass_card(ui, pal, 18.0, egui::vec2(16.0, 14.0), |ui| {
                                ui.horizontal(|ui| {
                                    let (av_r, av_resp) =
                                        ui.allocate_exact_size(Vec2::splat(60.0), Sense::click());
                                    dibujar_avatar_perfil(
                                        ui.painter(),
                                        av_r.center(),
                                        28.0,
                                        perfil_activo_av,
                                        &perfil_activo_nombre,
                                        av_tex.as_ref(),
                                        pal.es_claro,
                                    );
                                    if av_resp.clicked() {
                                        accion_galeria = true;
                                    }
                                    ui.add_space(10.0);
                                    ui.vertical(|ui| {
                                        ui.label(rich_bold(
                                            &perfil_activo_nombre,
                                            pal.fs(17.0),
                                            pal.text_primary,
                                        ));
                                        ui.label(rich_reg(
                                            format!(
                                                "{} · {}",
                                                self.data.perfiles[idx].objetivo.nombre(),
                                                self.data.perfiles[idx].nivel.nombre()
                                            ),
                                            pal.fs(12.0),
                                            pal.text_secondary,
                                        ));
                                    });
                                });
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    let w2 = (ui.available_width() - 8.0) * 0.5;
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    if boton_pill(ui, pal, "Cambiar nombre", 36.0, w2, false)
                                        .clicked()
                                    {
                                        accion_editar_nombre = Some(perfil_activo_nombre.clone());
                                    }
                                    if boton_pill(
                                        ui,
                                        pal,
                                        if tiene_foto { "Cambiar foto" } else { "Elegir foto" },
                                        36.0,
                                        w2,
                                        false,
                                    )
                                    .clicked()
                                    {
                                        accion_galeria = true;
                                    }
                                });
                                if tiene_foto {
                                    ui.add_space(8.0);
                                    if boton_peligro(
                                        ui,
                                        pal,
                                        "Quitar foto de perfil",
                                        32.0,
                                        ui.available_width(),
                                        false,
                                    )
                                    .clicked()
                                    {
                                        accion_quitar_foto = true;
                                    }
                                }
                            });

                            ui.add_space(12.0);

                            // Perfiles
                            glass_card(ui, pal, 18.0, egui::vec2(16.0, 14.0), |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(rich_bold("Perfiles", pal.fs(15.0), pal.text_primary));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if boton_pill(ui, pal, "+ Perfil", 28.0, 82.0, false)
                                            .clicked()
                                        {
                                            accion_nuevo_perfil = true;
                                        }
                                    });
                                });
                                ui.add_space(8.0);
                                for pf in &perfiles_snap {
                                    let es_act = pf.id == perfil_activo_id;
                                    let tex_p = self.avatar_tex_clonado(pf.id);
                                    ui.horizontal(|ui| {
                                        let (ar, _) = ui.allocate_exact_size(
                                            Vec2::splat(34.0),
                                            Sense::hover(),
                                        );
                                        dibujar_avatar_perfil(
                                            ui.painter(),
                                            ar.center(),
                                            15.0,
                                            pf.avatar_color_idx,
                                            &pf.nombre,
                                            tex_p.as_ref(),
                                            pal.es_claro,
                                        );
                                        ui.add_space(6.0);
                                        ui.label(rich_bold(
                                            &pf.nombre,
                                            pal.fs(14.0),
                                            if es_act {
                                                pal.accent
                                            } else {
                                                pal.text_primary
                                            },
                                        ));
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if perfiles_snap.len() > 1 && !es_act {
                                                    let conf =
                                                        self.confirm_del_perfil == Some(pf.id);
                                                    if boton_peligro(
                                                        ui,
                                                        pal,
                                                        if conf { "¿Seguro?" } else { "Borrar" },
                                                        28.0,
                                                        68.0,
                                                        conf,
                                                    )
                                                    .clicked()
                                                    {
                                                        if conf {
                                                            accion_borrar_perfil = Some(pf.id);
                                                        } else {
                                                            self.confirm_del_perfil = Some(pf.id);
                                                        }
                                                    }
                                                    ui.add_space(4.0);
                                                }
                                                if !es_act
                                                    && boton_pill(
                                                        ui, pal, "Usar", 28.0, 58.0, false,
                                                    )
                                                    .clicked()
                                                {
                                                    accion_activar_perfil = Some(pf.id);
                                                }
                                            },
                                        );
                                    });
                                    ui.add_space(6.0);
                                }
                            });

                            ui.add_space(12.0);

                            // Tema Glass
                            glass_card(ui, pal, 18.0, egui::vec2(16.0, 14.0), |ui| {
                                ui.label(rich_bold(
                                    "Apariencia y temas",
                                    pal.fs(15.0),
                                    pal.text_primary,
                                ));
                                ui.add_space(10.0);
                                let modos = ModoFondo::todos();
                                let w_col = (ui.available_width() - 8.0) * 0.5;
                                for pair in modos.chunks(2) {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 8.0;
                                        for &m in pair {
                                            if tarjeta_tema(
                                                ui,
                                                pal,
                                                m,
                                                self.data.ajustes.modo_fondo == m,
                                                w_col,
                                            )
                                            .clicked()
                                            {
                                                self.data.ajustes.modo_fondo = m;
                                                dirty = true;
                                            }
                                        }
                                    });
                                    ui.add_space(8.0);
                                }

                                ui.add_space(6.0);
                                ui.label(rich_bold(
                                    "Color de acento",
                                    pal.fs(13.0),
                                    pal.text_secondary,
                                ));
                                ui.add_space(8.0);
                                let acentos = TemaAcento::todos();
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                                    for a in acentos {
                                        let col = accent_swatch(a, pal.es_claro);
                                        let sel = self.data.ajustes.acento == a;
                                        let (r, resp) = ui.allocate_exact_size(
                                            Vec2::splat(30.0),
                                            Sense::click(),
                                        );
                                        ui.painter().circle_filled(r.center(), 13.0, col);
                                        if sel {
                                            ui.painter().circle_stroke(
                                                r.center(),
                                                15.0,
                                                Stroke::new(2.0, pal.text_primary),
                                            );
                                        }
                                        if resp.clicked() {
                                            self.data.ajustes.acento = a;
                                            dirty = true;
                                        }
                                    }
                                });
                            });

                            ui.add_space(12.0);

                            // Entreno y controles seguros
                            glass_card(ui, pal, 18.0, egui::vec2(16.0, 14.0), |ui| {
                                ui.label(rich_bold(
                                    "Entreno y pantalla",
                                    pal.fs(15.0),
                                    pal.text_primary,
                                ));
                                ui.add_space(10.0);

                                // Descanso por defecto
                                ui.horizontal(|ui| {
                                    ui.label(rich_med(
                                        format!(
                                            "Descanso base: {} seg",
                                            self.data.ajustes.descanso_default_secs
                                        ),
                                        pal.fs(13.0),
                                        pal.text_primary,
                                    ));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if boton_pill(ui, pal, "+5", 28.0, 42.0, false).clicked() {
                                            self.data.ajustes.descanso_default_secs =
                                                (self.data.ajustes.descanso_default_secs + 5)
                                                    .min(240);
                                            dirty = true;
                                        }
                                        ui.add_space(4.0);
                                        if boton_pill(ui, pal, "-5", 28.0, 42.0, false).clicked() {
                                            self.data.ajustes.descanso_default_secs = self
                                                .data
                                                .ajustes
                                                .descanso_default_secs
                                                .saturating_sub(5)
                                                .max(15);
                                            dirty = true;
                                        }
                                    });
                                });
                                let mut desc_f = self.data.ajustes.descanso_default_secs as f32;
                                if slider_seguro(ui, pal, &mut desc_f, 15.0, 240.0, true).changed()
                                {
                                    self.data.ajustes.descanso_default_secs =
                                        ((desc_f / 5.0).round() * 5.0) as u32;
                                    dirty = true;
                                }

                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.label(rich_med(
                                        format!(
                                            "Escala de texto: {:.0}%",
                                            self.data.ajustes.escala_texto * 100.0
                                        ),
                                        pal.fs(13.0),
                                        pal.text_primary,
                                    ));
                                });
                                if slider_seguro(
                                    ui,
                                    pal,
                                    &mut self.data.ajustes.escala_texto,
                                    0.88,
                                    1.22,
                                    false,
                                )
                                .changed()
                                {
                                    dirty = true;
                                }

                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.label(rich_med(
                                        "Descanso automático",
                                        pal.fs(13.0),
                                        pal.text_primary,
                                    ));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if switch_cristal(
                                            ui,
                                            pal,
                                            &mut self.data.ajustes.auto_descanso,
                                            anim_on,
                                        )
                                        .changed()
                                        {
                                            dirty = true;
                                        }
                                    });
                                });
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label(rich_med(
                                        "Animaciones fluidas",
                                        pal.fs(13.0),
                                        pal.text_primary,
                                    ));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if switch_cristal(
                                            ui,
                                            pal,
                                            &mut self.data.ajustes.animaciones_fluidas,
                                            anim_on,
                                        )
                                        .changed()
                                        {
                                            dirty = true;
                                        }
                                    });
                                });
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label(rich_med(
                                        "Resplandor animado de fondo",
                                        pal.fs(13.0),
                                        pal.text_primary,
                                    ));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if switch_cristal(
                                            ui,
                                            pal,
                                            &mut self.data.ajustes.fondo_animado,
                                            anim_on,
                                        )
                                        .changed()
                                        {
                                            dirty = true;
                                        }
                                    });
                                });
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label(rich_med(
                                        "Bienvenida animada al abrir",
                                        pal.fs(13.0),
                                        pal.text_primary,
                                    ));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if switch_cristal(
                                            ui,
                                            pal,
                                            &mut self.data.ajustes.mostrar_bienvenida,
                                            anim_on,
                                        )
                                        .changed()
                                        {
                                            dirty = true;
                                        }
                                    });
                                });

                                ui.add_space(10.0);
                                ui.label(rich_med(
                                    format!(
                                        "Margen superior: {:.0} px",
                                        self.data.ajustes.margen_superior
                                    ),
                                    pal.fs(13.0),
                                    pal.text_primary,
                                ));
                                if slider_seguro(
                                    ui,
                                    pal,
                                    &mut self.data.ajustes.margen_superior,
                                    0.0,
                                    80.0,
                                    false,
                                )
                                .changed()
                                {
                                    dirty = true;
                                }

                                ui.label(rich_med(
                                    format!(
                                        "Margen inferior: {:.0} px",
                                        self.data.ajustes.margen_inferior
                                    ),
                                    pal.fs(13.0),
                                    pal.text_primary,
                                ));
                                if slider_seguro(
                                    ui,
                                    pal,
                                    &mut self.data.ajustes.margen_inferior,
                                    0.0,
                                    80.0,
                                    false,
                                )
                                .changed()
                                {
                                    dirty = true;
                                }
                            });

                            ui.add_space(12.0);
                            if boton_pill(
                                ui,
                                pal,
                                "Ver animación de bienvenida",
                                40.0,
                                ui.available_width(),
                                false,
                            )
                            .clicked()
                            {
                                accion_ver_splash = true;
                            }
                            ui.add_space(10.0);
                            if boton_peligro(
                                ui,
                                pal,
                                "Restablecer todos los datos",
                                42.0,
                                ui.available_width(),
                                false,
                            )
                            .clicked()
                            {
                                accion_abrir_reset = true;
                            }
                            ui.add_space(14.0);
                        });
                });
        });

        if dirty {
            self.marcar_sucio();
        }
        if accion_galeria {
            self.solicitar_galeria();
        }
        if accion_quitar_foto {
            self.quitar_avatar_perfil(perfil_activo_id);
        }
        if let Some(actual) = accion_editar_nombre {
            self.solicitar_texto(
                TextTarget::EditarPerfilNombre,
                "Cambiar nombre",
                "Ej. Alex",
                &actual,
            );
        }
        if accion_nuevo_perfil {
            self.nuevo_perfil = NuevoPerfilForm {
                abierto: true,
                avatar_color_idx: self.data.perfiles.len(),
                opened_at: Instant::now(),
                ..Default::default()
            };
        }
        if let Some(pid) = accion_activar_perfil {
            self.data.perfil_activo_id = pid;
            self.confirm_del_perfil = None;
            self.guardar_datos_atomico();
            self.toast("Perfil cambiado", false);
        }
        if let Some(pid) = accion_borrar_perfil {
            self.data.perfiles.retain(|p| p.id != pid);
            self.avatar_cache.remove(&pid);
            self.confirm_del_perfil = None;
            self.data.sanitize();
            self.guardar_datos_atomico();
            self.toast("Perfil eliminado", false);
        }
        if accion_abrir_reset {
            self.confirm_reset_abierto = true;
            self.confirm_reset_at = Instant::now();
        }
        if accion_ver_splash {
            self.mostrar_splash = true;
            self.splash_started_at = Instant::now();
        }
    }

    fn render_dock(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        full_rect: Rect,
        dock_h: f32,
        dock_bottom_gap: f32,
        pal: &Palette,
    ) {
        let target_idx = self.tab.index() as f32;
        if self.data.ajustes.animaciones_fluidas {
            let diff = target_idx - self.dock_anim_idx;
            if diff.abs() > 0.005 {
                self.dock_anim_idx += diff * 0.28;
                ctx.request_repaint_after(Duration::from_millis(16));
            } else {
                self.dock_anim_idx = target_idx;
            }
        } else {
            self.dock_anim_idx = target_idx;
        }

        let dock_rect = Rect::from_min_max(
            egui::pos2(full_rect.left() + 14.0, full_rect.bottom() - dock_bottom_gap - dock_h),
            egui::pos2(full_rect.right() - 14.0, full_rect.bottom() - dock_bottom_gap),
        );
        let r = Rounding::same(dock_h * 0.5);
        let painter = ui.painter();

        painter.rect_filled(dock_rect.translate(egui::vec2(0.0, 4.0)), r, pal.glass_shadow_deep);
        painter.rect_filled(dock_rect, r, pal.dock_fill);
        painter.rect_stroke(dock_rect, r, Stroke::new(1.0, pal.glass_rim_side));

        let tabs = Tab::todos();
        let slot_w = (dock_rect.width() - 12.0) / tabs.len() as f32;

        // Cápsula indicadora deslizante
        let pill_rect = Rect::from_min_size(
            egui::pos2(
                dock_rect.left() + 6.0 + self.dock_anim_idx * slot_w + 2.0,
                dock_rect.top() + 6.0,
            ),
            egui::vec2(slot_w - 4.0, dock_h - 12.0),
        );
        painter.rect_filled(pill_rect, Rounding::same((dock_h - 12.0) * 0.5), pal.accent_glow);
        painter.rect_stroke(
            pill_rect,
            Rounding::same((dock_h - 12.0) * 0.5),
            Stroke::new(1.0, pal.accent_line),
        );

        for (i, t) in tabs.iter().enumerate() {
            let item_rect = Rect::from_min_size(
                egui::pos2(dock_rect.left() + 6.0 + i as f32 * slot_w, dock_rect.top()),
                egui::vec2(slot_w, dock_h),
            );
            let resp = ui.interact(item_rect, ui.id().with(("dock_tab", i)), Sense::click());
            let activo = self.tab == *t;
            let col = if activo {
                pal.accent
            } else {
                pal.text_muted
            };
            dibujar_icono(
                painter,
                egui::pos2(item_rect.center().x, item_rect.center().y - 8.0),
                20.0,
                t.icono(),
                col,
            );
            painter.text(
                snap_pos(
                    painter,
                    egui::pos2(item_rect.center().x, item_rect.center().y + 13.0),
                ),
                Align2::CENTER_CENTER,
                t.nombre(),
                if activo {
                    font_bold(pal.fs(11.0))
                } else {
                    font_reg(pal.fs(11.0))
                },
                col,
            );
            if resp.clicked() {
                self.cambiar_tab(*t);
            }
        }
    }

    fn render_modal_crop_avatar(&mut self, ctx: &egui::Context, pal: &Palette) {
        let mut cancelar = false;
        let mut guardar = false;

        egui::Area::new(egui::Id::new("modal_crop_avatar"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let screen = ctx.screen_rect();
                ui.painter().rect_filled(
                    screen,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(10, 12, 16, 224),
                );
                let Some(ref mut crop) = self.crop_state else {
                    return;
                };
                let t = if self.data.ajustes.animaciones_fluidas {
                    (crop.opened_at.elapsed().as_secs_f32() / 0.25).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                if t < 1.0 {
                    ctx.request_repaint_after(Duration::from_millis(16));
                }

                let top_pad = self.data.ajustes.margen_superior + 14.0;
                let vp_size = (screen.width() - 48.0).min(320.0);
                let card_rect = Rect::from_center_size(
                    egui::pos2(screen.center().x, (top_pad + screen.height() - 40.0) * 0.5),
                    egui::vec2(screen.width() - 28.0, vp_size + 190.0),
                );
                ui.allocate_ui_at_rect(card_rect, |ui| {
                    glass_card(ui, pal, 24.0, egui::vec2(16.0, 16.0), |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(rich_bold("Ajustar foto de perfil", pal.fs(17.0), pal.text_primary));
                            ui.label(rich_reg("Arrastra para encuadrar y usa el zoom", pal.fs(12.0), pal.text_secondary));
                            ui.add_space(10.0);

                            let (vp_rect, vp_resp) =
                                ui.allocate_exact_size(Vec2::splat(vp_size), Sense::drag());
                            let iw = crop.orig_w.max(1) as f32;
                            let ih = crop.orig_h.max(1) as f32;
                            let base_side = iw.min(ih);
                            let crop_side = base_side / crop.zoom.clamp(1.0, 4.0);
                            let half_u = (crop_side * 0.5) / iw;
                            let half_v = (crop_side * 0.5) / ih;

                            if vp_resp.dragged() {
                                let d = vp_resp.drag_delta();
                                crop.cx -= (d.x / vp_size) * (half_u * 2.0);
                                crop.cy -= (d.y / vp_size) * (half_v * 2.0);
                            }
                            crop.cx = if half_u >= 0.5 { 0.5 } else { crop.cx.clamp(half_u, 1.0 - half_u) };
                            crop.cy = if half_v >= 0.5 { 0.5 } else { crop.cy.clamp(half_v, 1.0 - half_v) };

                            let uv = Rect::from_min_max(
                                egui::pos2(crop.cx - half_u, crop.cy - half_v),
                                egui::pos2(crop.cx + half_u, crop.cy + half_v),
                            );
                            ui.painter().image(crop.tex.id(), vp_rect, uv, Color32::WHITE);
                            dibujar_mascara_circular_recorte(
                                ui.painter(),
                                vp_rect,
                                vp_size * 0.46,
                                Color32::from_rgba_unmultiplied(12, 14, 18, 175),
                                pal.accent,
                                true,
                            );

                            ui.add_space(10.0);
                            ui.label(rich_med(format!("Zoom: {:.2}×", crop.zoom), pal.fs(12.0), pal.text_secondary));
                            slider_glass(ui, pal, &mut crop.zoom, 1.0, 4.0, true);
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                let w2 = (ui.available_width() - 8.0) * 0.5;
                                ui.spacing_mut().item_spacing.x = 8.0;
                                if boton_pill(ui, pal, "Cancelar", 42.0, w2, false).clicked() {
                                    cancelar = true;
                                }
                                if boton_cristal(ui, pal, "Guardar foto", 42.0, w2, true).clicked() {
                                    guardar = true;
                                }
                            });
                        });
                    });
                });
            });

        if cancelar {
            if let Some(c) = self.crop_state.take() {
                let _ = fs::remove_file(&c.source_path);
            }
        } else if guardar {
            self.guardar_recorte_avatar(ctx);
        }
    }

    fn render_modal_confirm_reset(&mut self, ctx: &egui::Context, pal: &Palette) {
        let mut cerrar = false;
        let mut confirmar = false;
        let t = self.anim_prog(self.confirm_reset_at, 0.22);
        if t < 1.0 {
            ctx.request_repaint_after(Duration::from_millis(16));
        }

        egui::Area::new(egui::Id::new("modal_confirm_reset"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let screen = ctx.screen_rect();
                ui.painter().rect_filled(
                    screen,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(10, 12, 16, (180.0 * ease_out_cubic(t)) as u8),
                );
                let rect = Rect::from_center_size(
                    screen.center() + egui::vec2(0.0, (1.0 - ease_out_back(t)) * 18.0),
                    egui::vec2((screen.width() - 36.0).min(340.0), 210.0),
                );
                ui.allocate_ui_at_rect(rect, |ui| {
                    glass_card(ui, pal, 22.0, egui::vec2(18.0, 18.0), |ui| {
                        ui.vertical_centered(|ui| {
                            let (ir, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                            dibujar_icono(ui.painter(), ir.center(), 28.0, Icono::Warning, pal.danger);
                            ui.add_space(6.0);
                            ui.label(rich_bold("¿Restablecer todo?", pal.fs(18.0), pal.text_primary));
                            ui.add_space(6.0);
                            ui.label(rich_reg(
                                "Se borrarán todos los perfiles, fotos, rutinas e historial. Esta acción no se puede deshacer.",
                                pal.fs(13.0),
                                pal.text_secondary,
                            ));
                            ui.add_space(16.0);
                            ui.horizontal(|ui| {
                                let w2 = (ui.available_width() - 8.0) * 0.5;
                                ui.spacing_mut().item_spacing.x = 8.0;
                                if boton_pill(ui, pal, "Cancelar", 42.0, w2, false).clicked() {
                                    cerrar = true;
                                }
                                if boton_peligro(ui, pal, "Sí, borrar todo", 42.0, w2, true).clicked() {
                                    confirmar = true;
                                }
                            });
                        });
                    });
                });
            });

        if cerrar {
            self.confirm_reset_abierto = false;
        } else if confirmar {
            self.resetear_todo();
        }
    }

    fn render_modal_nuevo_ejercicio(&mut self, ctx: &egui::Context, pal: &Palette) {
        let mut cerrar = false;
        let mut crear = false;
        let mut edit_nombre: Option<String> = None;
        let mut edit_desc: Option<String> = None;

        egui::Area::new(egui::Id::new("modal_nuevo_ej"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let screen = ctx.screen_rect();
                ui.painter().rect_filled(
                    screen,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(10, 12, 16, 190),
                );
                let rect = Rect::from_center_size(
                    screen.center(),
                    egui::vec2((screen.width() - 32.0).min(360.0), 360.0),
                );
                ui.allocate_ui_at_rect(rect, |ui| {
                    glass_card(ui, pal, 22.0, egui::vec2(18.0, 18.0), |ui| {
                        ui.label(rich_bold("Nuevo ejercicio", pal.fs(18.0), pal.text_primary));
                        ui.add_space(10.0);

                        if android_bridge::es_android() {
                            let (r, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), Sense::click());
                            ui.painter().rect_filled(r, Rounding::same(12.0), pal.input_fill);
                            ui.painter().rect_stroke(r, Rounding::same(12.0), Stroke::new(1.0, pal.glass_rim_side));
                            let txt = if self.nuevo_ej.nombre.is_empty() { "Nombre del ejercicio" } else { &self.nuevo_ej.nombre };
                            ui.painter().text(snap_pos(ui.painter(), egui::pos2(r.left() + 12.0, r.center().y)), Align2::LEFT_CENTER, txt, font_reg(pal.fs(14.0)), if self.nuevo_ej.nombre.is_empty() { pal.text_muted } else { pal.text_primary });
                            dibujar_icono(ui.painter(), egui::pos2(r.right() - 20.0, r.center().y), 15.0, Icono::Editar, pal.accent);
                            if resp.clicked() {
                                edit_nombre = Some(self.nuevo_ej.nombre.clone());
                            }
                            ui.add_space(8.0);
                            let (r2, resp2) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), Sense::click());
                            ui.painter().rect_filled(r2, Rounding::same(12.0), pal.input_fill);
                            ui.painter().rect_stroke(r2, Rounding::same(12.0), Stroke::new(1.0, pal.glass_rim_side));
                            let txt2 = if self.nuevo_ej.descripcion.is_empty() { "Nota o descripción (opcional)" } else { &self.nuevo_ej.descripcion };
                            ui.painter().text(snap_pos(ui.painter(), egui::pos2(r2.left() + 12.0, r2.center().y)), Align2::LEFT_CENTER, txt2, font_reg(pal.fs(13.0)), if self.nuevo_ej.descripcion.is_empty() { pal.text_muted } else { pal.text_primary });
                            dibujar_icono(ui.painter(), egui::pos2(r2.right() - 20.0, r2.center().y), 15.0, Icono::Editar, pal.accent);
                            if resp2.clicked() {
                                edit_desc = Some(self.nuevo_ej.descripcion.clone());
                            }
                        } else {
                            ui.add(egui::TextEdit::singleline(&mut self.nuevo_ej.nombre).hint_text("Nombre del ejercicio").desired_width(ui.available_width()));
                            ui.add_space(6.0);
                            ui.add(egui::TextEdit::singleline(&mut self.nuevo_ej.descripcion).hint_text("Nota opcional").desired_width(ui.available_width()));
                        }

                        ui.add_space(12.0);
                        ui.label(rich_reg("Categoría", pal.fs(12.0), pal.text_secondary));
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                            for c in CategoriaEjercicio::todos() {
                                if boton_pill(ui, pal, c.nombre(), 30.0, 74.0, self.nuevo_ej.categoria == c).clicked() {
                                    self.nuevo_ej.categoria = c;
                                }
                            }
                        });

                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            let w2 = (ui.available_width() - 8.0) * 0.5;
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if boton_pill(ui, pal, "Repeticiones", 34.0, w2, self.nuevo_ej.tipo == TipoMedida::Repeticiones).clicked() {
                                self.nuevo_ej.tipo = TipoMedida::Repeticiones;
                            }
                            if boton_pill(ui, pal, "Tiempo (seg)", 34.0, w2, self.nuevo_ej.tipo == TipoMedida::TiempoSegs).clicked() {
                                self.nuevo_ej.tipo = TipoMedida::TiempoSegs;
                            }
                        });

                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            let w2 = (ui.available_width() - 8.0) * 0.5;
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if boton_pill(ui, pal, "Cancelar", 42.0, w2, false).clicked() {
                                cerrar = true;
                            }
                            if boton_cristal(ui, pal, "Crear", 42.0, w2, true).clicked() {
                                crear = true;
                            }
                        });
                    });
                });
            });

        if let Some(a) = edit_nombre {
            self.solicitar_texto(TextTarget::NuevoEjNombre, "Nombre del ejercicio", "Ej. Fondos", &a);
        }
        if let Some(a) = edit_desc {
            self.solicitar_texto(TextTarget::NuevoEjDesc, "Descripción", "Opcional", &a);
        }
        if cerrar {
            self.nuevo_ej.abierto = false;
        } else if crear {
            let nombre = self.nuevo_ej.nombre.trim().to_owned();
            if nombre.is_empty() {
                self.toast("Escribe un nombre para el ejercicio.", true);
            } else {
                let id = self.data.siguiente_ejercicio_id;
                self.data.siguiente_ejercicio_id += 1;
                self.data.catalogo.push(crate::models::Ejercicio {
                    id,
                    nombre,
                    categoria: self.nuevo_ej.categoria,
                    tipo: self.nuevo_ej.tipo,
                    dificultad: self.nuevo_ej.dificultad.clone(),
                    descripcion: self.nuevo_ej.descripcion.trim().to_owned(),
                    personalizado: true,
                });
                self.data.sanitize();
                self.guardar_datos_atomico();
                self.nuevo_ej.abierto = false;
                self.toast("Ejercicio creado", false);
            }
        }
    }

    fn render_modal_nuevo_perfil(&mut self, ctx: &egui::Context, pal: &Palette) {
        let mut cerrar = false;
        let mut crear = false;
        let mut edit_nombre: Option<String> = None;

        egui::Area::new(egui::Id::new("modal_nuevo_perfil"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let screen = ctx.screen_rect();
                ui.painter().rect_filled(
                    screen,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(10, 12, 16, 190),
                );
                let rect = Rect::from_center_size(
                    screen.center(),
                    egui::vec2((screen.width() - 32.0).min(360.0), 300.0),
                );
                ui.allocate_ui_at_rect(rect, |ui| {
                    glass_card(ui, pal, 22.0, egui::vec2(18.0, 18.0), |ui| {
                        ui.label(rich_bold("Nuevo perfil", pal.fs(18.0), pal.text_primary));
                        ui.add_space(10.0);

                        if android_bridge::es_android() {
                            let (r, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), Sense::click());
                            ui.painter().rect_filled(r, Rounding::same(12.0), pal.input_fill);
                            ui.painter().rect_stroke(r, Rounding::same(12.0), Stroke::new(1.0, pal.glass_rim_side));
                            let txt = if self.nuevo_perfil.nombre.is_empty() { "Ej. Alex" } else { &self.nuevo_perfil.nombre };
                            ui.painter().text(snap_pos(ui.painter(), egui::pos2(r.left() + 12.0, r.center().y)), Align2::LEFT_CENTER, txt, font_reg(pal.fs(14.0)), if self.nuevo_perfil.nombre.is_empty() { pal.text_muted } else { pal.text_primary });
                            dibujar_icono(ui.painter(), egui::pos2(r.right() - 20.0, r.center().y), 15.0, Icono::Editar, pal.accent);
                            if resp.clicked() {
                                edit_nombre = Some(self.nuevo_perfil.nombre.clone());
                            }
                        } else {
                            ui.add(egui::TextEdit::singleline(&mut self.nuevo_perfil.nombre).hint_text("Ej. Alex").desired_width(ui.available_width()));
                        }

                        ui.add_space(12.0);
                        ui.label(rich_reg("Objetivo", pal.fs(12.0), pal.text_secondary));
                        ui.add_space(4.0);
                        let w4 = (ui.available_width() - 18.0) / 4.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            for o in ObjetivoPersona::todos() {
                                if boton_pill(ui, pal, o.nombre(), 30.0, w4, self.nuevo_perfil.objetivo == o).clicked() {
                                    self.nuevo_perfil.objetivo = o;
                                }
                            }
                        });
                        ui.add_space(10.0);
                        ui.label(rich_reg("Nivel", pal.fs(12.0), pal.text_secondary));
                        ui.add_space(4.0);
                        let w3 = (ui.available_width() - 12.0) / 3.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            for n in NivelPersona::todos() {
                                if boton_pill(ui, pal, n.nombre(), 30.0, w3, self.nuevo_perfil.nivel == n).clicked() {
                                    self.nuevo_perfil.nivel = n;
                                }
                            }
                        });

                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            let w2 = (ui.available_width() - 8.0) * 0.5;
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if boton_pill(ui, pal, "Cancelar", 42.0, w2, false).clicked() {
                                cerrar = true;
                            }
                            if boton_cristal(ui, pal, "Crear perfil", 42.0, w2, true).clicked() {
                                crear = true;
                            }
                        });
                    });
                });
            });

        if let Some(a) = edit_nombre {
            self.solicitar_texto(TextTarget::NuevoPerfilNombre, "Nombre del perfil", "Ej. Alex", &a);
        }
        if cerrar {
            self.nuevo_perfil.abierto = false;
        } else if crear {
            let nombre = self.nuevo_perfil.nombre.trim().to_owned();
            if nombre.is_empty() {
                self.toast("Escribe un nombre para el perfil.", true);
            } else {
                let id = self.data.siguiente_perfil_id;
                self.data.siguiente_perfil_id += 1;
                let nuevo = crate::data::crear_perfil_nuevo(
                    id,
                    nombre,
                    self.nuevo_perfil.objetivo,
                    self.nuevo_perfil.nivel,
                    self.nuevo_perfil.avatar_color_idx,
                    &self.data.catalogo,
                    self.data.ajustes.descanso_default_secs,
                );
                self.data.perfiles.push(nuevo);
                self.data.perfil_activo_id = id;
                self.guardar_datos_atomico();
                self.nuevo_perfil.abierto = false;
                self.toast("Perfil creado", false);
            }
        }
    }

    fn render_toast(&self, ctx: &egui::Context, pal: &Palette) {
        let Some(ref t) = self.toast else {
            return;
        };
        let elapsed = t.creado_at.elapsed().as_secs_f32();
        let alpha = if elapsed < 0.2 {
            elapsed / 0.2
        } else if elapsed > t.duracion - 0.3 {
            ((t.duracion - elapsed) / 0.3).max(0.0)
        } else {
            1.0
        };
        let a = (255.0 * alpha) as u8;
        let bg = if t.es_error {
            Color32::from_rgba_unmultiplied(pal.danger.r(), pal.danger.g(), pal.danger.b(), a)
        } else {
            Color32::from_rgba_unmultiplied(pal.glass_fill_elevated.r(), pal.glass_fill_elevated.g(), pal.glass_fill_elevated.b(), a)
        };
        let fg = if t.es_error {
            Color32::from_rgba_unmultiplied(255, 255, 255, a)
        } else {
            Color32::from_rgba_unmultiplied(pal.text_primary.r(), pal.text_primary.g(), pal.text_primary.b(), a)
        };
        let screen = ctx.screen_rect();
        let y = self.data.ajustes.margen_superior + 12.0 + (1.0 - ease_out_cubic(alpha)) * -10.0;
        egui::Area::new(egui::Id::new("toast_overlay"))
            .order(egui::Order::Tooltip)
            .fixed_pos(egui::pos2(screen.center().x - 140.0, y))
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(bg)
                    .rounding(Rounding::same(99.0))
                    .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), a)))
                    .inner_margin(Margin::symmetric(16.0, 9.0))
                    .show(ui, |ui| {
                        ui.set_max_width(280.0);
                        ui.label(rich_bold(&t.texto, pal.fs(12.0), fg));
                    });
            });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    android_bridge::init(&app);
    let data_dir = app
        .internal_data_path()
        .unwrap_or_else(|| PathBuf::from("/data/data/com.evan.ejercicios/files"));

    let mut native_options = eframe::NativeOptions::default();
    native_options.event_loop_builder = Some(Box::new(move |builder| {
        builder.with_android_app(app);
    }));

    let _ = eframe::run_native(
        "Fitness Glass",
        native_options,
        Box::new(move |_cc| Ok(Box::new(FitnessGlassApp::from_data_dir(data_dir)))),
    );
}
