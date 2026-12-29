mod data;
mod models;
mod theme;

use crate::models::{
    AppData, CategoriaEjercicio, ConfigEjercicio, Ejercicio, ModoFondo, NivelPersona,
    ObjetivoPersona, PerfilPersona, RegistroSesion, TemaAcento, TipoMedida, DIAS_CORTO, DIAS_LARGO,
};
use crate::theme::{
    accent_swatch, anillo_progreso, aplicar_visuales, barra_progreso, btn_acento, btn_peligro,
    btn_pill_activo, btn_suave, campo_texto_nativo, cargar_avatar_circular, cargar_preview_foto,
    cargar_textura_logo, chip_compacto, configurar_fuentes, dibujar_avatar_perfil, dibujar_fondo,
    dibujar_icono, dibujar_mascara_circular_recorte, divisor_suave, ease_in_out, ease_out_back,
    ease_out_cubic, fondo_swatch, font_bold, font_reg, glass_card, glass_card_hero,
    glass_card_subtle, procesar_y_guardar_avatar_encuadre, rich_bold, rich_reg, slider_seguro_f32,
    slider_seguro_u32, snap_pos, titulo_seccion, toggle_glass, Icono, Palette,
};
use eframe::egui::{
    self, Align, Align2, Color32, Id, Layout, Margin, Rect, Rounding, ScrollArea, Sense, Stroke,
    TextureHandle, Vec2,
};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_os = "android")]
use winit::platform::android::{activity::AndroidApp, EventLoopBuilderExtAndroid};

const FILE_DATA: &str = "fitness_glass_data.json";
const FILE_DATA_TMP: &str = "fitness_glass_data.json.tmp";
const FILE_PICKED_READY: &str = "picked_avatar_ready.jpg";
const FILE_PICKED_ERR: &str = "picked_avatar.err";
const FILE_CROP_SRC: &str = "avatar_crop_src.jpg";
const FILE_TEXT_READY: &str = "input_text_ready.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Inicio,
    Entrenar,
    Plan,
    Catalogo,
    Perfil,
}

impl Tab {
    fn index(self) -> usize {
        match self {
            Tab::Inicio => 0,
            Tab::Entrenar => 1,
            Tab::Plan => 2,
            Tab::Catalogo => 3,
            Tab::Perfil => 4,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Tab::Inicio => "Inicio",
            Tab::Entrenar => "Entrenar",
            Tab::Plan => "Plan",
            Tab::Catalogo => "Catálogo",
            Tab::Perfil => "Perfil",
        }
    }

    fn icono(self) -> Icono {
        match self {
            Tab::Inicio => Icono::Inicio,
            Tab::Entrenar => Icono::Entrenar,
            Tab::Plan => Icono::Plan,
            Tab::Catalogo => Icono::Catalogo,
            Tab::Perfil => Icono::Perfil,
        }
    }

    fn todas() -> [Tab; 5] {
        [
            Tab::Inicio,
            Tab::Entrenar,
            Tab::Plan,
            Tab::Catalogo,
            Tab::Perfil,
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SubTabPerfil {
    Perfil,
    Ajustes,
}

struct CropEditor {
    perfil_id: u32,
    origen_path: PathBuf,
    tex: TextureHandle,
    img_w: u32,
    img_h: u32,
    zoom: f32,
    cx: f32,
    cy: f32,
    arrastrando: bool,
    abierto_en: f64,
}

struct ItemSesion {
    ejercicio_id: u32,
    series_total: u32,
    series_hechas: u32,
    valor: u32,
    descanso_secs: u32,
    es_tiempo: bool,
}

struct SesionActiva {
    dia_idx: usize,
    rutina: String,
    inicio_secs: u64,
    items: Vec<ItemSesion>,
    completada: bool,
}

impl SesionActiva {
    fn series_hechas_total(&self) -> u32 {
        self.items.iter().map(|i| i.series_hechas).sum()
    }

    fn series_meta_total(&self) -> u32 {
        self.items.iter().map(|i| i.series_total).sum()
    }

    fn ejercicios_terminados(&self) -> usize {
        self.items
            .iter()
            .filter(|i| i.series_hechas >= i.series_total)
            .count()
    }
}

#[derive(Clone, Copy, Debug)]
struct FechaLocal {
    anio: i32,
    mes: u32,
    dia: u32,
    dia_semana_idx: usize, // 0 = Lunes .. 6 = Domingo
    unix_secs: u64,
}

fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn fecha_local_ahora(offset_horas: i32) -> FechaLocal {
    let now = unix_now_secs();
    let shifted = now as i64 + (offset_horas as i64) * 3600;
    let days = shifted.div_euclid(86_400);
    let dia_semana_idx = (days + 3).rem_euclid(7) as usize;

    // Conversión civil Howard Hinnant (UTC ajustado)
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let mut y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    if m <= 2 {
        y += 1;
    }

    FechaLocal {
        anio: y as i32,
        mes: m,
        dia: d,
        dia_semana_idx,
        unix_secs: now,
    }
}

fn formato_fecha_corta(f: FechaLocal) -> String {
    format!("{:02}/{:02}/{}", f.dia, f.mes, f.anio)
}

fn formato_mm_ss(secs: f32) -> String {
    let s = secs.ceil().max(0.0) as u32;
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn saludo_por_hora(offset_horas: i32) -> &'static str {
    let now = unix_now_secs() as i64 + (offset_horas as i64) * 3600;
    let hora = now.rem_euclid(86_400) / 3600;
    if hora < 12 {
        "Buenos días"
    } else if hora < 19 {
        "Buenas tardes"
    } else {
        "Buenas noches"
    }
}

fn leer_datos_disco(dir: &Path) -> AppData {
    let path = dir.join(FILE_DATA);
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut parsed) = serde_json::from_str::<AppData>(&raw) {
            parsed.sanitize();
            return parsed;
        }
    }
    let mut init = crate::data::datos_iniciales();
    init.ajustes.onboarding_completado = false;
    init.sanitize();
    init
}

fn guardar_datos_atomico(dir: &Path, data: &AppData) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("dir: {e}"))?;
    let json = serde_json::to_string_pretty(data).map_err(|e| format!("json: {e}"))?;
    let tmp = dir.join(FILE_DATA_TMP);
    let dst = dir.join(FILE_DATA);
    {
        use std::io::Write;
        let mut f = fs::File::create(&tmp).map_err(|e| format!("tmp: {e}"))?;
        f.write_all(json.as_bytes()).map_err(|e| format!("write: {e}"))?;
        let _ = f.sync_all();
    }
    fs::rename(&tmp, &dst).map_err(|e| format!("rename: {e}"))?;
    Ok(())
}

pub struct FitnessGlassApp {
    data: AppData,
    data_dir: PathBuf,
    #[cfg(target_os = "android")]
    android_app: Option<AndroidApp>,

    tab: Tab,
    tab_anim_start: f64,
    perfil_subtab: SubTabPerfil,

    logo_tex: Option<TextureHandle>,
    avatar_cache: HashMap<u32, (String, TextureHandle)>,

    // Bienvenida animada
    bienvenida_activa: bool,
    bienvenida_inicio: Option<f64>,
    bienvenida_salida_inicio: Option<f64>,

    // Configuración inicial (primera vez)
    onboarding_nombre: String,
    onboarding_objetivo: ObjetivoPersona,
    onboarding_inicio: Option<f64>,
    onboarding_error_nombre: bool,

    // Toast animado
    toast_msg: Option<String>,
    toast_es_error: bool,
    toast_inicio: Option<f64>,
    toast_duracion: f64,

    // Entrenamiento / temporizador de descanso
    dia_entrenar_sel: usize,
    sesion: Option<SesionActiva>,
    descanso_activo: bool,
    descanso_restante: f32,
    descanso_total: f32,
    ultimo_tick: Option<f64>,

    // Plan semanal
    plan_dia_sel: usize,
    plan_cat_filtro: Option<CategoriaEjercicio>,

    // Catálogo
    cat_filtro: Option<CategoriaEjercicio>,
    cat_busqueda: String,
    cat_expandido_id: Option<u32>,

    // Modales
    modal_reset_confirm: bool,
    modal_nuevo_perfil: bool,
    nuevo_perfil_nombre: String,
    nuevo_perfil_objetivo: ObjetivoPersona,
    nuevo_perfil_nivel: NivelPersona,
    modal_nuevo_ejercicio: bool,
    nuevo_ej_nombre: String,
    nuevo_ej_cat: CategoriaEjercicio,
    nuevo_ej_tipo: TipoMedida,
    nuevo_ej_desc: String,
    nuevo_ej_series: u32,
    nuevo_ej_valor: u32,
    nuevo_ej_descanso: u32,
    modal_borrar_perfil_id: Option<u32>,

    // Editor circular de avatar
    crop: Option<CropEditor>,
    esperando_galeria_para: Option<u32>,

    // Guardado automático atómico
    dirty: bool,
    dirty_desde: Option<f64>,
    aviso_guardado_err: bool,
}

impl FitnessGlassApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        data_dir: PathBuf,
        #[cfg(target_os = "android")] android_app: Option<AndroidApp>,
    ) -> Self {
        configurar_fuentes(&cc.egui_ctx);
        let data = leer_datos_disco(&data_dir);
        let hoy_idx = fecha_local_ahora(data.ajustes.zona_horaria_horas).dia_semana_idx;
        let palette = Palette::from_ajustes(&data.ajustes);
        aplicar_visuales(&cc.egui_ctx, &palette);
        let logo_tex = cargar_textura_logo(&cc.egui_ctx);

        let perfil_actual = data.perfiles.get(data.perfil_activo_idx());
        let onboarding_nombre = perfil_actual
            .filter(|p| p.tiene_nombre_personalizado())
            .map(|p| p.nombre.clone())
            .unwrap_or_default();
        let onboarding_objetivo = perfil_actual
            .map(|p| p.objetivo)
            .unwrap_or(ObjetivoPersona::Fuerza);

        Self {
            bienvenida_activa: data.ajustes.mostrar_bienvenida,
            data,
            data_dir,
            #[cfg(target_os = "android")]
            android_app,
            tab: Tab::Inicio,
            tab_anim_start: 0.0,
            perfil_subtab: SubTabPerfil::Perfil,
            logo_tex,
            avatar_cache: HashMap::new(),
            bienvenida_inicio: None,
            bienvenida_salida_inicio: None,
            onboarding_nombre,
            onboarding_objetivo,
            onboarding_inicio: None,
            onboarding_error_nombre: false,
            toast_msg: None,
            toast_es_error: false,
            toast_inicio: None,
            toast_duracion: 2.6,
            dia_entrenar_sel: hoy_idx,
            sesion: None,
            descanso_activo: false,
            descanso_restante: 0.0,
            descanso_total: 60.0,
            ultimo_tick: None,
            plan_dia_sel: hoy_idx,
            plan_cat_filtro: None,
            cat_filtro: None,
            cat_busqueda: String::new(),
            cat_expandido_id: None,
            modal_reset_confirm: false,
            modal_nuevo_perfil: false,
            nuevo_perfil_nombre: String::new(),
            nuevo_perfil_objetivo: ObjetivoPersona::Fuerza,
            nuevo_perfil_nivel: NivelPersona::Intermedio,
            modal_nuevo_ejercicio: false,
            nuevo_ej_nombre: String::new(),
            nuevo_ej_cat: CategoriaEjercicio::Pecho,
            nuevo_ej_tipo: TipoMedida::Repeticiones,
            nuevo_ej_desc: String::new(),
            nuevo_ej_series: 3,
            nuevo_ej_valor: 12,
            nuevo_ej_descanso: 60,
            modal_borrar_perfil_id: None,
            crop: None,
            esperando_galeria_para: None,
            dirty: false,
            dirty_desde: None,
            aviso_guardado_err: false,
        }
    }

    fn mostrar_toast(&mut self, msg: impl Into<String>, es_error: bool, now: f64) {
        self.toast_msg = Some(msg.into());
        self.toast_es_error = es_error;
        self.toast_inicio = Some(now);
        self.toast_duracion = if es_error { 3.6 } else { 2.4 };
    }

    fn marcar_sucio(&mut self, now: f64) {
        self.dirty = true;
        if self.dirty_desde.is_none() {
            self.dirty_desde = Some(now);
        }
    }

    fn guardar_ahora(&mut self, now: f64) {
        match guardar_datos_atomico(&self.data_dir, &self.data) {
            Ok(()) => {
                self.dirty = false;
                self.dirty_desde = None;
                self.aviso_guardado_err = false;
            }
            Err(e) => {
                if !self.aviso_guardado_err {
                    self.mostrar_toast(format!("No se pudo guardar: {e}"), true, now);
                    self.aviso_guardado_err = true;
                }
            }
        }
    }

    fn cambiar_tab(&mut self, nueva: Tab, now: f64) {
        if self.tab != nueva {
            self.tab = nueva;
            self.tab_anim_start = now;
        }
    }

    fn solicitar_galeria_para(&mut self, perfil_id: u32, now: f64) {
        self.esperando_galeria_para = Some(perfil_id);
        #[cfg(target_os = "android")]
        {
            let err = self.llamar_jni_galeria();
            if let Some(msg) = err {
                self.esperando_galeria_para = None;
                self.mostrar_toast(msg, true, now);
            }
        }
        #[cfg(not(target_os = "android"))]
        {
            self.esperando_galeria_para = None;
            self.mostrar_toast("La galería nativa está disponible en Android.", false, now);
        }
    }

    fn solicitar_texto_nativo(
        &mut self,
        tag: &str,
        titulo: &str,
        valor_inicial: &str,
        max_len: i32,
        es_nombre: bool,
        now: f64,
    ) {
        #[cfg(target_os = "android")]
        {
            if let Some(msg) =
                self.llamar_jni_texto(tag, titulo, valor_inicial, max_len, es_nombre)
            {
                self.mostrar_toast(msg, true, now);
            }
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = (tag, titulo, valor_inicial, max_len, es_nombre);
            self.mostrar_toast("Teclado nativo disponible en Android.", false, now);
        }
    }

    #[cfg(target_os = "android")]
    fn llamar_jni_galeria(&self) -> Option<String> {
        let app = self.android_app.as_ref()?;
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }
            .map_err(|e| format!("JNI VM: {e}"))
            .ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let activity = unsafe {
            jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject)
        };
        let res = env.call_method(&activity, "solicitarGaleria", "()V", &[]);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        res.err().map(|e| format!("No se pudo abrir la galería: {e}"))
    }

    #[cfg(target_os = "android")]
    fn llamar_jni_texto(
        &self,
        tag: &str,
        titulo: &str,
        valor_inicial: &str,
        max_len: i32,
        es_nombre: bool,
    ) -> Option<String> {
        let app = self.android_app.as_ref()?;
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let activity = unsafe {
            jni::objects::JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject)
        };
        let j_tag = env.new_string(tag).ok()?;
        let j_tit = env.new_string(titulo).ok()?;
        let j_val = env.new_string(valor_inicial).ok()?;
        let j_tag_obj = jni::objects::JObject::from(j_tag);
        let j_tit_obj = jni::objects::JObject::from(j_tit);
        let j_val_obj = jni::objects::JObject::from(j_val);
        let res = env.call_method(
            &activity,
            "solicitarTexto",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;IZ)V",
            &[
                jni::objects::JValue::Object(&j_tag_obj),
                jni::objects::JValue::Object(&j_tit_obj),
                jni::objects::JValue::Object(&j_val_obj),
                jni::objects::JValue::Int(max_len),
                jni::objects::JValue::Bool(if es_nombre {
                    jni::sys::JNI_TRUE
                } else {
                    jni::sys::JNI_FALSE
                }),
            ],
        );
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        res.err().map(|e| format!("No se pudo abrir el teclado: {e}"))
    }

    fn poll_nativo(&mut self, ctx: &egui::Context, now: f64) {
        // 1. Errores de galería
        let err_path = self.data_dir.join(FILE_PICKED_ERR);
        if err_path.exists() {
            let msg = fs::read_to_string(&err_path)
                .unwrap_or_else(|_| "Error al elegir la foto.".into());
            let _ = fs::remove_file(&err_path);
            self.esperando_galeria_para = None;
            self.mostrar_toast(msg.trim(), true, now);
        }

        // 2. Foto lista desde la galería
        let ready_img = self.data_dir.join(FILE_PICKED_READY);
        if ready_img.exists() {
            let crop_src = self.data_dir.join(FILE_CROP_SRC);
            let _ = fs::remove_file(&crop_src);
            let moved = fs::rename(&ready_img, &crop_src).is_ok()
                || (fs::copy(&ready_img, &crop_src).is_ok() && fs::remove_file(&ready_img).is_ok());
            if moved {
                let target_id = self
                    .esperando_galeria_para
                    .take()
                    .unwrap_or(self.data.perfil_activo_id);
                let cache_key = format!("crop_preview_{}", now.to_bits());
                if let Some((tex, img_w, img_h)) =
                    cargar_preview_foto(ctx, &cache_key, &crop_src, 1024)
                {
                    self.crop = Some(CropEditor {
                        perfil_id: target_id,
                        origen_path: crop_src,
                        tex,
                        img_w,
                        img_h,
                        zoom: 1.0,
                        cx: 0.5,
                        cy: 0.5,
                        arrastrando: false,
                        abierto_en: now,
                    });
                } else {
                    self.mostrar_toast("No se pudo cargar la vista previa de la foto.", true, now);
                }
            } else {
                let _ = fs::remove_file(&ready_img);
                self.esperando_galeria_para = None;
            }
        }

        // 3. Texto recibido desde el teclado nativo de Android
        let ready_txt = self.data_dir.join(FILE_TEXT_READY);
        if ready_txt.exists() {
            if let Ok(raw) = fs::read_to_string(&ready_txt) {
                let _ = fs::remove_file(&ready_txt);
                let mut parts = raw.splitn(2, '\n');
                let tag = parts.next().unwrap_or("").trim();
                let valor = parts.next().unwrap_or("").trim().to_owned();
                self.aplicar_texto_nativo(tag, valor, now);
            } else {
                let _ = fs::remove_file(&ready_txt);
            }
        }
    }

    fn aplicar_texto_nativo(&mut self, tag: &str, valor: String, now: f64) {
        match tag {
            "onboarding_nombre" => {
                self.onboarding_nombre = valor;
                if !self.onboarding_nombre.trim().is_empty() {
                    self.onboarding_error_nombre = false;
                }
            }
            "perfil_editar_nombre" => {
                if !valor.is_empty() {
                    let idx = self.data.perfil_activo_idx();
                    if let Some(p) = self.data.perfiles.get_mut(idx) {
                        p.nombre = valor;
                        self.guardar_ahora(now);
                        self.mostrar_toast("Nombre actualizado", false, now);
                    }
                }
            }
            "perfil_nuevo_nombre" => {
                self.nuevo_perfil_nombre = valor;
            }
            "dia_nombre_rutina" => {
                let idx = self.data.perfil_activo_idx();
                let d = self.plan_dia_sel;
                if let Some(pd) = self
                    .data
                    .perfiles
                    .get_mut(idx)
                    .and_then(|p| p.plan_semanal.get_mut(d))
                {
                    pd.nombre_rutina = if valor.is_empty() {
                        if pd.activo {
                            "Rutina del día".into()
                        } else {
                            "Descanso".into()
                        }
                    } else {
                        valor
                    };
                    self.marcar_sucio(now);
                }
            }
            "buscar_catalogo" => {
                self.cat_busqueda = valor;
            }
            "ej_nuevo_nombre" => {
                self.nuevo_ej_nombre = valor;
            }
            "ej_nuevo_desc" => {
                self.nuevo_ej_desc = valor;
            }
            _ => {}
        }
    }

    fn obtener_avatar_tex(
        &mut self,
        ctx: &egui::Context,
        perfil_id: u32,
        avatar_path: Option<&str>,
    ) -> Option<&TextureHandle> {
        let path_str = match avatar_path {
            Some(s) if !s.trim().is_empty() => s,
            _ => {
                self.avatar_cache.remove(&perfil_id);
                return None;
            }
        };
        let p = Path::new(path_str);
        if !p.exists() {
            self.avatar_cache.remove(&perfil_id);
            return None;
        }
        let necesita = match self.avatar_cache.get(&perfil_id) {
            Some((cached, _)) => cached != path_str,
            None => true,
        };
        if necesita {
            let key = format!("avatar_{perfil_id}_{path_str}");
            if let Some(tex) = cargar_avatar_circular(ctx, &key, p) {
                self.avatar_cache.insert(perfil_id, (path_str.to_owned(), tex));
            } else {
                self.avatar_cache.remove(&perfil_id);
                return None;
            }
        }
        self.avatar_cache.get(&perfil_id).map(|(_, t)| t)
    }

    fn perfil_actual(&self) -> &PerfilPersona {
        &self.data.perfiles[self.data.perfil_activo_idx()]
    }

    fn iniciar_sesion_dia(&mut self, dia_idx: usize, now: f64) {
        let p_idx = self.data.perfil_activo_idx();
        let perfil = &self.data.perfiles[p_idx];
        let Some(plan) = perfil.plan_semanal.get(dia_idx) else {
            return;
        };
        if !plan.activo || plan.ejercicio_ids.is_empty() {
            self.mostrar_toast("Este día aún no tiene ejercicios asignados.", true, now);
            return;
        }

        let mut items = Vec::with_capacity(plan.ejercicio_ids.len());
        for &eid in &plan.ejercicio_ids {
            let Some(ej) = self.data.buscar_ejercicio(eid) else {
                continue;
            };
            let cfg = perfil.ejercicios.iter().find(|c| c.ejercicio_id == eid);
            let (series, valor, desc) = match cfg {
                Some(c) => (c.series, c.valor, c.descanso_secs),
                None => (
                    3,
                    if matches!(ej.tipo, TipoMedida::Repeticiones) {
                        12
                    } else {
                        40
                    },
                    self.data.ajustes.descanso_default_secs,
                ),
            };
            items.push(ItemSesion {
                ejercicio_id: eid,
                series_total: series.max(1),
                series_hechas: 0,
                valor,
                descanso_secs: desc,
                es_tiempo: matches!(ej.tipo, TipoMedida::TiempoSegs),
            });
        }

        if items.is_empty() {
            self.mostrar_toast("No hay ejercicios válidos en este día.", true, now);
            return;
        }

        self.sesion = Some(SesionActiva {
            dia_idx,
            rutina: plan.nombre_rutina.clone(),
            inicio_secs: unix_now_secs(),
            items,
            completada: false,
        });
        self.descanso_activo = false;
        self.descanso_restante = 0.0;
        self.dia_entrenar_sel = dia_idx;
        self.cambiar_tab(Tab::Entrenar, now);
    }

    fn guardar_sesion_en_historial(&mut self, now: f64) {
        let Some(ses) = self.sesion.take() else {
            return;
        };
        let hechos = ses.ejercicios_terminados();
        let series = ses.series_hechas_total();
        if series == 0 {
            self.mostrar_toast("Sesión cerrada sin series registradas.", false, now);
            return;
        }
        let elapsed = unix_now_secs().saturating_sub(ses.inicio_secs);
        let mins = ((elapsed as f32 / 60.0).ceil() as u32).max(1);
        let fecha = fecha_local_ahora(self.data.ajustes.zona_horaria_horas);
        let reg = RegistroSesion {
            fecha: formato_fecha_corta(fecha),
            dia_nombre: DIAS_LARGO[ses.dia_idx.min(6)].to_owned(),
            rutina: ses.rutina,
            ejercicios_hechos: hechos,
            series_totales: series,
            duracion_mins: mins,
        };
        let p_idx = self.data.perfil_activo_idx();
        self.data.perfiles[p_idx].historial.insert(0, reg);
        if self.data.perfiles[p_idx].historial.len() > 60 {
            self.data.perfiles[p_idx].historial.truncate(60);
        }
        self.descanso_activo = false;
        self.descanso_restante = 0.0;
        self.guardar_ahora(now);
        self.mostrar_toast("¡Entrenamiento guardado!", false, now);
    }

    fn restablecer_todo(&mut self, now: f64) {
        // Eliminar avatares locales guardados
        if let Ok(rd) = fs::read_dir(&self.data_dir) {
            for ent in rd.flatten() {
                let name = ent.file_name().to_string_lossy().to_string();
                if name.starts_with("avatar_p") || name == FILE_CROP_SRC || name == FILE_PICKED_READY
                {
                    let _ = fs::remove_file(ent.path());
                }
            }
        }
        self.avatar_cache.clear();
        self.data = crate::data::datos_iniciales();
        self.data.ajustes.onboarding_completado = false;
        self.data.sanitize();

        self.tab = Tab::Inicio;
        self.tab_anim_start = now;
        self.perfil_subtab = SubTabPerfil::Perfil;
        self.sesion = None;
        self.descanso_activo = false;
        self.descanso_restante = 0.0;
        self.onboarding_nombre.clear();
        self.onboarding_objetivo = ObjetivoPersona::Fuerza;
        self.onboarding_inicio = Some(now);
        self.onboarding_error_nombre = false;
        self.cat_expandido_id = None;
        self.cat_busqueda.clear();
        self.modal_reset_confirm = false;
        self.guardar_ahora(now);
        self.mostrar_toast("App restablecida. Configura tu perfil.", false, now);
    }
}

impl FitnessGlassApp {
    fn dibujar_bienvenida(&mut self, ctx: &egui::Context, p: &Palette, screen: Rect, now: f64) {
        let start = *self.bienvenida_inicio.get_or_insert(now);
        let animar = self.data.ajustes.animaciones_fluidas;
        let elapsed = (now - start).max(0.0) as f32;

        // Salida automática tras 2.1 s (o antes al tocar la pantalla)
        if self.bienvenida_salida_inicio.is_none() && elapsed >= 2.15 {
            self.bienvenida_salida_inicio = Some(now);
        }

        let fade_out = match self.bienvenida_salida_inicio {
            Some(ts) => {
                ((now - ts).max(0.0) as f32 / if animar { 0.42 } else { 0.05 }).clamp(0.0, 1.0)
            }
            None => 0.0,
        };

        if fade_out >= 1.0 {
            self.bienvenida_activa = false;
            self.bienvenida_salida_inicio = None;
            if !self.data.ajustes.onboarding_completado && self.onboarding_inicio.is_none() {
                self.onboarding_inicio = Some(now);
            }
            return;
        }

        let alpha_global = 1.0 - ease_in_out(fade_out);
        let t_logo = if animar {
            ease_out_back((elapsed / 0.62).clamp(0.0, 1.0))
        } else {
            1.0
        };
        let t_titulo = if animar {
            ease_out_cubic(((elapsed - 0.16) / 0.52).clamp(0.0, 1.0))
        } else {
            1.0
        };
        let t_sub = if animar {
            ease_out_cubic(((elapsed - 0.42) / 0.52).clamp(0.0, 1.0))
        } else {
            1.0
        };
        let t_bar = (elapsed / 2.15).clamp(0.0, 1.0);

        let (pid, pnombre, pcolor, ppath, personalizado) = {
            let pf = self.perfil_actual();
            (
                pf.id,
                pf.nombre.clone(),
                pf.avatar_color_idx,
                pf.avatar_path.clone(),
                self.data.ajustes.onboarding_completado && pf.tiene_nombre_personalizado(),
            )
        };
        let avatar_tex = if personalizado {
            self.obtener_avatar_tex(ctx, pid, ppath.as_deref()).cloned()
        } else {
            None
        };
        let logo_id = self.logo_tex.as_ref().map(|t| t.id());

        let mut tocar_omitir = false;
        egui::Area::new(Id::new("overlay_bienvenida"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                if resp.clicked() && elapsed > 0.25 {
                    tocar_omitir = true;
                }
                let painter = ui.painter();

                let bg_a = (255.0 * alpha_global).round() as u8;
                painter.rect_filled(
                    rect,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(
                        p.bg_solid.r(),
                        p.bg_solid.g(),
                        p.bg_solid.b(),
                        bg_a,
                    ),
                );

                // Halos ambientales suaves
                let halo_c = egui::pos2(rect.center().x, rect.center().y - 54.0);
                let halo_r = rect.width().min(420.0) * 0.55 * (0.85 + 0.15 * t_titulo);
                painter.circle_filled(
                    halo_c,
                    halo_r,
                    Color32::from_rgba_unmultiplied(
                        p.accent.r(),
                        p.accent.g(),
                        p.accent.b(),
                        (24.0 * alpha_global * t_titulo).round() as u8,
                    ),
                );

                let cy = rect.center().y - 34.0;
                let logo_sz = 92.0 * (0.72 + 0.28 * t_logo.clamp(0.0, 1.15));
                let logo_center = egui::pos2(rect.center().x, cy - 66.0 + (1.0 - t_titulo) * 14.0);
                if let Some(lid) = logo_id {
                    let lr = Rect::from_center_size(logo_center, Vec2::splat(logo_sz));
                    painter.image(
                        lid,
                        lr,
                        Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::from_rgba_unmultiplied(255, 255, 255, bg_a),
                    );
                } else {
                    painter.circle_filled(
                        logo_center,
                        logo_sz * 0.45,
                        Color32::from_rgba_unmultiplied(
                            p.accent.r(),
                            p.accent.g(),
                            p.accent.b(),
                            bg_a,
                        ),
                    );
                    dibujar_icono(
                        painter,
                        Icono::Entrenar,
                        logo_center,
                        logo_sz * 0.46,
                        Color32::from_rgba_unmultiplied(
                            p.on_accent.r(),
                            p.on_accent.g(),
                            p.on_accent.b(),
                            bg_a,
                        ),
                        2.6,
                    );
                }

                let t1_a = (255.0 * alpha_global * t_titulo).round() as u8;
                let t1_col = Color32::from_rgba_unmultiplied(
                    p.text_primary.r(),
                    p.text_primary.g(),
                    p.text_primary.b(),
                    t1_a,
                );
                let y_title = cy + 12.0 + (1.0 - t_titulo) * 18.0;
                painter.text(
                    snap_pos(painter, egui::pos2(rect.center().x, y_title)),
                    Align2::CENTER_CENTER,
                    "Bienvenido a Fitness Glass",
                    font_bold(p.fs(22.0)),
                    t1_col,
                );

                // Nombre y avatar únicamente si el usuario ya personalizó su perfil
                if personalizado {
                    let t2_a = (255.0 * alpha_global * t_sub).round() as u8;
                    let y_prof = y_title + 48.0 + (1.0 - t_sub) * 16.0;
                    let row_center = egui::pos2(rect.center().x, y_prof);
                    let av_r = 22.0;

                    let name_font = font_bold(p.fs(15.5));
                    let name_gal = painter.layout_no_wrap(pnombre.clone(), name_font.clone(), t1_col);
                    let total_w = av_r * 2.0 + 12.0 + name_gal.size().x;
                    let start_x = row_center.x - total_w * 0.5;

                    let av_c = egui::pos2(start_x + av_r, row_center.y);
                    let pill_r = Rect::from_center_size(
                        row_center,
                        egui::vec2((total_w + 26.0).min(rect.width() - 48.0), 54.0),
                    );
                    painter.rect_filled(
                        pill_r,
                        Rounding::same(27.0),
                        Color32::from_rgba_unmultiplied(
                            p.glass_fill.r(),
                            p.glass_fill.g(),
                            p.glass_fill.b(),
                            (235.0 * alpha_global * t_sub).round() as u8,
                        ),
                    );
                    painter.rect_stroke(
                        pill_r,
                        Rounding::same(27.0),
                        Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(
                                p.accent.r(),
                                p.accent.g(),
                                p.accent.b(),
                                (130.0 * alpha_global * t_sub).round() as u8,
                            ),
                        ),
                    );

                    if t_sub > 0.25 {
                        dibujar_avatar_perfil(
                            painter,
                            av_c,
                            av_r,
                            pcolor,
                            &pnombre,
                            avatar_tex.as_ref(),
                            p.es_claro,
                        );
                    }
                    painter.text(
                        snap_pos(painter, egui::pos2(start_x + av_r * 2.0 + 12.0, row_center.y)),
                        Align2::LEFT_CENTER,
                        &pnombre,
                        name_font,
                        Color32::from_rgba_unmultiplied(
                            p.text_primary.r(),
                            p.text_primary.g(),
                            p.text_primary.b(),
                            t2_a,
                        ),
                    );
                }

                // Barra de progreso sutil inferior
                let bw = (rect.width() * 0.42).clamp(110.0, 175.0);
                let by = rect.bottom() - self.data.ajustes.margen_inferior - 54.0;
                let bar_bg =
                    Rect::from_center_size(egui::pos2(rect.center().x, by), egui::vec2(bw, 4.0));
                painter.rect_filled(
                    bar_bg,
                    Rounding::same(2.0),
                    Color32::from_rgba_unmultiplied(
                        p.track_idle.r(),
                        p.track_idle.g(),
                        p.track_idle.b(),
                        (210.0 * alpha_global).round() as u8,
                    ),
                );
                let fill_w = (bw * t_bar).max(4.0);
                let bar_fg = Rect::from_min_size(bar_bg.min, egui::vec2(fill_w, 4.0));
                painter.rect_filled(
                    bar_fg,
                    Rounding::same(2.0),
                    Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), bg_a),
                );
                painter.text(
                    snap_pos(painter, egui::pos2(rect.center().x, by + 20.0)),
                    Align2::CENTER_CENTER,
                    "Toca para continuar",
                    font_reg(p.fs(11.5)),
                    Color32::from_rgba_unmultiplied(
                        p.text_muted.r(),
                        p.text_muted.g(),
                        p.text_muted.b(),
                        (210.0 * alpha_global * t_sub).round() as u8,
                    ),
                );
            });

        if tocar_omitir && self.bienvenida_salida_inicio.is_none() {
            self.bienvenida_salida_inicio = Some(now);
        }
        ctx.request_repaint();
    }

    fn dibujar_onboarding(&mut self, ctx: &egui::Context, p: &Palette, screen: Rect, now: f64) {
        let start = *self.onboarding_inicio.get_or_insert(now);
        let animar = self.data.ajustes.animaciones_fluidas;
        let t_in = if animar {
            ease_out_cubic(((now - start).max(0.0) as f32 / 0.45).clamp(0.0, 1.0))
        } else {
            1.0
        };
        if t_in < 1.0 {
            ctx.request_repaint();
        }

        let (pid, pcolor, ppath) = {
            let pf = self.perfil_actual();
            (pf.id, pf.avatar_color_idx, pf.avatar_path.clone())
        };
        let avatar_tex = self.obtener_avatar_tex(ctx, pid, ppath.as_deref()).cloned();
        let top_pad = self.data.ajustes.margen_superior;
        let bot_pad = self.data.ajustes.margen_inferior;

        let mut pedir_foto = false;
        let mut quitar_foto = false;
        let mut pedir_nombre = false;
        let mut sel_obj: Option<ObjetivoPersona> = None;
        let mut confirmar = false;

        egui::Area::new(Id::new("overlay_onboarding"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (full_rect, _) = ui.allocate_exact_size(screen.size(), Sense::hover());
                dibujar_fondo(
                    ui.painter(),
                    full_rect,
                    p,
                    self.data.ajustes.fondo_animado,
                    now,
                );

                let content_rect = Rect::from_min_max(
                    egui::pos2(
                        full_rect.left() + 18.0,
                        full_rect.top() + top_pad + 14.0 + (1.0 - t_in) * 24.0,
                    ),
                    egui::pos2(full_rect.right() - 18.0, full_rect.bottom() - bot_pad - 14.0),
                );
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(content_rect)
                        .layout(Layout::top_down(Align::Center)),
                );

                ScrollArea::vertical()
                    .id_salt("scroll_onboarding")
                    .auto_shrink([false, false])
                    .show(&mut child, |ui| {
                        ui.set_width(content_rect.width());
                        ui.add_space(10.0);

                        ui.label(rich_bold("Configura tu perfil", p.fs(24.0), p.text_primary));
                        ui.add_space(4.0);
                        ui.label(rich_reg(
                            "Añade tu nombre y una foto para personalizar Fitness Glass.",
                            p.fs(13.2),
                            p.text_secondary,
                        ));
                        ui.add_space(18.0);

                        glass_card_hero(p, 24.0).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.vertical_centered(|ui| {
                                ui.add_space(4.0);
                                let preview_nom = if self.onboarding_nombre.trim().is_empty() {
                                    "A"
                                } else {
                                    self.onboarding_nombre.trim()
                                };
                                let (av_rect, av_resp) =
                                    ui.allocate_exact_size(Vec2::splat(118.0), Sense::click());
                                if av_resp.clicked() {
                                    pedir_foto = true;
                                }
                                let c = av_rect.center();
                                ui.painter().circle_filled(
                                    c,
                                    58.0,
                                    Color32::from_rgba_unmultiplied(
                                        p.accent.r(),
                                        p.accent.g(),
                                        p.accent.b(),
                                        24,
                                    ),
                                );
                                dibujar_avatar_perfil(
                                    ui.painter(),
                                    c,
                                    50.0,
                                    pcolor,
                                    preview_nom,
                                    avatar_tex.as_ref(),
                                    p.es_claro,
                                );
                                // Botón de cámara en la esquina del avatar
                                let cam_c = egui::pos2(c.x + 36.0, c.y + 36.0);
                                ui.painter().circle_filled(cam_c, 16.5, p.accent);
                                ui.painter().circle_stroke(
                                    cam_c,
                                    16.5,
                                    Stroke::new(2.0, p.glass_fill_hero),
                                );
                                dibujar_icono(
                                    ui.painter(),
                                    Icono::Camara,
                                    cam_c,
                                    15.0,
                                    p.on_accent,
                                    1.8,
                                );

                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    let has_foto = ppath.is_some();
                                    let bw = if has_foto {
                                        ((ui.available_width() - 8.0) * 0.5).max(100.0)
                                    } else {
                                        (ui.available_width() * 0.72).max(150.0)
                                    };
                                    if !has_foto {
                                        let pad = (ui.available_width() - bw).max(0.0) * 0.5;
                                        ui.add_space(pad);
                                    }
                                    let lbl = if has_foto {
                                        "Cambiar foto"
                                    } else {
                                        "Elegir foto de galería"
                                    };
                                    if btn_suave(ui, p, lbl, 38.0, bw, animar).clicked() {
                                        pedir_foto = true;
                                    }
                                    if has_foto
                                        && btn_suave(ui, p, "Quitar", 38.0, bw, animar).clicked()
                                    {
                                        quitar_foto = true;
                                    }
                                });
                            });

                            ui.add_space(16.0);
                            ui.label(rich_bold("Tu nombre", p.fs(13.5), p.text_primary));
                            ui.add_space(4.0);
                            if campo_texto_nativo(
                                ui,
                                p,
                                &self.onboarding_nombre,
                                "Ej. Alex",
                                46.0,
                            )
                            .clicked()
                            {
                                pedir_nombre = true;
                            }
                            if self.onboarding_error_nombre {
                                ui.add_space(4.0);
                                ui.label(rich_reg(
                                    "Toca el campo de arriba y escribe tu nombre para empezar.",
                                    p.fs(12.0),
                                    p.danger,
                                ));
                            } else {
                                ui.add_space(3.0);
                                ui.label(rich_reg(
                                    "Toca para abrir el teclado de tu teléfono.",
                                    p.fs(11.6),
                                    p.text_muted,
                                ));
                            }

                            ui.add_space(14.0);
                            ui.label(rich_bold("Objetivo principal", p.fs(13.5), p.text_primary));
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                                for obj in ObjetivoPersona::todos() {
                                    if chip_compacto(
                                        ui,
                                        p,
                                        obj.nombre(),
                                        self.onboarding_objetivo == obj,
                                        animar,
                                    )
                                    .clicked()
                                    {
                                        sel_obj = Some(obj);
                                    }
                                }
                            });
                        });

                        ui.add_space(18.0);
                        if btn_acento(ui, p, "Guardar y comenzar", 50.0, 0.0, animar).clicked() {
                            confirmar = true;
                        }
                        ui.add_space(12.0);
                    });
            });

        if pedir_foto {
            self.solicitar_galeria_para(pid, now);
        }
        if quitar_foto {
            let idx = self.data.perfil_activo_idx();
            if let Some(pf) = self.data.perfiles.get_mut(idx) {
                pf.avatar_path = None;
            }
            self.avatar_cache.remove(&pid);
            self.guardar_ahora(now);
        }
        if pedir_nombre {
            let actual = self.onboarding_nombre.clone();
            self.solicitar_texto_nativo("onboarding_nombre", "Tu nombre", &actual, 28, true, now);
        }
        if let Some(obj) = sel_obj {
            self.onboarding_objetivo = obj;
        }
        if confirmar {
            let limpio = self.onboarding_nombre.trim().to_owned();
            if limpio.is_empty() {
                self.onboarding_error_nombre = true;
                self.mostrar_toast("Escribe tu nombre antes de continuar.", true, now);
            } else {
                let idx = self.data.perfil_activo_idx();
                if let Some(pf) = self.data.perfiles.get_mut(idx) {
                    pf.nombre = limpio.clone();
                    pf.objetivo = self.onboarding_objetivo;
                }
                self.data.ajustes.onboarding_completado = true;
                self.tab = Tab::Inicio;
                self.tab_anim_start = now;
                self.guardar_ahora(now);
                self.mostrar_toast(format!("¡Listo, {limpio}! A entrenar."), false, now);
            }
        }
    }

    fn dibujar_dock(&mut self, ctx: &egui::Context, p: &Palette, screen: Rect, now: f64) {
        let animar = self.data.ajustes.animaciones_fluidas;
        let dock_h = 62.0;
        let dock_w = (screen.width() - 24.0).clamp(260.0, 460.0);
        let dock_y = screen.bottom() - self.data.ajustes.margen_inferior - dock_h - 8.0;
        let dock_rect = Rect::from_min_size(
            egui::pos2(screen.center().x - dock_w * 0.5, dock_y),
            egui::vec2(dock_w, dock_h),
        );

        let target_idx = self.tab.index() as f32;
        let slide_idx = if animar {
            ctx.animate_value_with_time(Id::new("dock_pill_idx"), target_idx, 0.24)
        } else {
            target_idx
        };

        let mut click_tab: Option<Tab> = None;
        egui::Area::new(Id::new("dock_flotante"))
            .order(egui::Order::Middle)
            .fixed_pos(dock_rect.min)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(dock_rect.size(), Sense::hover());
                let painter = ui.painter();

                painter.rect_filled(
                    rect.translate(egui::vec2(0.0, 5.0)),
                    Rounding::same(dock_h * 0.5),
                    p.glass_shadow_deep,
                );
                painter.rect_filled(rect, Rounding::same(dock_h * 0.5), p.dock_fill);
                painter.rect_stroke(
                    rect,
                    Rounding::same(dock_h * 0.5),
                    Stroke::new(1.0, p.glass_rim_top),
                );

                let pad_x = 6.0;
                let inner_w = rect.width() - pad_x * 2.0;
                let cell_w = inner_w / 5.0;

                // Indicador cápsula deslizante animado
                let pill_rect = Rect::from_min_size(
                    egui::pos2(
                        rect.left() + pad_x + slide_idx * cell_w + 2.0,
                        rect.top() + 6.0,
                    ),
                    egui::vec2(cell_w - 4.0, dock_h - 12.0),
                );
                painter.rect_filled(
                    pill_rect,
                    Rounding::same((dock_h - 12.0) * 0.5),
                    Color32::from_rgba_unmultiplied(
                        p.accent.r(),
                        p.accent.g(),
                        p.accent.b(),
                        if p.es_claro { 42 } else { 44 },
                    ),
                );
                painter.rect_stroke(
                    pill_rect,
                    Rounding::same((dock_h - 12.0) * 0.5),
                    Stroke::new(1.0, p.accent_line),
                );

                for t in Tab::todas() {
                    let i = t.index();
                    let cell = Rect::from_min_size(
                        egui::pos2(rect.left() + pad_x + i as f32 * cell_w, rect.top()),
                        egui::vec2(cell_w, dock_h),
                    );
                    let resp = ui.interact(cell, Id::new(("dock_item", i)), Sense::click());
                    if resp.clicked() {
                        click_tab = Some(t);
                    }
                    let activo = self.tab == t;
                    let col = if activo { p.accent } else { p.text_secondary };
                    let bounce = if animar && activo {
                        let dt = ((now - self.tab_anim_start).max(0.0) as f32 / 0.28).clamp(0.0, 1.0);
                        (dt * std::f32::consts::PI).sin() * 2.5
                    } else {
                        0.0
                    };
                    let icon_c = egui::pos2(cell.center().x, cell.top() + 22.0 - bounce);
                    dibujar_icono(
                        painter,
                        t.icono(),
                        icon_c,
                        18.0,
                        col,
                        if activo { 2.0 } else { 1.6 },
                    );
                    painter.text(
                        snap_pos(painter, egui::pos2(cell.center().x, cell.bottom() - 15.0)),
                        Align2::CENTER_CENTER,
                        t.label(),
                        if activo {
                            font_bold(p.fs(11.0))
                        } else {
                            font_reg(p.fs(11.0))
                        },
                        col,
                    );
                }
            });

        if let Some(t) = click_tab {
            self.cambiar_tab(t, now);
        }
    }

    fn dibujar_toast(&mut self, ctx: &egui::Context, p: &Palette, screen: Rect, now: f64) {
        let (Some(msg), Some(t0)) = (self.toast_msg.clone(), self.toast_inicio) else {
            return;
        };
        let elapsed = (now - t0).max(0.0);
        if elapsed >= self.toast_duracion {
            self.toast_msg = None;
            self.toast_inicio = None;
            return;
        }
        ctx.request_repaint();

        let fade_in = ease_out_cubic((elapsed as f32 / 0.24).clamp(0.0, 1.0));
        let fade_out =
            ease_in_out(((self.toast_duracion - elapsed) as f32 / 0.28).clamp(0.0, 1.0));
        let vis = fade_in.min(fade_out);
        let alpha = (250.0 * vis).round() as u8;
        let bg = if self.toast_es_error {
            Color32::from_rgba_unmultiplied(p.danger.r(), p.danger.g(), p.danger.b(), alpha)
        } else {
            Color32::from_rgba_unmultiplied(
                p.glass_fill_elevated.r(),
                p.glass_fill_elevated.g(),
                p.glass_fill_elevated.b(),
                alpha,
            )
        };
        let fg = if self.toast_es_error {
            Color32::from_rgba_unmultiplied(255, 250, 250, alpha)
        } else {
            Color32::from_rgba_unmultiplied(
                p.text_primary.r(),
                p.text_primary.g(),
                p.text_primary.b(),
                alpha,
            )
        };
        let stroke_col = if self.toast_es_error {
            Color32::TRANSPARENT
        } else {
            Color32::from_rgba_unmultiplied(
                p.accent.r(),
                p.accent.g(),
                p.accent.b(),
                (180.0 * vis).round() as u8,
            )
        };

        let y = screen.top() + self.data.ajustes.margen_superior + 10.0 + (1.0 - fade_in) * -14.0;
        egui::Area::new(Id::new("toast_overlay"))
            .order(egui::Order::Tooltip)
            .fixed_pos(egui::pos2(screen.left() + 18.0, y))
            .show(ctx, |ui| {
                let max_w = (screen.width() - 36.0).max(180.0);
                ui.set_max_width(max_w);
                egui::Frame::none()
                    .fill(bg)
                    .stroke(Stroke::new(1.1, stroke_col))
                    .rounding(Rounding::same(16.0))
                    .inner_margin(Margin::symmetric(14.0, 10.0))
                    .show(ui, |ui| {
                        ui.label(rich_bold(msg, p.fs(12.8), fg));
                    });
            });
    }

    fn ui_inicio(&mut self, ui: &mut egui::Ui, p: &Palette, now: f64) {
        let animar = self.data.ajustes.animaciones_fluidas;
        let fecha = fecha_local_ahora(self.data.ajustes.zona_horaria_horas);
        let hoy_idx = fecha.dia_semana_idx;
        let saludo = saludo_por_hora(self.data.ajustes.zona_horaria_horas);

        let (
            pid,
            pnombre,
            pcolor,
            ppath,
            dias_activos,
            ejs_activos,
            series_hist,
            mins_hist,
            hoy_plan,
            historial_rec,
            plan_activo_flags,
            objetivo_str,
            nivel_str,
        ) = {
            let pf = self.perfil_actual();
            let pd = pf.plan_semanal.get(hoy_idx).cloned().unwrap_or_default();
            let flags: Vec<bool> = pf.plan_semanal.iter().map(|d| d.activo).collect();
            let hist: Vec<RegistroSesion> = pf.historial.iter().take(4).cloned().collect();
            (
                pf.id,
                pf.nombre.clone(),
                pf.avatar_color_idx,
                pf.avatar_path.clone(),
                pf.dias_activos(),
                pf.ejercicios_activos(),
                pf.total_series_historial(),
                pf.total_minutos_historial(),
                pd,
                hist,
                flags,
                pf.objetivo.nombre(),
                pf.nivel.nombre(),
            )
        };
        let avatar_tex = self.obtener_avatar_tex(ui.ctx(), pid, ppath.as_deref()).cloned();

        let mut ir_entrenar = false;
        let mut ir_plan = false;
        let mut ir_perfil = false;
        let mut iniciar_hoy = false;
        let mut abrir_dia_plan: Option<usize> = None;

        // Encabezado con avatar
        ui.horizontal(|ui| {
            let (av_r, av_resp) = ui.allocate_exact_size(Vec2::splat(48.0), Sense::click());
            if av_resp.clicked() {
                ir_perfil = true;
            }
            dibujar_avatar_perfil(
                ui.painter(),
                av_r.center(),
                22.0,
                pcolor,
                &pnombre,
                avatar_tex.as_ref(),
                p.es_claro,
            );
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(rich_reg(
                    format!("{saludo} · {}", DIAS_LARGO[hoy_idx]),
                    p.fs(12.2),
                    p.text_secondary,
                ));
                ui.label(rich_bold(&pnombre, p.fs(20.0), p.text_primary));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                crate::theme::badge_pill(
                    ui,
                    p,
                    objetivo_str,
                    p.accent,
                    Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 30),
                );
            });
        });

        ui.add_space(10.0);

        // Tarjeta hero del día
        glass_card_hero(p, 22.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let tiene_sesion = self.sesion.is_some();
            ui.horizontal(|ui| {
                ui.label(rich_bold(
                    if tiene_sesion {
                        "SESIÓN EN CURSO"
                    } else if hoy_plan.activo {
                        "ENTRENAMIENTO DE HOY"
                    } else {
                        "DÍA DE DESCANSO"
                    },
                    p.fs(11.5),
                    p.accent,
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(rich_reg(formato_fecha_corta(fecha), p.fs(11.5), p.text_muted));
                });
            });
            ui.add_space(4.0);

            if let Some(ses) = &self.sesion {
                let hechas = ses.series_hechas_total();
                let meta = ses.series_meta_total().max(1);
                let frac = hechas as f32 / meta as f32;
                ui.label(rich_bold(&ses.rutina, p.fs(20.0), p.text_primary));
                ui.add_space(2.0);
                ui.label(rich_reg(
                    format!("{hechas} de {meta} series completadas"),
                    p.fs(13.0),
                    p.text_secondary,
                ));
                ui.add_space(8.0);
                barra_progreso(ui, p, frac, 7.0, p.accent, "inicio_ses_prog", animar);
                ui.add_space(10.0);
                if btn_acento(ui, p, "Continuar sesión", 44.0, 0.0, animar).clicked() {
                    ir_entrenar = true;
                }
            } else if hoy_plan.activo && !hoy_plan.ejercicio_ids.is_empty() {
                ui.label(rich_bold(&hoy_plan.nombre_rutina, p.fs(20.0), p.text_primary));
                ui.add_space(2.0);
                ui.label(rich_reg(
                    format!(
                        "{} ejercicios programados · Nivel {nivel_str}",
                        hoy_plan.ejercicio_ids.len()
                    ),
                    p.fs(13.0),
                    p.text_secondary,
                ));
                ui.add_space(10.0);
                let bw = ((ui.available_width() - 8.0) * 0.5).max(100.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if btn_acento(ui, p, "Empezar ahora", 44.0, bw + 18.0, animar).clicked() {
                        iniciar_hoy = true;
                    }
                    if btn_suave(ui, p, "Ver plan", 44.0, (bw - 18.0).max(86.0), animar).clicked() {
                        ir_plan = true;
                    }
                });
            } else {
                ui.label(rich_bold("Recuperación activa", p.fs(19.0), p.text_primary));
                ui.add_space(2.0);
                ui.label(rich_reg(
                    "Hoy no tienes rutina asignada. Puedes editar tu semana o entrenar otro día.",
                    p.fs(13.0),
                    p.text_secondary,
                ));
                ui.add_space(10.0);
                let bw = ((ui.available_width() - 8.0) * 0.5).max(100.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if btn_acento(ui, p, "Armar plan", 42.0, bw, animar).clicked() {
                        ir_plan = true;
                    }
                    if btn_suave(ui, p, "Elegir día", 42.0, bw, animar).clicked() {
                        ir_entrenar = true;
                    }
                });
            }
        });

        ui.add_space(10.0);

        // Resumen semanal compacto (L M X J V S D)
        glass_card(p, 20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo_seccion(ui, p, "Tu semana", Some("Toca un día para editar su rutina"));
            let w = ui.available_width();
            let gap = 5.0;
            let cw = ((w - gap * 6.0) / 7.0).max(30.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for d in 0..7 {
                    let activo = plan_activo_flags.get(d).copied().unwrap_or(false);
                    let es_hoy = d == hoy_idx;
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(cw, 48.0), Sense::click());
                    if resp.clicked() {
                        abrir_dia_plan = Some(d);
                    }
                    let bg = if es_hoy {
                        p.pill_active_bg
                    } else if activo {
                        Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 36)
                    } else {
                        p.glass_surface_subtle
                    };
                    let fg = if es_hoy {
                        p.pill_active_fg
                    } else if activo {
                        p.accent
                    } else {
                        p.text_muted
                    };
                    ui.painter().rect_filled(rect, Rounding::same(13.0), bg);
                    ui.painter().rect_stroke(
                        rect,
                        Rounding::same(13.0),
                        Stroke::new(
                            1.0,
                            if es_hoy {
                                Color32::TRANSPARENT
                            } else if activo {
                                p.accent_line
                            } else {
                                p.glass_rim_bottom
                            },
                        ),
                    );
                    ui.painter().text(
                        snap_pos(ui.painter(), egui::pos2(rect.center().x, rect.center().y - 6.0)),
                        Align2::CENTER_CENTER,
                        DIAS_CORTO[d],
                        font_bold(p.fs(12.5)),
                        fg,
                    );
                    let dot_col = if activo { p.accent } else { p.track_idle };
                    ui.painter().circle_filled(
                        egui::pos2(rect.center().x, rect.bottom() - 10.0),
                        3.0,
                        dot_col,
                    );
                }
            });
        });

        ui.add_space(10.0);

        // 3 métricas rápidas
        let gap = 8.0;
        let mw = ((ui.available_width() - gap * 2.0) / 3.0).max(80.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (lbl, val, ico) in [
                ("Días / sem", format!("{dias_activos}"), Icono::Plan),
                ("Series hist.", format!("{series_hist}"), Icono::Fuego),
                ("Minutos", format!("{mins_hist}"), Icono::Reloj),
            ] {
                glass_card_subtle(p, 16.0).show(ui, |ui| {
                    ui.set_width((mw - 24.0).max(52.0));
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        dibujar_icono(ui.painter(), ico, ir.center(), 14.0, p.accent, 1.7);
                        ui.label(rich_bold(val, p.fs(16.5), p.text_primary));
                    });
                    ui.label(rich_reg(lbl, p.fs(11.2), p.text_secondary));
                });
            }
        });

        ui.add_space(10.0);

        // Actividad reciente
        glass_card(p, 20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo_seccion(
                ui,
                p,
                "Historial reciente",
                Some(&format!("{ejs_activos} ejercicios activos en tu catálogo")),
            );
            if historial_rec.is_empty() {
                ui.label(rich_reg(
                    "Cuando termines tu primer entrenamiento aparecerá aquí.",
                    p.fs(12.8),
                    p.text_muted,
                ));
            } else {
                for (i, r) in historial_rec.iter().enumerate() {
                    if i > 0 {
                        divisor_suave(ui, p);
                    }
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(rich_bold(&r.rutina, p.fs(13.8), p.text_primary));
                            ui.label(rich_reg(
                                format!("{} · {}", r.dia_nombre, r.fecha),
                                p.fs(11.6),
                                p.text_muted,
                            ));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(rich_bold(
                                format!("{} ser · {}m", r.series_totales, r.duracion_mins),
                                p.fs(12.2),
                                p.accent,
                            ));
                        });
                    });
                }
            }
        });

        if ir_perfil {
            self.cambiar_tab(Tab::Perfil, now);
        }
        if ir_plan {
            self.cambiar_tab(Tab::Plan, now);
        }
        if let Some(d) = abrir_dia_plan {
            self.plan_dia_sel = d;
            self.cambiar_tab(Tab::Plan, now);
        }
        if ir_entrenar {
            self.cambiar_tab(Tab::Entrenar, now);
        }
        if iniciar_hoy {
            self.iniciar_sesion_dia(hoy_idx, now);
        }
    }

    fn ui_entrenar(&mut self, ui: &mut egui::Ui, p: &Palette, now: f64) {
        let animar = self.data.ajustes.animaciones_fluidas;

        ui.label(rich_bold("Entrenar", p.fs(22.0), p.text_primary));
        ui.add_space(2.0);
        ui.label(rich_reg(
            "Registra tus series y controla tus descansos.",
            p.fs(12.8),
            p.text_secondary,
        ));
        ui.add_space(10.0);

        // Temporizador de descanso animado si está activo
        if self.descanso_activo {
            let total = self.descanso_total.max(1.0);
            let frac = (self.descanso_restante / total).clamp(0.0, 1.0);
            glass_card_hero(p, 22.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (ring_rect, _) = ui.allocate_exact_size(Vec2::splat(76.0), Sense::hover());
                    anillo_progreso(
                        ui.painter(),
                        ring_rect.center(),
                        32.0,
                        6.0,
                        frac,
                        p.track_idle,
                        p.accent,
                    );
                    ui.painter().text(
                        snap_pos(ui.painter(), ring_rect.center()),
                        Align2::CENTER_CENTER,
                        formato_mm_ss(self.descanso_restante),
                        font_bold(p.fs(15.0)),
                        p.text_primary,
                    );
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(rich_bold("Descanso activo", p.fs(16.0), p.text_primary));
                        ui.label(rich_reg(
                            "Respira y prepárate para la siguiente serie.",
                            p.fs(12.0),
                            p.text_secondary,
                        ));
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if btn_suave(ui, p, "-10s", 32.0, 56.0, animar).clicked() {
                                self.descanso_restante = (self.descanso_restante - 10.0).max(0.0);
                                if self.descanso_restante <= 0.1 {
                                    self.descanso_activo = false;
                                }
                            }
                            if btn_suave(ui, p, "+15s", 32.0, 56.0, animar).clicked() {
                                self.descanso_restante += 15.0;
                                self.descanso_total = self.descanso_total.max(self.descanso_restante);
                            }
                            if btn_acento(ui, p, "Saltar", 32.0, 68.0, animar).clicked() {
                                self.descanso_activo = false;
                                self.descanso_restante = 0.0;
                            }
                        });
                    });
                });
            });
            ui.add_space(10.0);
        }

        if self.sesion.is_none() {
            // Selector de día para iniciar sesión
            glass_card(p, 20.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                titulo_seccion(ui, p, "Elige el día", None);
                let gap = 5.0;
                let cw = ((ui.available_width() - gap * 6.0) / 7.0).max(30.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for d in 0..7 {
                        let sel = self.dia_entrenar_sel == d;
                        if btn_pill_activo(ui, p, DIAS_CORTO[d], sel, 36.0, cw, animar).clicked() {
                            self.dia_entrenar_sel = d;
                        }
                    }
                });
            });

            ui.add_space(10.0);

            let (plan_activo, rutina_nom, eids) = {
                let pf = self.perfil_actual();
                match pf.plan_semanal.get(self.dia_entrenar_sel) {
                    Some(pd) => (pd.activo, pd.nombre_rutina.clone(), pd.ejercicio_ids.clone()),
                    None => (false, "Descanso".into(), Vec::new()),
                }
            };
            let mut iniciar = false;
            let mut ir_plan = false;
            glass_card_hero(p, 22.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(rich_bold(
                    format!("{} · {rutina_nom}", DIAS_LARGO[self.dia_entrenar_sel]),
                    p.fs(18.0),
                    p.text_primary,
                ));
                ui.add_space(4.0);
                if plan_activo && !eids.is_empty() {
                    let pf = self.perfil_actual();
                    for &eid in &eids {
                        if let Some(ej) = self.data.buscar_ejercicio(eid) {
                            let cfg = pf.ejercicios.iter().find(|c| c.ejercicio_id == eid);
                            let (s, v, d) = cfg
                                .map(|c| (c.series, c.valor, c.descanso_secs))
                                .unwrap_or((3, 12, self.data.ajustes.descanso_default_secs));
                            let u = if matches!(ej.tipo, TipoMedida::Repeticiones) {
                                "reps"
                            } else {
                                "s"
                            };
                            ui.horizontal(|ui| {
                                ui.label(rich_bold(&ej.nombre, p.fs(13.5), p.text_primary));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(rich_reg(
                                        format!("{s}×{v}{u} · {d}s"),
                                        p.fs(12.2),
                                        p.text_secondary,
                                    ));
                                });
                            });
                        }
                    }
                    ui.add_space(10.0);
                    if btn_acento(ui, p, "Iniciar entrenamiento", 46.0, 0.0, animar).clicked() {
                        iniciar = true;
                    }
                } else {
                    ui.label(rich_reg(
                        "Este día no tiene ejercicios todavía. Configúralo en la pestaña Plan.",
                        p.fs(13.0),
                        p.text_secondary,
                    ));
                    ui.add_space(10.0);
                    if btn_suave(ui, p, "Ir a Plan semanal", 42.0, 0.0, animar).clicked() {
                        ir_plan = true;
                    }
                }
            });
            if iniciar {
                self.iniciar_sesion_dia(self.dia_entrenar_sel, now);
            }
            if ir_plan {
                self.plan_dia_sel = self.dia_entrenar_sel;
                self.cambiar_tab(Tab::Plan, now);
            }
            return;
        }

        // Sesión activa en curso
        let (rutina_nom, hechas_tot, meta_tot, fin_todos) = {
            let s = self.sesion.as_ref().unwrap();
            (
                s.rutina.clone(),
                s.series_hechas_total(),
                s.series_meta_total().max(1),
                s.items.iter().all(|i| i.series_hechas >= i.series_total),
            )
        };
        let frac = hechas_tot as f32 / meta_tot as f32;

        glass_card(p, 20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(rich_bold(&rutina_nom, p.fs(18.0), p.text_primary));
                    ui.label(rich_reg(
                        format!("{hechas_tot} / {meta_tot} series completadas"),
                        p.fs(12.5),
                        p.text_secondary,
                    ));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    crate::theme::badge_pill(
                        ui,
                        p,
                        &format!("{}%", (frac * 100.0).round() as u32),
                        p.accent,
                        Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 30),
                    );
                });
            });
            ui.add_space(8.0);
            barra_progreso(
                ui,
                p,
                frac,
                7.0,
                if fin_todos { p.success } else { p.accent },
                "ses_prog_bar",
                animar,
            );
        });

        ui.add_space(8.0);

        let mut delta_item: Option<(usize, i32)> = None;
        let mut arrancar_desc: Option<u32> = None;

        let item_count = self.sesion.as_ref().unwrap().items.len();
        for idx in 0..item_count {
            let (eid, s_tot, s_hec, val, desc, es_tiempo) = {
                let it = &self.sesion.as_ref().unwrap().items[idx];
                (
                    it.ejercicio_id,
                    it.series_total,
                    it.series_hechas,
                    it.valor,
                    it.descanso_secs,
                    it.es_tiempo,
                )
            };
            let nom = self
                .data
                .buscar_ejercicio(eid)
                .map(|e| e.nombre.clone())
                .unwrap_or_else(|| "Ejercicio".into());
            let listo = s_hec >= s_tot;

            glass_card(p, 18.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(rich_bold(
                            &nom,
                            p.fs(15.0),
                            if listo { p.success } else { p.text_primary },
                        ));
                        let u = if es_tiempo { "s" } else { "reps" };
                        ui.label(rich_reg(
                            format!("{s_hec}/{s_tot} series · {val} {u} · descanso {desc}s"),
                            p.fs(12.2),
                            p.text_secondary,
                        ));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if btn_suave(ui, p, "Rest", 30.0, 56.0, animar).clicked() {
                            arrancar_desc = Some(desc);
                        }
                    });
                });
                ui.add_space(6.0);
                // Indicadores de series como píldoras interactivas
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                    for s in 0..s_tot {
                        let hecha = s < s_hec;
                        let lbl = format!("S{}", s + 1);
                        if btn_pill_activo(ui, p, &lbl, hecha, 32.0, 44.0, animar).clicked() {
                            if hecha && s + 1 == s_hec {
                                delta_item = Some((idx, -1));
                            } else if !hecha {
                                delta_item = Some((idx, 1));
                            }
                        }
                    }
                    if !listo && btn_acento(ui, p, "+ Serie", 32.0, 82.0, animar).clicked() {
                        delta_item = Some((idx, 1));
                    }
                });
            });
            ui.add_space(6.0);
        }

        if let Some((idx, d)) = delta_item {
            if let Some(ses) = self.sesion.as_mut() {
                if let Some(it) = ses.items.get_mut(idx) {
                    if d > 0 && it.series_hechas < it.series_total {
                        it.series_hechas += 1;
                        if self.data.ajustes.auto_descanso {
                            arrancar_desc = Some(it.descanso_secs);
                        }
                    } else if d < 0 && it.series_hechas > 0 {
                        it.series_hechas -= 1;
                    }
                    ses.completada = ses.items.iter().all(|i| i.series_hechas >= i.series_total);
                }
            }
        }

        if let Some(secs) = arrancar_desc {
            let s = secs.max(5) as f32;
            self.descanso_total = s;
            self.descanso_restante = s;
            self.descanso_activo = true;
            self.ultimo_tick = Some(now);
        }

        ui.add_space(4.0);
        let bw = ((ui.available_width() - 8.0) * 0.5).max(100.0);
        let mut terminar = false;
        let mut cancelar = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if btn_acento(ui, p, "Finalizar y guardar", 46.0, bw + 26.0, animar).clicked() {
                terminar = true;
            }
            if btn_suave(ui, p, "Cancelar", 46.0, (bw - 26.0).max(86.0), animar).clicked() {
                cancelar = true;
            }
        });
        if terminar {
            self.guardar_sesion_en_historial(now);
        } else if cancelar {
            self.sesion = None;
            self.descanso_activo = false;
            self.mostrar_toast("Sesión descartada", false, now);
        }
    }

    fn ui_plan(&mut self, ui: &mut egui::Ui, p: &Palette, now: f64) {
        let animar = self.data.ajustes.animaciones_fluidas;

        ui.label(rich_bold("Plan semanal", p.fs(22.0), p.text_primary));
        ui.add_space(2.0);
        ui.label(rich_reg(
            "Organiza tus días y ajusta series, repeticiones y descansos.",
            p.fs(12.8),
            p.text_secondary,
        ));
        ui.add_space(10.0);

        // Selector de día
        let gap = 5.0;
        let cw = ((ui.available_width() - gap * 6.0) / 7.0).max(30.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for d in 0..7 {
                if btn_pill_activo(ui, p, DIAS_CORTO[d], self.plan_dia_sel == d, 38.0, cw, animar)
                    .clicked()
                {
                    self.plan_dia_sel = d;
                }
            }
        });

        ui.add_space(10.0);

        let d = self.plan_dia_sel;
        let p_idx = self.data.perfil_activo_idx();
        let (mut dia_activo, nombre_rutina, eids) = {
            let pd = &self.data.perfiles[p_idx].plan_semanal[d];
            (pd.activo, pd.nombre_rutina.clone(), pd.ejercicio_ids.clone())
        };

        let mut pedir_renombrar = false;
        let mut toggle_cambio = false;
        glass_card_hero(p, 20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(rich_bold(DIAS_LARGO[d], p.fs(18.0), p.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if toggle_glass(ui, p, ("dia_act", d), &mut dia_activo, animar) {
                        toggle_cambio = true;
                    }
                    ui.label(rich_reg(
                        if dia_activo { "Activo" } else { "Descanso" },
                        p.fs(12.2),
                        if dia_activo { p.accent } else { p.text_muted },
                    ));
                });
            });
            ui.add_space(8.0);
            ui.label(rich_reg("Nombre de la rutina", p.fs(12.0), p.text_secondary));
            ui.add_space(3.0);
            if campo_texto_nativo(ui, p, &nombre_rutina, "Ej. Pecho y tríceps", 42.0).clicked() {
                pedir_renombrar = true;
            }
        });

        if toggle_cambio {
            self.data.perfiles[p_idx].plan_semanal[d].activo = dia_activo;
            self.marcar_sucio(now);
        }
        if pedir_renombrar {
            self.solicitar_texto_nativo(
                "dia_nombre_rutina",
                &format!("Rutina del {}", DIAS_LARGO[d]),
                &nombre_rutina,
                36,
                false,
                now,
            );
        }

        ui.add_space(10.0);

        // Ejercicios asignados con sliders seguros (- / + y arrastre solo desde la perilla)
        let mut quitar_eid: Option<u32> = None;
        let mut mover_arriba: Option<usize> = None;
        let mut cfg_cambiada = false;

        glass_card(p, 20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo_seccion(
                ui,
                p,
                "Ejercicios del día",
                Some("Usa − / + o arrastra la bolita para no moverlos por error al desplazarte."),
            );
            if eids.is_empty() {
                ui.label(rich_reg(
                    "Añade ejercicios desde la lista de abajo.",
                    p.fs(12.8),
                    p.text_muted,
                ));
            } else {
                for (pos, &eid) in eids.iter().enumerate() {
                    if pos > 0 {
                        divisor_suave(ui, p);
                    }
                    let Some(ej) = self.data.catalogo.iter().find(|e| e.id == eid).cloned() else {
                        continue;
                    };
                    let es_tiempo = matches!(ej.tipo, TipoMedida::TiempoSegs);
                    let cfg_pos = self.data.perfiles[p_idx]
                        .ejercicios
                        .iter()
                        .position(|c| c.ejercicio_id == eid);
                    let Some(ci) = cfg_pos else { continue };

                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(rich_bold(&ej.nombre, p.fs(14.5), p.text_primary));
                            ui.label(rich_reg(
                                format!("{} · {}", ej.categoria.nombre(), ej.dificultad),
                                p.fs(11.5),
                                p.text_muted,
                            ));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if btn_suave(ui, p, "Quitar", 28.0, 62.0, animar).clicked() {
                                quitar_eid = Some(eid);
                            }
                            if pos > 0 && btn_suave(ui, p, "Subir", 28.0, 56.0, animar).clicked() {
                                mover_arriba = Some(pos);
                            }
                        });
                    });

                    ui.add_space(4.0);
                    let cfg = &mut self.data.perfiles[p_idx].ejercicios[ci];
                    ui.label(rich_reg("Series", p.fs(12.0), p.text_secondary));
                    if slider_seguro_u32(
                        ui,
                        p,
                        ("plan_ser", d, eid),
                        &mut cfg.series,
                        1,
                        12,
                        1,
                        "",
                        animar,
                    ) {
                        cfg_cambiada = true;
                    }

                    ui.label(rich_reg(
                        if es_tiempo {
                            "Duración"
                        } else {
                            "Repeticiones"
                        },
                        p.fs(12.0),
                        p.text_secondary,
                    ));
                    if es_tiempo {
                        if slider_seguro_u32(
                            ui,
                            p,
                            ("plan_val", d, eid),
                            &mut cfg.valor,
                            10,
                            300,
                            5,
                            " s",
                            animar,
                        ) {
                            cfg_cambiada = true;
                        }
                    } else if slider_seguro_u32(
                        ui,
                        p,
                        ("plan_val", d, eid),
                        &mut cfg.valor,
                        1,
                        60,
                        1,
                        " r",
                        animar,
                    ) {
                        cfg_cambiada = true;
                    }

                    ui.label(rich_reg("Descanso", p.fs(12.0), p.text_secondary));
                    if slider_seguro_u32(
                        ui,
                        p,
                        ("plan_des", d, eid),
                        &mut cfg.descanso_secs,
                        15,
                        240,
                        5,
                        " s",
                        animar,
                    ) {
                        cfg_cambiada = true;
                    }
                }
            }
        });

        if cfg_cambiada {
            self.marcar_sucio(now);
        }
        if let Some(eid) = quitar_eid {
            self.data.perfiles[p_idx].plan_semanal[d]
                .ejercicio_ids
                .retain(|x| *x != eid);
            self.marcar_sucio(now);
        }
        if let Some(pos) = mover_arriba {
            self.data.perfiles[p_idx].plan_semanal[d]
                .ejercicio_ids
                .swap(pos, pos - 1);
            self.marcar_sucio(now);
        }

        ui.add_space(10.0);

        // Selector para añadir ejercicios
        let mut agregar_eid: Option<u32> = None;
        glass_card(p, 20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo_seccion(ui, p, "Añadir ejercicios", None);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                if chip_compacto(ui, p, "Todos", self.plan_cat_filtro.is_none(), animar).clicked() {
                    self.plan_cat_filtro = None;
                }
                for cat in CategoriaEjercicio::todos() {
                    if chip_compacto(
                        ui,
                        p,
                        cat.nombre(),
                        self.plan_cat_filtro == Some(cat),
                        animar,
                    )
                    .clicked()
                    {
                        self.plan_cat_filtro = Some(cat);
                    }
                }
            });
            ui.add_space(8.0);
            for ej in &self.data.catalogo {
                if let Some(f) = self.plan_cat_filtro {
                    if ej.categoria != f {
                        continue;
                    }
                }
                if eids.contains(&ej.id) {
                    continue;
                }
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(rich_bold(&ej.nombre, p.fs(13.6), p.text_primary));
                        ui.label(rich_reg(ej.categoria.nombre(), p.fs(11.4), p.text_muted));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if btn_suave(ui, p, "Añadir", 30.0, 72.0, animar).clicked() {
                            agregar_eid = Some(ej.id);
                        }
                    });
                });
                ui.add_space(4.0);
            }
        });

        if let Some(eid) = agregar_eid {
            let pd = &mut self.data.perfiles[p_idx].plan_semanal[d];
            if !pd.ejercicio_ids.contains(&eid) {
                pd.ejercicio_ids.push(eid);
                pd.activo = true;
            }
            if let Some(c) = self.data.perfiles[p_idx]
                .ejercicios
                .iter_mut()
                .find(|c| c.ejercicio_id == eid)
            {
                c.activo = true;
            }
            self.marcar_sucio(now);
            self.mostrar_toast("Ejercicio añadido al día", false, now);
        }
    }
}

impl FitnessGlassApp {
    fn ui_catalogo(&mut self, ui: &mut egui::Ui, p: &Palette, now: f64) {
        let animar = self.data.ajustes.animaciones_fluidas;

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(rich_bold("Catálogo", p.fs(22.0), p.text_primary));
                ui.label(rich_reg(
                    format!("{} ejercicios disponibles", self.data.catalogo.len()),
                    p.fs(12.5),
                    p.text_secondary,
                ));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if btn_acento(ui, p, "+ Nuevo", 36.0, 96.0, animar).clicked() {
                    self.nuevo_ej_nombre.clear();
                    self.nuevo_ej_desc.clear();
                    self.nuevo_ej_cat = self.cat_filtro.unwrap_or(CategoriaEjercicio::Pecho);
                    self.nuevo_ej_tipo = TipoMedida::Repeticiones;
                    self.nuevo_ej_series = 3;
                    self.nuevo_ej_valor = 12;
                    self.nuevo_ej_descanso = self.data.ajustes.descanso_default_secs;
                    self.modal_nuevo_ejercicio = true;
                }
            });
        });

        ui.add_space(10.0);

        let mut abrir_busqueda = false;
        let mut limpiar_busqueda = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let hay_txt = !self.cat_busqueda.trim().is_empty();
            let search_w = if hay_txt {
                (ui.available_width() - 68.0).max(120.0)
            } else {
                ui.available_width()
            };
            ui.allocate_ui(egui::vec2(search_w, 42.0), |ui| {
                if campo_texto_nativo(
                    ui,
                    p,
                    &self.cat_busqueda,
                    "Buscar ejercicio...",
                    42.0,
                )
                .clicked()
                {
                    abrir_busqueda = true;
                }
            });
            if hay_txt && btn_suave(ui, p, "Limpiar", 42.0, 62.0, animar).clicked() {
                limpiar_busqueda = true;
            }
        });
        if abrir_busqueda {
            let actual = self.cat_busqueda.clone();
            self.solicitar_texto_nativo(
                "buscar_catalogo",
                "Buscar ejercicio",
                &actual,
                40,
                false,
                now,
            );
        }
        if limpiar_busqueda {
            self.cat_busqueda.clear();
        }

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            if chip_compacto(ui, p, "Todos", self.cat_filtro.is_none(), animar).clicked() {
                self.cat_filtro = None;
            }
            for cat in CategoriaEjercicio::todos() {
                if chip_compacto(ui, p, cat.nombre(), self.cat_filtro == Some(cat), animar)
                    .clicked()
                {
                    self.cat_filtro = Some(cat);
                }
            }
        });

        ui.add_space(10.0);

        let q = self.cat_busqueda.trim().to_lowercase();
        let filtro = self.cat_filtro;
        let ids_filtrados: Vec<u32> = self
            .data
            .catalogo
            .iter()
            .filter(|e| filtro.map_or(true, |c| e.categoria == c))
            .filter(|e| {
                if q.is_empty() {
                    true
                } else {
                    e.nombre.to_lowercase().contains(&q)
                        || e.descripcion.to_lowercase().contains(&q)
                        || e.categoria.nombre().to_lowercase().contains(&q)
                }
            })
            .map(|e| e.id)
            .collect();

        if ids_filtrados.is_empty() {
            glass_card(p, 18.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(rich_reg(
                    "No hay ejercicios que coincidan con tu búsqueda.",
                    p.fs(13.0),
                    p.text_muted,
                ));
            });
            return;
        }

        let p_idx = self.data.perfil_activo_idx();
        let mut toggle_activo: Option<u32> = None;
        let mut borrar_custom: Option<u32> = None;
        let mut toggle_expand: Option<u32> = None;
        let mut cfg_cambiada = false;

        for eid in ids_filtrados {
            let Some(ej) = self.data.catalogo.iter().find(|e| e.id == eid).cloned() else {
                continue;
            };
            let expandido = self.cat_expandido_id == Some(eid);
            let cfg_pos = self.data.perfiles[p_idx]
                .ejercicios
                .iter()
                .position(|c| c.ejercicio_id == eid);
            let es_activo = cfg_pos
                .map(|ci| self.data.perfiles[p_idx].ejercicios[ci].activo)
                .unwrap_or(false);
            let es_tiempo = matches!(ej.tipo, TipoMedida::TiempoSegs);

            glass_card(p, 18.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let text_w = (ui.available_width() - 62.0).max(110.0);
                    let (hdr_r, hdr_resp) =
                        ui.allocate_exact_size(egui::vec2(text_w, 42.0), Sense::click());
                    if hdr_resp.clicked() {
                        toggle_expand = Some(eid);
                    }
                    ui.painter().text(
                        snap_pos(ui.painter(), egui::pos2(hdr_r.left(), hdr_r.top() + 12.0)),
                        Align2::LEFT_CENTER,
                        &ej.nombre,
                        font_bold(p.fs(14.5)),
                        p.text_primary,
                    );
                    let sub = format!(
                        "{} · {}{}",
                        ej.categoria.nombre(),
                        ej.dificultad,
                        if ej.personalizado { " · Propio" } else { "" }
                    );
                    ui.painter().text(
                        snap_pos(ui.painter(), egui::pos2(hdr_r.left(), hdr_r.top() + 31.0)),
                        Align2::LEFT_CENTER,
                        sub,
                        font_reg(p.fs(11.6)),
                        p.text_secondary,
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let mut act = es_activo;
                        if toggle_glass(ui, p, ("cat_act", eid), &mut act, animar) {
                            toggle_activo = Some(eid);
                        }
                    });
                });

                if expandido {
                    divisor_suave(ui, p);
                    if !ej.descripcion.trim().is_empty() {
                        ui.label(rich_reg(&ej.descripcion, p.fs(12.6), p.text_secondary));
                        ui.add_space(6.0);
                    }
                    if let Some(ci) = cfg_pos {
                        let cfg = &mut self.data.perfiles[p_idx].ejercicios[ci];
                        ui.label(rich_reg("Series por defecto", p.fs(12.0), p.text_secondary));
                        if slider_seguro_u32(
                            ui,
                            p,
                            ("cat_ser", eid),
                            &mut cfg.series,
                            1,
                            12,
                            1,
                            "",
                            animar,
                        ) {
                            cfg_cambiada = true;
                        }
                        ui.label(rich_reg(
                            if es_tiempo {
                                "Duración por serie"
                            } else {
                                "Repeticiones por serie"
                            },
                            p.fs(12.0),
                            p.text_secondary,
                        ));
                        if es_tiempo {
                            if slider_seguro_u32(
                                ui,
                                p,
                                ("cat_val", eid),
                                &mut cfg.valor,
                                10,
                                300,
                                5,
                                " s",
                                animar,
                            ) {
                                cfg_cambiada = true;
                            }
                        } else if slider_seguro_u32(
                            ui,
                            p,
                            ("cat_val", eid),
                            &mut cfg.valor,
                            1,
                            60,
                            1,
                            " r",
                            animar,
                        ) {
                            cfg_cambiada = true;
                        }
                        ui.label(rich_reg("Descanso", p.fs(12.0), p.text_secondary));
                        if slider_seguro_u32(
                            ui,
                            p,
                            ("cat_des", eid),
                            &mut cfg.descanso_secs,
                            15,
                            240,
                            5,
                            " s",
                            animar,
                        ) {
                            cfg_cambiada = true;
                        }
                    }
                    if ej.personalizado {
                        ui.add_space(6.0);
                        if btn_peligro(ui, p, "Eliminar ejercicio propio", 36.0, 0.0, animar)
                            .clicked()
                        {
                            borrar_custom = Some(eid);
                        }
                    }
                }
            });
            ui.add_space(6.0);
        }

        if let Some(eid) = toggle_expand {
            self.cat_expandido_id = if self.cat_expandido_id == Some(eid) {
                None
            } else {
                Some(eid)
            };
        }
        if let Some(eid) = toggle_activo {
            if let Some(c) = self.data.perfiles[p_idx]
                .ejercicios
                .iter_mut()
                .find(|c| c.ejercicio_id == eid)
            {
                c.activo = !c.activo;
                self.marcar_sucio(now);
            }
        }
        if cfg_cambiada {
            self.marcar_sucio(now);
        }
        if let Some(eid) = borrar_custom {
            self.data.catalogo.retain(|e| e.id != eid);
            for pf in &mut self.data.perfiles {
                pf.ejercicios.retain(|c| c.ejercicio_id != eid);
                for pd in &mut pf.plan_semanal {
                    pd.ejercicio_ids.retain(|x| *x != eid);
                }
            }
            if self.cat_expandido_id == Some(eid) {
                self.cat_expandido_id = None;
            }
            self.guardar_ahora(now);
            self.mostrar_toast("Ejercicio eliminado", false, now);
        }
    }

    fn ui_perfil(&mut self, ui: &mut egui::Ui, p: &Palette, now: f64) {
        let animar = self.data.ajustes.animaciones_fluidas;

        ui.label(rich_bold("Perfil y ajustes", p.fs(22.0), p.text_primary));
        ui.add_space(8.0);

        let sub_w = ((ui.available_width() - 8.0) * 0.5).max(100.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if btn_pill_activo(
                ui,
                p,
                "Mi perfil",
                self.perfil_subtab == SubTabPerfil::Perfil,
                38.0,
                sub_w,
                animar,
            )
            .clicked()
            {
                self.perfil_subtab = SubTabPerfil::Perfil;
            }
            if btn_pill_activo(
                ui,
                p,
                "Ajustes",
                self.perfil_subtab == SubTabPerfil::Ajustes,
                38.0,
                sub_w,
                animar,
            )
            .clicked()
            {
                self.perfil_subtab = SubTabPerfil::Ajustes;
            }
        });

        ui.add_space(10.0);

        match self.perfil_subtab {
            SubTabPerfil::Perfil => self.ui_subtab_perfil(ui, p, now),
            SubTabPerfil::Ajustes => self.ui_subtab_ajustes(ui, p, now),
        }
    }

    fn ui_subtab_perfil(&mut self, ui: &mut egui::Ui, p: &Palette, now: f64) {
        let animar = self.data.ajustes.animaciones_fluidas;

        // Cambio rápido entre perfiles
        let perfiles_resumen: Vec<(u32, String)> = self
            .data
            .perfiles
            .iter()
            .map(|pf| (pf.id, pf.nombre.clone()))
            .collect();
        let active_id = self.data.perfil_activo_id;
        let mut cambiar_a: Option<u32> = None;
        let mut abrir_nuevo = false;

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            for (pid, pnom) in &perfiles_resumen {
                if chip_compacto(ui, p, pnom, *pid == active_id, animar).clicked() {
                    cambiar_a = Some(*pid);
                }
            }
            if btn_suave(ui, p, "+ Perfil", 32.0, 78.0, animar).clicked() {
                abrir_nuevo = true;
            }
        });

        if let Some(pid) = cambiar_a {
            if pid != self.data.perfil_activo_id {
                self.data.perfil_activo_id = pid;
                self.sesion = None;
                self.descanso_activo = false;
                self.guardar_ahora(now);
            }
        }
        if abrir_nuevo {
            self.nuevo_perfil_nombre.clear();
            self.nuevo_perfil_objetivo = ObjetivoPersona::Fuerza;
            self.nuevo_perfil_nivel = NivelPersona::Intermedio;
            self.modal_nuevo_perfil = true;
        }

        ui.add_space(10.0);

        let p_idx = self.data.perfil_activo_idx();
        let (
            pid,
            pnombre,
            pcolor,
            ppath,
            pobj,
            pnivel,
            dias_act,
            ejs_act,
            sesiones_n,
            series_tot,
            mins_tot,
        ) = {
            let pf = &self.data.perfiles[p_idx];
            (
                pf.id,
                pf.nombre.clone(),
                pf.avatar_color_idx,
                pf.avatar_path.clone(),
                pf.objetivo,
                pf.nivel,
                pf.dias_activos(),
                pf.ejercicios_activos(),
                pf.historial.len(),
                pf.total_series_historial(),
                pf.total_minutos_historial(),
            )
        };
        let avatar_tex = self.obtener_avatar_tex(ui.ctx(), pid, ppath.as_deref()).cloned();

        let mut pedir_foto = false;
        let mut quitar_foto = false;
        let mut pedir_nombre = false;
        let mut nuevo_obj: Option<ObjetivoPersona> = None;
        let mut nuevo_niv: Option<NivelPersona> = None;
        let mut pedir_borrar = false;

        glass_card_hero(p, 22.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                let (av_rect, av_resp) =
                    ui.allocate_exact_size(Vec2::splat(110.0), Sense::click());
                if av_resp.clicked() {
                    pedir_foto = true;
                }
                let c = av_rect.center();
                dibujar_avatar_perfil(
                    ui.painter(),
                    c,
                    48.0,
                    pcolor,
                    &pnombre,
                    avatar_tex.as_ref(),
                    p.es_claro,
                );
                let cam_c = egui::pos2(c.x + 34.0, c.y + 34.0);
                ui.painter().circle_filled(cam_c, 15.5, p.accent);
                ui.painter()
                    .circle_stroke(cam_c, 15.5, Stroke::new(2.0, p.glass_fill_hero));
                dibujar_icono(ui.painter(), Icono::Camara, cam_c, 14.0, p.on_accent, 1.8);

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let has_foto = ppath.is_some();
                    let bw = if has_foto {
                        ((ui.available_width() - 8.0) * 0.5).max(100.0)
                    } else {
                        (ui.available_width() * 0.72).max(148.0)
                    };
                    if !has_foto {
                        let pad = (ui.available_width() - bw).max(0.0) * 0.5;
                        ui.add_space(pad);
                    }
                    if btn_suave(
                        ui,
                        p,
                        if has_foto { "Cambiar foto" } else { "Elegir foto" },
                        36.0,
                        bw,
                        animar,
                    )
                    .clicked()
                    {
                        pedir_foto = true;
                    }
                    if has_foto && btn_suave(ui, p, "Quitar foto", 36.0, bw, animar).clicked() {
                        quitar_foto = true;
                    }
                });
            });

            ui.add_space(12.0);
            ui.label(rich_bold("Nombre del perfil", p.fs(13.0), p.text_secondary));
            ui.add_space(3.0);
            if campo_texto_nativo(ui, p, &pnombre, "Ej. Alex", 44.0).clicked() {
                pedir_nombre = true;
            }
            ui.add_space(10.0);
            ui.label(rich_bold("Objetivo", p.fs(13.0), p.text_secondary));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for o in ObjetivoPersona::todos() {
                    if chip_compacto(ui, p, o.nombre(), pobj == o, animar).clicked() {
                        nuevo_obj = Some(o);
                    }
                }
            });
            ui.add_space(10.0);
            ui.label(rich_bold("Nivel", p.fs(13.0), p.text_secondary));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for n in NivelPersona::todos() {
                    if chip_compacto(ui, p, n.nombre(), pnivel == n, animar).clicked() {
                        nuevo_niv = Some(n);
                    }
                }
            });
        });

        ui.add_space(10.0);

        glass_card(p, 20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo_seccion(ui, p, "Resumen del perfil", None);
            for (i, (k, v)) in [
                ("Días activos por semana", format!("{dias_act} días")),
                ("Ejercicios activos", format!("{ejs_act}")),
                ("Sesiones completadas", format!("{sesiones_n}")),
                ("Series acumuladas", format!("{series_tot}")),
                ("Tiempo total", format!("{mins_tot} min")),
            ]
            .into_iter()
            .enumerate()
            {
                if i > 0 {
                    divisor_suave(ui, p);
                }
                ui.horizontal(|ui| {
                    ui.label(rich_reg(k, p.fs(13.0), p.text_secondary));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(rich_bold(v, p.fs(13.8), p.text_primary));
                    });
                });
            }
        });

        if self.data.perfiles.len() > 1 {
            ui.add_space(10.0);
            if btn_peligro(ui, p, "Eliminar este perfil", 42.0, 0.0, animar).clicked() {
                pedir_borrar = true;
            }
        }

        if pedir_foto {
            self.solicitar_galeria_para(pid, now);
        }
        if quitar_foto {
            if let Some(pf) = self.data.perfiles.get_mut(p_idx) {
                pf.avatar_path = None;
            }
            self.avatar_cache.remove(&pid);
            self.guardar_ahora(now);
            self.mostrar_toast("Foto eliminada", false, now);
        }
        if pedir_nombre {
            self.solicitar_texto_nativo(
                "perfil_editar_nombre",
                "Cambiar nombre",
                &pnombre,
                28,
                true,
                now,
            );
        }
        if let Some(o) = nuevo_obj {
            self.data.perfiles[p_idx].objetivo = o;
            self.marcar_sucio(now);
        }
        if let Some(n) = nuevo_niv {
            self.data.perfiles[p_idx].nivel = n;
            self.marcar_sucio(now);
        }
        if pedir_borrar {
            self.modal_borrar_perfil_id = Some(pid);
        }
    }

    fn ui_subtab_ajustes(&mut self, ui: &mut egui::Ui, p: &Palette, now: f64) {
        let animar = self.data.ajustes.animaciones_fluidas;
        let mut cambio = false;

        // Tema de fondo (Glass primero)
        glass_card(p, 20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo_seccion(ui, p, "Tema de fondo", Some("Estilo actual: Glass"));
            let gap = 7.0;
            let col_w = ((ui.available_width() - gap) * 0.5).max(110.0);
            let modos = ModoFondo::todos();
            for chunk in modos.chunks(2) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for &modo in chunk {
                        let sel = self.data.ajustes.modo_fondo == modo;
                        let (c_bg, c_card, c_rim) = fondo_swatch(modo);
                        let (rect, resp) =
                            ui.allocate_exact_size(egui::vec2(col_w, 52.0), Sense::click());
                        if resp.clicked() && !sel {
                            self.data.ajustes.modo_fondo = modo;
                            cambio = true;
                        }
                        let fill = if sel {
                            Color32::from_rgba_unmultiplied(
                                p.accent.r(),
                                p.accent.g(),
                                p.accent.b(),
                                if p.es_claro { 28 } else { 32 },
                            )
                        } else {
                            p.glass_surface_subtle
                        };
                        let stroke = if sel {
                            Stroke::new(1.5, p.accent)
                        } else {
                            Stroke::new(1.0, p.glass_rim_bottom)
                        };
                        ui.painter().rect_filled(rect, Rounding::same(14.0), fill);
                        ui.painter().rect_stroke(rect, Rounding::same(14.0), stroke);

                        let sw_c = egui::pos2(rect.left() + 20.0, rect.center().y);
                        ui.painter().circle_filled(sw_c, 11.0, c_bg);
                        ui.painter()
                            .circle_filled(sw_c + egui::vec2(4.0, 2.0), 6.0, c_card);
                        ui.painter()
                            .circle_stroke(sw_c, 11.0, Stroke::new(1.0, c_rim));

                        ui.painter().text(
                            snap_pos(ui.painter(), egui::pos2(rect.left() + 39.0, rect.top() + 18.0)),
                            Align2::LEFT_CENTER,
                            modo.nombre(),
                            font_bold(p.fs(13.0)),
                            p.text_primary,
                        );
                        ui.painter().text(
                            snap_pos(ui.painter(), egui::pos2(rect.left() + 39.0, rect.top() + 35.0)),
                            Align2::LEFT_CENTER,
                            modo.subtitulo(),
                            font_reg(p.fs(11.0)),
                            p.text_muted,
                        );
                    }
                });
                ui.add_space(4.0);
            }
        });

        ui.add_space(10.0);

        // Color de acento
        glass_card(p, 20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo_seccion(ui, p, "Color de acento", None);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                for ac in TemaAcento::todos() {
                    let sel = self.data.ajustes.acento == ac;
                    let sw = accent_swatch(ac, p.es_claro);
                    let font = font_bold(p.fs(12.2));
                    let gal = ui
                        .painter()
                        .layout_no_wrap(ac.nombre().to_owned(), font.clone(), p.text_primary);
                    let w = gal.size().x + 36.0;
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 34.0), Sense::click());
                    if resp.clicked() && !sel {
                        self.data.ajustes.acento = ac;
                        cambio = true;
                    }
                    ui.painter().rect_filled(
                        rect,
                        Rounding::same(17.0),
                        if sel { p.pill_active_bg } else { p.pill_idle_bg },
                    );
                    if sel {
                        ui.painter()
                            .rect_stroke(rect, Rounding::same(17.0), Stroke::new(1.5, sw));
                    }
                    ui.painter()
                        .circle_filled(egui::pos2(rect.left() + 14.0, rect.center().y), 6.5, sw);
                    ui.painter().text(
                        snap_pos(ui.painter(), egui::pos2(rect.left() + 26.0, rect.center().y)),
                        Align2::LEFT_CENTER,
                        ac.nombre(),
                        font,
                        if sel { p.pill_active_fg } else { p.text_primary },
                    );
                }
            });
        });

        ui.add_space(10.0);

        // Apariencia y animaciones
        glass_card(p, 20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo_seccion(
                ui,
                p,
                "Visual y animaciones",
                Some("Usa − / + o arrastra únicamente la perilla."),
            );

            ui.label(rich_reg("Contraste de tarjetas", p.fs(12.5), p.text_secondary));
            let inten_txt = format!(
                "{}%",
                (self.data.ajustes.intensidad_cristal * 100.0).round() as u32
            );
            if slider_seguro_f32(
                ui,
                p,
                "aj_inten",
                &mut self.data.ajustes.intensidad_cristal,
                0.35,
                1.0,
                0.05,
                &inten_txt,
                animar,
            ) {
                cambio = true;
            }

            ui.label(rich_reg("Tamaño de texto", p.fs(12.5), p.text_secondary));
            let esc_txt = format!("{}%", (self.data.ajustes.escala_texto * 100.0).round() as u32);
            if slider_seguro_f32(
                ui,
                p,
                "aj_escala",
                &mut self.data.ajustes.escala_texto,
                0.88,
                1.20,
                0.02,
                &esc_txt,
                animar,
            ) {
                cambio = true;
            }

            divisor_suave(ui, p);
            ui.horizontal(|ui| {
                ui.label(rich_reg("Animaciones fluidas", p.fs(13.2), p.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if toggle_glass(
                        ui,
                        p,
                        "aj_anim",
                        &mut self.data.ajustes.animaciones_fluidas,
                        true,
                    ) {
                        cambio = true;
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.label(rich_reg(
                    "Fondo ambiental en movimiento",
                    p.fs(13.2),
                    p.text_primary,
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if toggle_glass(
                        ui,
                        p,
                        "aj_bg_anim",
                        &mut self.data.ajustes.fondo_animado,
                        animar,
                    ) {
                        cambio = true;
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.label(rich_reg(
                    "Bienvenida animada al abrir",
                    p.fs(13.2),
                    p.text_primary,
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if toggle_glass(
                        ui,
                        p,
                        "aj_bienv",
                        &mut self.data.ajustes.mostrar_bienvenida,
                        animar,
                    ) {
                        cambio = true;
                    }
                });
            });
        });

        ui.add_space(10.0);

        // Entrenamiento, márgenes y hora
        glass_card(p, 20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            titulo_seccion(ui, p, "Entrenamiento y pantalla", None);

            ui.label(rich_reg("Descanso por defecto", p.fs(12.5), p.text_secondary));
            if slider_seguro_u32(
                ui,
                p,
                "aj_desc_def",
                &mut self.data.ajustes.descanso_default_secs,
                15,
                240,
                5,
                " s",
                animar,
            ) {
                cambio = true;
            }
            ui.horizontal(|ui| {
                ui.label(rich_reg(
                    "Iniciar descanso automático",
                    p.fs(13.2),
                    p.text_primary,
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if toggle_glass(
                        ui,
                        p,
                        "aj_auto_desc",
                        &mut self.data.ajustes.auto_descanso,
                        animar,
                    ) {
                        cambio = true;
                    }
                });
            });

            divisor_suave(ui, p);
            ui.label(rich_reg("Zona horaria", p.fs(12.5), p.text_secondary));
            let mut zh = self.data.ajustes.zona_horaria_horas as f32;
            let zh_txt = format!("UTC{:+}", self.data.ajustes.zona_horaria_horas);
            if slider_seguro_f32(ui, p, "aj_zh", &mut zh, -12.0, 14.0, 1.0, &zh_txt, animar) {
                self.data.ajustes.zona_horaria_horas = zh.round().clamp(-12.0, 14.0) as i32;
                cambio = true;
            }

            ui.label(rich_reg(
                "Margen superior (barra de estado)",
                p.fs(12.5),
                p.text_secondary,
            ));
            let mtop_txt = format!("{} px", self.data.ajustes.margen_superior.round() as i32);
            if slider_seguro_f32(
                ui,
                p,
                "aj_mtop",
                &mut self.data.ajustes.margen_superior,
                0.0,
                72.0,
                2.0,
                &mtop_txt,
                animar,
            ) {
                cambio = true;
            }

            ui.label(rich_reg(
                "Margen inferior (botones Android)",
                p.fs(12.5),
                p.text_secondary,
            ));
            let mbot_txt = format!("{} px", self.data.ajustes.margen_inferior.round() as i32);
            if slider_seguro_f32(
                ui,
                p,
                "aj_mbot",
                &mut self.data.ajustes.margen_inferior,
                0.0,
                76.0,
                2.0,
                &mbot_txt,
                animar,
            ) {
                cambio = true;
            }
        });

        ui.add_space(10.0);

        // Guardado automático y restablecer
        glass_card(p, 20.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                dibujar_icono(
                    ui.painter(),
                    Icono::Check,
                    ir.center(),
                    15.0,
                    p.success,
                    2.0,
                );
                ui.label(rich_reg(
                    if self.dirty {
                        "Guardando cambios automáticamente..."
                    } else {
                        "Todos los cambios se guardan automáticamente."
                    },
                    p.fs(12.6),
                    p.text_secondary,
                ));
            });
            ui.add_space(10.0);
            if btn_peligro(ui, p, "Restablecer todo", 42.0, 0.0, animar).clicked() {
                self.modal_reset_confirm = true;
            }
            ui.add_space(3.0);
            ui.label(rich_reg(
                "Fitness Glass v3.3 · Tema Glass",
                p.fs(11.4),
                p.text_muted,
            ));
        });

        if cambio {
            self.marcar_sucio(now);
        }
    }

    fn dibujar_modal_reset(&mut self, ctx: &egui::Context, p: &Palette, screen: Rect, now: f64) {
        if !self.modal_reset_confirm {
            return;
        }
        let animar = self.data.ajustes.animaciones_fluidas;
        let mut cancelar = false;
        let mut confirmar = false;

        egui::Area::new(Id::new("modal_reset_bg"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (bg_rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(
                    bg_rect,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(0, 0, 0, 168),
                );
                let cw = (screen.width() - 40.0).clamp(260.0, 360.0);
                let card_rect = Rect::from_center_size(screen.center(), egui::vec2(cw, 232.0));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(card_rect));
                egui::Frame::none()
                    .fill(p.glass_fill_elevated)
                    .stroke(Stroke::new(1.1, p.glass_rim_top))
                    .rounding(Rounding::same(22.0))
                    .inner_margin(Margin::symmetric(18.0, 18.0))
                    .show(&mut child, |ui| {
                        ui.set_width(ui.available_width());
                        ui.vertical_centered(|ui| {
                            let (ir, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                            dibujar_icono(
                                ui.painter(),
                                Icono::Advertencia,
                                ir.center(),
                                28.0,
                                p.danger,
                                2.2,
                            );
                            ui.add_space(4.0);
                            ui.label(rich_bold("¿Restablecer todo?", p.fs(18.5), p.text_primary));
                            ui.add_space(4.0);
                            ui.label(rich_reg(
                                "Se borrarán tus perfiles, rutinas, fotos e historial guardados y volverás a la configuración inicial.",
                                p.fs(12.8),
                                p.text_secondary,
                            ));
                        });
                        ui.add_space(16.0);
                        let bw = ((ui.available_width() - 8.0) * 0.5).max(100.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if btn_suave(ui, p, "Cancelar", 42.0, bw, animar).clicked() {
                                cancelar = true;
                            }
                            if btn_peligro(ui, p, "Sí, borrar", 42.0, bw, animar).clicked() {
                                confirmar = true;
                            }
                        });
                    });
            });

        if cancelar {
            self.modal_reset_confirm = false;
        } else if confirmar {
            self.restablecer_todo(now);
        }
    }

    fn dibujar_modal_nuevo_perfil(
        &mut self,
        ctx: &egui::Context,
        p: &Palette,
        screen: Rect,
        now: f64,
    ) {
        if !self.modal_nuevo_perfil {
            return;
        }
        let animar = self.data.ajustes.animaciones_fluidas;
        let mut cerrar = false;
        let mut crear = false;
        let mut pedir_nom = false;

        egui::Area::new(Id::new("modal_new_perfil"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (bg_rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(
                    bg_rect,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(0, 0, 0, 164),
                );
                let cw = (screen.width() - 36.0).clamp(260.0, 390.0);
                let card_rect = Rect::from_center_size(screen.center(), egui::vec2(cw, 340.0));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(card_rect));
                egui::Frame::none()
                    .fill(p.glass_fill_elevated)
                    .stroke(Stroke::new(1.1, p.glass_rim_top))
                    .rounding(Rounding::same(22.0))
                    .inner_margin(Margin::symmetric(18.0, 16.0))
                    .show(&mut child, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(rich_bold("Nuevo perfil", p.fs(18.5), p.text_primary));
                        ui.add_space(10.0);
                        ui.label(rich_reg("Nombre", p.fs(12.2), p.text_secondary));
                        if campo_texto_nativo(
                            ui,
                            p,
                            &self.nuevo_perfil_nombre,
                            "Ej. Alex",
                            42.0,
                        )
                        .clicked()
                        {
                            pedir_nom = true;
                        }
                        ui.add_space(10.0);
                        ui.label(rich_reg("Objetivo", p.fs(12.2), p.text_secondary));
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                            for o in ObjetivoPersona::todos() {
                                if chip_compacto(
                                    ui,
                                    p,
                                    o.nombre(),
                                    self.nuevo_perfil_objetivo == o,
                                    animar,
                                )
                                .clicked()
                                {
                                    self.nuevo_perfil_objetivo = o;
                                }
                            }
                        });
                        ui.add_space(10.0);
                        ui.label(rich_reg("Nivel", p.fs(12.2), p.text_secondary));
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                            for n in NivelPersona::todos() {
                                if chip_compacto(
                                    ui,
                                    p,
                                    n.nombre(),
                                    self.nuevo_perfil_nivel == n,
                                    animar,
                                )
                                .clicked()
                                {
                                    self.nuevo_perfil_nivel = n;
                                }
                            }
                        });
                        ui.add_space(16.0);
                        let bw = ((ui.available_width() - 8.0) * 0.5).max(100.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if btn_suave(ui, p, "Cancelar", 42.0, bw, animar).clicked() {
                                cerrar = true;
                            }
                            if btn_acento(ui, p, "Crear perfil", 42.0, bw, animar).clicked() {
                                crear = true;
                            }
                        });
                    });
            });

        if pedir_nom {
            let actual = self.nuevo_perfil_nombre.clone();
            self.solicitar_texto_nativo(
                "perfil_nuevo_nombre",
                "Nombre del perfil",
                &actual,
                28,
                true,
                now,
            );
        }
        if cerrar {
            self.modal_nuevo_perfil = false;
        } else if crear {
            let nom = self.nuevo_perfil_nombre.trim().to_owned();
            if nom.is_empty() {
                self.mostrar_toast("Escribe un nombre para el perfil.", true, now);
            } else {
                let id = self.data.siguiente_perfil_id;
                self.data.siguiente_perfil_id += 1;
                let nuevo = crate::data::crear_perfil_nuevo(
                    id,
                    nom.clone(),
                    self.nuevo_perfil_objetivo,
                    self.nuevo_perfil_nivel,
                    self.data.perfiles.len(),
                    &self.data.catalogo,
                    self.data.ajustes.descanso_default_secs,
                );
                self.data.perfiles.push(nuevo);
                self.data.perfil_activo_id = id;
                self.sesion = None;
                self.descanso_activo = false;
                self.modal_nuevo_perfil = false;
                self.guardar_ahora(now);
                self.mostrar_toast(format!("Perfil {nom} creado"), false, now);
            }
        }
    }

    fn dibujar_modal_borrar_perfil(
        &mut self,
        ctx: &egui::Context,
        p: &Palette,
        screen: Rect,
        now: f64,
    ) {
        let Some(target_id) = self.modal_borrar_perfil_id else {
            return;
        };
        let animar = self.data.ajustes.animaciones_fluidas;
        let target_nom = self
            .data
            .perfiles
            .iter()
            .find(|pf| pf.id == target_id)
            .map(|pf| pf.nombre.clone())
            .unwrap_or_else(|| "Perfil".into());

        let mut cancelar = false;
        let mut confirmar = false;

        egui::Area::new(Id::new("modal_del_perfil"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (bg_rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(
                    bg_rect,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(0, 0, 0, 168),
                );
                let cw = (screen.width() - 40.0).clamp(260.0, 360.0);
                let card_rect = Rect::from_center_size(screen.center(), egui::vec2(cw, 200.0));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(card_rect));
                egui::Frame::none()
                    .fill(p.glass_fill_elevated)
                    .stroke(Stroke::new(1.1, p.glass_rim_top))
                    .rounding(Rounding::same(22.0))
                    .inner_margin(Margin::symmetric(18.0, 18.0))
                    .show(&mut child, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(rich_bold(
                            format!("¿Eliminar {target_nom}?"),
                            p.fs(18.0),
                            p.text_primary,
                        ));
                        ui.add_space(6.0);
                        ui.label(rich_reg(
                            "Se eliminará este perfil junto con su plan e historial.",
                            p.fs(12.8),
                            p.text_secondary,
                        ));
                        ui.add_space(16.0);
                        let bw = ((ui.available_width() - 8.0) * 0.5).max(100.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if btn_suave(ui, p, "Cancelar", 42.0, bw, animar).clicked() {
                                cancelar = true;
                            }
                            if btn_peligro(ui, p, "Eliminar", 42.0, bw, animar).clicked() {
                                confirmar = true;
                            }
                        });
                    });
            });

        if cancelar {
            self.modal_borrar_perfil_id = None;
        } else if confirmar {
            if self.data.perfiles.len() > 1 {
                if let Some(pos) = self.data.perfiles.iter().position(|pf| pf.id == target_id) {
                    if let Some(path) = self.data.perfiles[pos].avatar_path.take() {
                        let _ = fs::remove_file(path);
                    }
                    self.data.perfiles.remove(pos);
                    self.avatar_cache.remove(&target_id);
                }
                self.data.perfil_activo_id = self.data.perfiles[0].id;
                self.sesion = None;
                self.descanso_activo = false;
                self.guardar_ahora(now);
                self.mostrar_toast("Perfil eliminado", false, now);
            }
            self.modal_borrar_perfil_id = None;
        }
    }

    fn dibujar_modal_nuevo_ejercicio(
        &mut self,
        ctx: &egui::Context,
        p: &Palette,
        screen: Rect,
        now: f64,
    ) {
        if !self.modal_nuevo_ejercicio {
            return;
        }
        let animar = self.data.ajustes.animaciones_fluidas;
        let mut cerrar = false;
        let mut crear = false;
        let mut pedir_nom = false;
        let mut pedir_desc = false;

        egui::Area::new(Id::new("modal_new_ej"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (bg_rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(
                    bg_rect,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(0, 0, 0, 168),
                );
                let cw = (screen.width() - 30.0).clamp(270.0, 410.0);
                let ch = (screen.height()
                    - self.data.ajustes.margen_superior
                    - self.data.ajustes.margen_inferior
                    - 40.0)
                    .clamp(320.0, 560.0);
                let card_rect = Rect::from_center_size(screen.center(), egui::vec2(cw, ch));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(card_rect));
                egui::Frame::none()
                    .fill(p.glass_fill_elevated)
                    .stroke(Stroke::new(1.1, p.glass_rim_top))
                    .rounding(Rounding::same(22.0))
                    .inner_margin(Margin::symmetric(16.0, 14.0))
                    .show(&mut child, |ui| {
                        ScrollArea::vertical()
                            .id_salt("scroll_new_ej")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(rich_bold("Nuevo ejercicio", p.fs(18.5), p.text_primary));
                                ui.add_space(8.0);

                                ui.label(rich_reg("Nombre", p.fs(12.2), p.text_secondary));
                                if campo_texto_nativo(
                                    ui,
                                    p,
                                    &self.nuevo_ej_nombre,
                                    "Ej. Flexiones diamante",
                                    40.0,
                                )
                                .clicked()
                                {
                                    pedir_nom = true;
                                }
                                ui.add_space(6.0);
                                ui.label(rich_reg(
                                    "Nota / técnica (opcional)",
                                    p.fs(12.2),
                                    p.text_secondary,
                                ));
                                if campo_texto_nativo(
                                    ui,
                                    p,
                                    &self.nuevo_ej_desc,
                                    "Consejo breve...",
                                    40.0,
                                )
                                .clicked()
                                {
                                    pedir_desc = true;
                                }
                                ui.add_space(8.0);
                                ui.label(rich_reg("Categoría", p.fs(12.2), p.text_secondary));
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                                    for c in CategoriaEjercicio::todos() {
                                        if chip_compacto(
                                            ui,
                                            p,
                                            c.nombre(),
                                            self.nuevo_ej_cat == c,
                                            animar,
                                        )
                                        .clicked()
                                        {
                                            self.nuevo_ej_cat = c;
                                        }
                                    }
                                });
                                ui.add_space(8.0);
                                ui.label(rich_reg("Medida", p.fs(12.2), p.text_secondary));
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    if chip_compacto(
                                        ui,
                                        p,
                                        "Repeticiones",
                                        matches!(self.nuevo_ej_tipo, TipoMedida::Repeticiones),
                                        animar,
                                    )
                                    .clicked()
                                    {
                                        self.nuevo_ej_tipo = TipoMedida::Repeticiones;
                                        self.nuevo_ej_valor = self.nuevo_ej_valor.min(30).max(6);
                                    }
                                    if chip_compacto(
                                        ui,
                                        p,
                                        "Tiempo (seg)",
                                        matches!(self.nuevo_ej_tipo, TipoMedida::TiempoSegs),
                                        animar,
                                    )
                                    .clicked()
                                    {
                                        self.nuevo_ej_tipo = TipoMedida::TiempoSegs;
                                        self.nuevo_ej_valor = self.nuevo_ej_valor.max(20);
                                    }
                                });
                                ui.add_space(8.0);
                                ui.label(rich_reg("Series", p.fs(12.2), p.text_secondary));
                                slider_seguro_u32(
                                    ui,
                                    p,
                                    "nej_ser",
                                    &mut self.nuevo_ej_series,
                                    1,
                                    12,
                                    1,
                                    "",
                                    animar,
                                );
                                let es_t = matches!(self.nuevo_ej_tipo, TipoMedida::TiempoSegs);
                                ui.label(rich_reg(
                                    if es_t { "Segundos" } else { "Repeticiones" },
                                    p.fs(12.2),
                                    p.text_secondary,
                                ));
                                if es_t {
                                    slider_seguro_u32(
                                        ui,
                                        p,
                                        "nej_val",
                                        &mut self.nuevo_ej_valor,
                                        10,
                                        300,
                                        5,
                                        " s",
                                        animar,
                                    );
                                } else {
                                    slider_seguro_u32(
                                        ui,
                                        p,
                                        "nej_val",
                                        &mut self.nuevo_ej_valor,
                                        1,
                                        60,
                                        1,
                                        " r",
                                        animar,
                                    );
                                }
                                ui.label(rich_reg("Descanso", p.fs(12.2), p.text_secondary));
                                slider_seguro_u32(
                                    ui,
                                    p,
                                    "nej_des",
                                    &mut self.nuevo_ej_descanso,
                                    15,
                                    240,
                                    5,
                                    " s",
                                    animar,
                                );

                                ui.add_space(12.0);
                                let bw = ((ui.available_width() - 8.0) * 0.5).max(100.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    if btn_suave(ui, p, "Cancelar", 42.0, bw, animar).clicked() {
                                        cerrar = true;
                                    }
                                    if btn_acento(ui, p, "Guardar", 42.0, bw, animar).clicked() {
                                        crear = true;
                                    }
                                });
                            });
                    });
            });

        if pedir_nom {
            let actual = self.nuevo_ej_nombre.clone();
            self.solicitar_texto_nativo(
                "ej_nuevo_nombre",
                "Nombre del ejercicio",
                &actual,
                40,
                false,
                now,
            );
        }
        if pedir_desc {
            let actual = self.nuevo_ej_desc.clone();
            self.solicitar_texto_nativo(
                "ej_nuevo_desc",
                "Nota breve",
                &actual,
                90,
                false,
                now,
            );
        }
        if cerrar {
            self.modal_nuevo_ejercicio = false;
        } else if crear {
            let nom = self.nuevo_ej_nombre.trim().to_owned();
            if nom.is_empty() {
                self.mostrar_toast("Escribe un nombre para el ejercicio.", true, now);
            } else {
                let id = self.data.siguiente_ejercicio_id;
                self.data.siguiente_ejercicio_id += 1;
                self.data.catalogo.push(Ejercicio {
                    id,
                    nombre: nom.clone(),
                    categoria: self.nuevo_ej_cat,
                    tipo: self.nuevo_ej_tipo,
                    dificultad: "Propio".into(),
                    descripcion: self.nuevo_ej_desc.trim().to_owned(),
                    personalizado: true,
                });
                let active_id = self.data.perfil_activo_id;
                for pf in &mut self.data.perfiles {
                    pf.ejercicios.push(ConfigEjercicio {
                        ejercicio_id: id,
                        activo: pf.id == active_id,
                        series: self.nuevo_ej_series,
                        valor: self.nuevo_ej_valor,
                        descanso_secs: self.nuevo_ej_descanso,
                    });
                }
                self.modal_nuevo_ejercicio = false;
                self.guardar_ahora(now);
                self.mostrar_toast(format!("{nom} añadido al catálogo"), false, now);
            }
        }
    }

    fn dibujar_crop_editor(&mut self, ctx: &egui::Context, p: &Palette, screen: Rect, now: f64) {
        let Some(crop) = self.crop.as_mut() else {
            return;
        };
        let animar = self.data.ajustes.animaciones_fluidas;
        let t_in = if animar {
            ease_out_cubic(((now - crop.abierto_en).max(0.0) as f32 / 0.25).clamp(0.0, 1.0))
        } else {
            1.0
        };
        if t_in < 1.0 {
            ctx.request_repaint();
        }

        let mt = ctx.input(|i| i.multi_touch());
        if let Some(m) = mt {
            if m.zoom_delta.is_finite() && (m.zoom_delta - 1.0).abs() > 0.002 {
                crop.zoom = (crop.zoom * m.zoom_delta).clamp(1.0, 4.0);
            }
            let d = m.translation_delta;
            if d.x.is_finite() && d.y.is_finite() && d.length_sq() > 0.0 {
                let w = crop.img_w.max(1) as f32;
                let h = crop.img_h.max(1) as f32;
                let vp_side = (screen.width() - 56.0).clamp(220.0, 310.0);
                let circle_r = vp_side * 0.44;
                let crop_side = (w.min(h) / crop.zoom).max(1.0);
                let scale = (circle_r * 2.0) / crop_side;
                crop.cx -= d.x / (w * scale);
                crop.cy -= d.y / (h * scale);
            }
        }

        let mut accion: Option<u8> = None; // 1 = cancelar, 2 = guardar
        egui::Area::new(Id::new("overlay_crop_editor"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (bg_rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(
                    bg_rect,
                    Rounding::ZERO,
                    Color32::from_rgba_unmultiplied(12, 14, 18, (238.0 * t_in).round() as u8),
                );
                let vp_side = (screen.width() - 56.0).clamp(220.0, 310.0);
                let cw = (vp_side + 36.0).min(screen.width() - 24.0);
                let ch = vp_side + 190.0;
                let card_rect = Rect::from_center_size(screen.center(), egui::vec2(cw, ch));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(card_rect));
                egui::Frame::none()
                    .fill(p.glass_fill_elevated)
                    .stroke(Stroke::new(1.1, p.glass_rim_top))
                    .rounding(Rounding::same(24.0))
                    .inner_margin(Margin::symmetric(16.0, 14.0))
                    .show(&mut child, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(rich_bold("Encuadrar foto", p.fs(18.0), p.text_primary));
                            ui.label(rich_reg(
                                "Arrastra la imagen o usa pellizco / controles de zoom.",
                                p.fs(11.8),
                                p.text_secondary,
                            ));
                        });
                        ui.add_space(10.0);

                        let (vp_rect, vp_resp) =
                            ui.allocate_exact_size(Vec2::splat(vp_side), Sense::drag());
                        let circle_r = vp_side * 0.44;
                        let w = crop.img_w.max(1) as f32;
                        let h = crop.img_h.max(1) as f32;
                        let crop_side = (w.min(h) / crop.zoom).max(1.0);
                        let scale = (circle_r * 2.0) / crop_side;

                        if vp_resp.dragged() && mt.is_none() {
                            let d = vp_resp.drag_delta();
                            crop.cx -= d.x / (w * scale);
                            crop.cy -= d.y / (h * scale);
                            crop.arrastrando = true;
                        } else {
                            crop.arrastrando = false;
                        }

                        let half_nx = (crop_side * 0.5) / w;
                        let half_ny = (crop_side * 0.5) / h;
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

                        let disp_w = w * scale;
                        let disp_h = h * scale;
                        let center = vp_rect.center();
                        let img_min = egui::pos2(
                            center.x - crop.cx * disp_w,
                            center.y - crop.cy * disp_h,
                        );
                        let img_rect = Rect::from_min_size(img_min, egui::vec2(disp_w, disp_h));

                        ui.painter()
                            .rect_filled(vp_rect, Rounding::same(16.0), Color32::BLACK);
                        ui.painter().with_clip_rect(vp_rect).image(
                            crop.tex.id(),
                            img_rect,
                            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        dibujar_mascara_circular_recorte(
                            ui.painter(),
                            vp_rect,
                            circle_r,
                            Color32::from_rgba_unmultiplied(12, 14, 18, 178),
                            p.accent,
                            crop.arrastrando,
                        );

                        ui.add_space(10.0);
                        let z_txt = format!("{:.1}×", crop.zoom);
                        slider_seguro_f32(
                            ui,
                            p,
                            "crop_zoom",
                            &mut crop.zoom,
                            1.0,
                            4.0,
                            0.1,
                            &z_txt,
                            animar,
                        );
                        ui.add_space(10.0);
                        let bw = ((ui.available_width() - 8.0) * 0.5).max(96.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if btn_suave(ui, p, "Cancelar", 42.0, bw, animar).clicked() {
                                accion = Some(1);
                            }
                            if btn_acento(ui, p, "Usar foto", 42.0, bw, animar).clicked() {
                                accion = Some(2);
                            }
                        });
                    });
            });

        if let Some(a) = accion {
            if a == 1 {
                if let Some(c) = self.crop.take() {
                    let _ = fs::remove_file(c.origen_path);
                }
            } else if a == 2 {
                let c = self.crop.take().unwrap();
                let dest = self
                    .data_dir
                    .join(format!("avatar_p{}_{}.png", c.perfil_id, unix_now_secs()));
                match procesar_y_guardar_avatar_encuadre(&c.origen_path, &dest, c.zoom, c.cx, c.cy)
                {
                    Ok(()) => {
                        let _ = fs::remove_file(&c.origen_path);
                        let dest_str = dest.to_string_lossy().to_string();
                        if let Some(pf) =
                            self.data.perfiles.iter_mut().find(|pf| pf.id == c.perfil_id)
                        {
                            if let Some(old) = pf.avatar_path.replace(dest_str) {
                                if old != dest.to_string_lossy() {
                                    let _ = fs::remove_file(old);
                                }
                            }
                        }
                        self.avatar_cache.remove(&c.perfil_id);
                        self.guardar_ahora(now);
                        self.mostrar_toast("Foto de perfil actualizada", false, now);
                    }
                    Err(e) => {
                        let _ = fs::remove_file(&c.origen_path);
                        self.mostrar_toast(e, true, now);
                    }
                }
            }
        }
    }
}

impl eframe::App for FitnessGlassApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);

        // Revisar archivos enviados por Android (foto o texto del teclado nativo)
        self.poll_nativo(ctx, now);
        if self.esperando_galeria_para.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(220));
        }

        // Actualizar cronómetro de descanso
        if self.descanso_activo {
            if let Some(prev) = self.ultimo_tick {
                let dt = (now - prev).clamp(0.0, 2.0) as f32;
                self.descanso_restante = (self.descanso_restante - dt).max(0.0);
                if self.descanso_restante <= 0.05 {
                    self.descanso_activo = false;
                    self.descanso_restante = 0.0;
                    self.mostrar_toast("¡Descanso terminado! Siguiente serie.", false, now);
                }
            }
            self.ultimo_tick = Some(now);
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        } else {
            self.ultimo_tick = Some(now);
        }

        // Guardado automático atómico con pequeño debounce
        if self.dirty {
            if self.dirty_desde.is_some_and(|t0| now - t0 >= 0.45) {
                self.guardar_ahora(now);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(500));
            }
        }

        let p = Palette::from_ajustes(&self.data.ajustes);
        let style_key = (
            self.data.ajustes.modo_fondo,
            self.data.ajustes.acento,
            self.data.ajustes.intensidad_cristal.to_bits(),
            self.data.ajustes.escala_texto.to_bits(),
        );
        let prev_key = ctx
            .data(|d| d.get_temp::<(ModoFondo, TemaAcento, u32, u32)>(Id::new("applied_style_key")));
        if prev_key != Some(style_key) {
            aplicar_visuales(ctx, &p);
            ctx.data_mut(|d| d.insert_temp(Id::new("applied_style_key"), style_key));
        }

        let screen = ctx.screen_rect();
        dibujar_fondo(
            &ctx.layer_painter(egui::LayerId::background()),
            screen,
            &p,
            self.data.ajustes.fondo_animado,
            now,
        );

        // 1. Bienvenida animada
        if self.bienvenida_activa {
            self.dibujar_bienvenida(ctx, &p, screen, now);
            self.dibujar_toast(ctx, &p, screen, now);
            return;
        }

        // 2. Configuración inicial obligatoria la primera vez (nombre + foto)
        if !self.data.ajustes.onboarding_completado {
            self.dibujar_onboarding(ctx, &p, screen, now);
            if self.crop.is_some() {
                self.dibujar_crop_editor(ctx, &p, screen, now);
            }
            self.dibujar_toast(ctx, &p, screen, now);
            return;
        }

        // 3. Interfaz principal con animación suave al cambiar de pestaña
        let animar = self.data.ajustes.animaciones_fluidas;
        let tab_t = if animar {
            ease_out_cubic(((now - self.tab_anim_start).max(0.0) as f32 / 0.24).clamp(0.0, 1.0))
        } else {
            1.0
        };
        if tab_t < 1.0 {
            ctx.request_repaint();
        }
        let slide_y = (1.0 - tab_t) * 14.0;

        let top_pad = self.data.ajustes.margen_superior + 10.0;
        let bot_pad = self.data.ajustes.margen_inferior + 86.0;

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let avail = ui.available_rect_before_wrap();
                let content_rect = Rect::from_min_max(
                    egui::pos2(avail.left() + 14.0, avail.top() + top_pad),
                    egui::pos2(
                        avail.right() - 14.0,
                        (avail.bottom() - bot_pad).max(avail.top() + top_pad + 120.0),
                    ),
                );
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(content_rect));
                ScrollArea::vertical()
                    .id_salt(("tab_scroll", self.tab.index()))
                    .auto_shrink([false, false])
                    .show(&mut child, |ui| {
                        ui.set_width(content_rect.width());
                        ui.add_space(slide_y);
                        match self.tab {
                            Tab::Inicio => self.ui_inicio(ui, &p, now),
                            Tab::Entrenar => self.ui_entrenar(ui, &p, now),
                            Tab::Plan => self.ui_plan(ui, &p, now),
                            Tab::Catalogo => self.ui_catalogo(ui, &p, now),
                            Tab::Perfil => self.ui_perfil(ui, &p, now),
                        }
                        ui.add_space(16.0);
                    });
            });

        self.dibujar_dock(ctx, &p, screen, now);

        // Modales y editor circular de foto
        self.dibujar_modal_reset(ctx, &p, screen, now);
        self.dibujar_modal_nuevo_perfil(ctx, &p, screen, now);
        self.dibujar_modal_borrar_perfil(ctx, &p, screen, now);
        self.dibujar_modal_nuevo_ejercicio(ctx, &p, screen, now);
        if self.crop.is_some() {
            self.dibujar_crop_editor(ctx, &p, screen, now);
        }

        self.dibujar_toast(ctx, &p, screen, now);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.dirty {
            let _ = guardar_datos_atomico(&self.data_dir, &self.data);
        }
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: AndroidApp) {
    let data_dir = app
        .internal_data_path()
        .unwrap_or_else(|| PathBuf::from("/data/data/com.evan.ejercicios/files"));
    let app_clone = app.clone();

    let mut options = eframe::NativeOptions::default();
    options.event_loop_builder = Some(Box::new(move |builder| {
        builder.with_android_app(app);
    }));
    options.renderer = eframe::Renderer::Glow;

    let _ = eframe::run_native(
        "Fitness Glass",
        options,
        Box::new(move |cc| Ok(Box::new(FitnessGlassApp::new(cc, data_dir, Some(app_clone))))),
    );
}
