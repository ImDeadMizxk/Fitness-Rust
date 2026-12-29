use crate::data::datos_iniciales;
use crate::models::AppData;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const ARCHIVO_DATOS: &str = "fitnessglass_data.json";
const ARCHIVO_ANTERIOR: &str = "pulseglass_data.json";

pub fn ruta_archivo(data_dir: &Option<PathBuf>) -> Option<PathBuf> {
    data_dir.as_ref().map(|d| d.join(ARCHIVO_DATOS))
}

pub fn cargar(data_dir: &Option<PathBuf>) -> (AppData, String) {
    let Some(ruta) = ruta_archivo(data_dir) else {
        return (
            datos_iniciales(),
            "Modo temporal (sin ruta de almacenamiento)".into(),
        );
    };

    if !ruta.exists() {
        // Migrar datos previos si existen
        if let Some(dir) = data_dir {
            let viejo = dir.join(ARCHIVO_ANTERIOR);
            if viejo.exists() {
                if let Ok(contenido) = fs::read_to_string(&viejo) {
                    if let Ok(mut data) = serde_json::from_str::<AppData>(&contenido) {
                        data.sanitize();
                        let _ = guardar(data_dir, &data);
                        return (data, "Perfiles previos migrados correctamente".into());
                    }
                }
            }
        }

        let data = datos_iniciales();
        let estado = match guardar(data_dir, &data) {
            Ok(msg) => msg,
            Err(err) => err,
        };
        return (data, estado);
    }

    match fs::read_to_string(&ruta) {
        Ok(contenido) => match serde_json::from_str::<AppData>(&contenido) {
            Ok(mut data) => {
                data.sanitize();
                (data, "Sincronizado en memoria local".into())
            }
            Err(_) => {
                let data = datos_iniciales();
                (data, "Archivo dañado; se restauró copia limpia".into())
            }
        },
        Err(_) => (datos_iniciales(), "No se pudo leer el guardado".into()),
    }
}

pub fn guardar(data_dir: &Option<PathBuf>, data: &AppData) -> Result<String, String> {
    let Some(ruta) = ruta_archivo(data_dir) else {
        return Err("Sin ruta interna disponible".into());
    };

    if let Some(parent) = ruta.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let json = serde_json::to_string_pretty(data)
        .map_err(|e| format!("Error al serializar: {e}"))?;

    let tmp = ruta.with_extension("json.tmp");
    let res = fs::write(&tmp, &json).and_then(|_| fs::rename(&tmp, &ruta));
    if res.is_ok() {
        return Ok(format!(
            "Guardado {}",
            fecha_hoy_corta(data.ajustes.zona_horaria_horas)
        ));
    }

    fs::write(&ruta, &json)
        .map(|_| {
            format!(
                "Guardado {}",
                fecha_hoy_corta(data.ajustes.zona_horaria_horas)
            )
        })
        .map_err(|e| format!("Error al guardar: {e}"))
}

pub fn hoy_dia_semana_idx(offset_horas: i32) -> usize {
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let local_secs = now_secs + (offset_horas as i64) * 3600;
    let days = local_secs.div_euclid(86_400);
    ((days + 3).rem_euclid(7)) as usize
}

pub fn fecha_hoy_corta(offset_horas: i32) -> String {
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let local_secs = now_secs + (offset_horas as i64) * 3600;
    let z = local_secs.div_euclid(86_400) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let seg_dia = local_secs.rem_euclid(86_400);
    let hh = seg_dia / 3600;
    let mm = (seg_dia % 3600) / 60;
    format!("{d:02}/{m:02}/{y} {hh:02}:{mm:02}")
}
