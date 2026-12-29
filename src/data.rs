use crate::models::{
    AjustesApp, AppData, CategoriaEjercicio, ConfigEjercicio, Ejercicio, NivelPersona,
    ObjetivoPersona, PerfilPersona, PlanDia, TipoMedida,
};

pub fn catalogo_base() -> Vec<Ejercicio> {
    use CategoriaEjercicio::*;
    use TipoMedida::*;
    let raw: [(u32, &str, CategoriaEjercicio, TipoMedida, &str, &str); 28] = [
        // Pecho
        (1, "Flexiones clásicas", Pecho, Repeticiones, "Fácil", "Pecho, hombros y tríceps"),
        (2, "Flexiones inclinadas", Pecho, Repeticiones, "Fácil", "Ideal para ganar control"),
        (3, "Flexiones diamante", Pecho, Repeticiones, "Media", "Énfasis en tríceps y centro"),
        (4, "Press con mancuernas", Pecho, Repeticiones, "Media", "Fuerza completa de pectoral"),
        (5, "Aperturas en suelo", Pecho, Repeticiones, "Media", "Estiramiento y contracción"),
        // Espalda
        (6, "Remo con mancuerna", Espalda, Repeticiones, "Media", "Dorsal y espalda media"),
        (7, "Dominadas", Espalda, Repeticiones, "Alta", "Fuerza de tracción total"),
        (8, "Superman en suelo", Espalda, TiempoSegs, "Fácil", "Zona lumbar y postura"),
        (9, "Remo invertido", Espalda, Repeticiones, "Media", "Espalda y bíceps en casa"),
        (10, "Ángeles en pared", Espalda, Repeticiones, "Fácil", "Movilidad escapular"),
        // Piernas
        (11, "Sentadillas", Piernas, Repeticiones, "Fácil", "Cuádriceps y glúteos"),
        (12, "Zancadas alternas", Piernas, Repeticiones, "Media", "Equilibrio y pierna"),
        (13, "Puente de glúteo", Piernas, Repeticiones, "Fácil", "Glúteo e isquiotibiales"),
        (14, "Sentadilla isométrica", Piernas, TiempoSegs, "Media", "Resistencia en pared"),
        (15, "Elevación de gemelos", Piernas, Repeticiones, "Fácil", "Pantorrillas firmes"),
        // Brazos y hombros
        (16, "Fondos en silla", HombrosBrazos, Repeticiones, "Fácil", "Tríceps y hombro"),
        (17, "Press militar", HombrosBrazos, Repeticiones, "Media", "Hombro anterior y core"),
        (18, "Elevaciones laterales", HombrosBrazos, Repeticiones, "Fácil", "Hombro lateral definido"),
        (19, "Curl de bíceps", HombrosBrazos, Repeticiones, "Fácil", "Bíceps con control"),
        (20, "Pike push-up", HombrosBrazos, Repeticiones, "Alta", "Fuerza de hombro sin equipo"),
        // Core
        (21, "Plancha frontal", Core, TiempoSegs, "Fácil", "Estabilidad abdominal"),
        (22, "Plancha lateral", Core, TiempoSegs, "Media", "Oblicuos y cadera"),
        (23, "Crunch bicicleta", Core, Repeticiones, "Media", "Abdomen dinámico"),
        (24, "Elevación de piernas", Core, Repeticiones, "Media", "Abdomen inferior"),
        // Cardio / HIIT
        (25, "Jumping jacks", Cardio, TiempoSegs, "Fácil", "Calentamiento y pulso"),
        (26, "Burpees", Cardio, Repeticiones, "Alta", "Cuerpo completo intenso"),
        (27, "Escaladores", Cardio, TiempoSegs, "Media", "Cardio + abdomen"),
        (28, "Rodillas altas", Cardio, TiempoSegs, "Media", "Resistencia cardiovascular"),
    ];

    raw.into_iter()
        .map(|(id, nombre, categoria, tipo, dificultad, descripcion)| Ejercicio {
            id,
            nombre: nombre.into(),
            categoria,
            tipo,
            dificultad: dificultad.into(),
            descripcion: descripcion.into(),
            personalizado: false,
        })
        .collect()
}

pub fn crear_perfil_nuevo(
    id: u32,
    nombre: String,
    objetivo: ObjetivoPersona,
    nivel: NivelPersona,
    avatar_color_idx: usize,
    catalogo: &[Ejercicio],
    descanso_default: u32,
) -> PerfilPersona {
    let (series_base, reps_base, segs_base, desc_mult) = match nivel {
        NivelPersona::Principiante => (3, 10, 30, 1.15),
        NivelPersona::Intermedio => (3, 12, 45, 1.0),
        NivelPersona::Avanzado => (4, 15, 60, 0.85),
    };

    let ejercicios_activos_por_defecto = [1_u32, 3, 6, 8, 11, 12, 13, 16, 17, 19, 21, 23, 25, 27];
    let descanso = ((descanso_default as f32 * desc_mult) as u32).clamp(20, 180);

    let ejercicios = catalogo
        .iter()
        .map(|ej| ConfigEjercicio {
            ejercicio_id: ej.id,
            activo: ejercicios_activos_por_defecto.contains(&ej.id),
            series: series_base,
            valor: match ej.tipo {
                TipoMedida::Repeticiones => reps_base,
                TipoMedida::TiempoSegs => segs_base,
            },
            descanso_secs: descanso,
        })
        .collect();

    let mut perfil = PerfilPersona {
        id,
        nombre,
        avatar_color_idx,
        objetivo,
        nivel,
        ejercicios,
        plan_semanal: Vec::new(),
        historial: Vec::new(),
    };

    aplicar_plantilla_semanal(&mut perfil, 1);
    perfil
}

pub fn aplicar_plantilla_semanal(perfil: &mut PerfilPersona, plantilla: usize) {
    let mut plan = Vec::with_capacity(7);
    for d in 0..7 {
        let (activo, nombre, ids): (bool, &str, Vec<u32>) = match plantilla {
            // 0: Full Body 3 días (L, X, V)
            0 => match d {
                0 => (true, "Full Body A", vec![1, 6, 11, 16, 21, 25]),
                2 => (true, "Full Body B", vec![3, 8, 12, 17, 23, 27]),
                4 => (true, "Full Body C", vec![1, 6, 13, 19, 21, 26]),
                _ => (false, "Descanso", vec![]),
            },
            // 1: Torso / Pierna 4 días (L, M, J, V)
            1 => match d {
                0 => (true, "Torso Fuerza", vec![1, 3, 6, 16, 19]),
                1 => (true, "Pierna y Core", vec![11, 12, 13, 21, 23]),
                3 => (true, "Torso Resistencia", vec![4, 8, 17, 18, 25]),
                4 => (true, "Pierna y Cardio", vec![11, 14, 15, 22, 27]),
                _ => (false, "Descanso", vec![]),
            },
            // 2: Push / Pull / Legs 5 días (L, M, X, V, S)
            2 => match d {
                0 => (true, "Empuje (Push)", vec![1, 3, 16, 17, 18]),
                1 => (true, "Tirón (Pull)", vec![6, 7, 8, 10, 19]),
                2 => (true, "Piernas", vec![11, 12, 13, 14, 15]),
                4 => (true, "Core y Empuje", vec![2, 4, 21, 22, 23]),
                5 => (true, "Cardio HIIT", vec![25, 26, 27, 28, 24]),
                _ => (false, "Descanso", vec![]),
            },
            // 3: Activo en casa 6 días (L a S)
            _ => match d {
                0 => (true, "Pecho y Brazos", vec![1, 3, 16, 19]),
                1 => (true, "Piernas Firmes", vec![11, 12, 13, 15]),
                2 => (true, "Core y Postura", vec![8, 21, 22, 23]),
                3 => (true, "Cardio Express", vec![25, 27, 28]),
                4 => (true, "Espalda y Hombro", vec![6, 9, 10, 20]),
                5 => (true, "Circuito Total", vec![1, 11, 21, 26]),
                _ => (false, "Descanso", vec![]),
            },
        };

        // Activar automáticamente en el perfil los ejercicios asignados por la plantilla
        for id in &ids {
            if let Some(cfg) = perfil.ejercicios.iter_mut().find(|c| c.ejercicio_id == *id) {
                cfg.activo = true;
            }
        }

        plan.push(PlanDia {
            dia_idx: d,
            activo,
            nombre_rutina: nombre.into(),
            ejercicio_ids: ids,
        });
    }
    perfil.plan_semanal = plan;
}

pub fn datos_iniciales() -> AppData {
    let catalogo = catalogo_base();
    let ajustes = AjustesApp::default();
    let perfil_1 = crear_perfil_nuevo(
        1,
        "Principal".into(),
        ObjetivoPersona::Fuerza,
        NivelPersona::Intermedio,
        0,
        &catalogo,
        ajustes.descanso_default_secs,
    );

    AppData {
        siguiente_perfil_id: 2,
        siguiente_ejercicio_id: 29,
        perfil_activo_id: 1,
        ajustes,
        catalogo,
        perfiles: vec![perfil_1],
    }
}
