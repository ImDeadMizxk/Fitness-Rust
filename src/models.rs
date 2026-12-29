use serde::{Deserialize, Serialize};

pub const DIAS_LARGO: [&str; 7] = [
    "Lunes",
    "Martes",
    "Miércoles",
    "Jueves",
    "Viernes",
    "Sábado",
    "Domingo",
];

pub const DIAS_CORTO: [&str; 7] = ["L", "M", "X", "J", "V", "S", "D"];

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TemaVisual {
    #[default]
    PrismaOscuro,
    NegroPuro,
    BlancoPuro,
    PerlaArena,
    CieloGlacial,
    TitanioOscuro,
    ZafiroNoche,
    Esmeralda,
    Carmesi,
    OroCarbon,
}

impl TemaVisual {
    pub fn todos() -> [TemaVisual; 10] {
        [
            TemaVisual::PrismaOscuro,
            TemaVisual::NegroPuro,
            TemaVisual::BlancoPuro,
            TemaVisual::PerlaArena,
            TemaVisual::CieloGlacial,
            TemaVisual::TitanioOscuro,
            TemaVisual::ZafiroNoche,
            TemaVisual::Esmeralda,
            TemaVisual::Carmesi,
            TemaVisual::OroCarbon,
        ]
    }

    pub fn nombre(self) -> &'static str {
        match self {
            TemaVisual::PrismaOscuro => "Prisma Oscuro",
            TemaVisual::NegroPuro => "Negro Puro",
            TemaVisual::BlancoPuro => "Blanco Puro",
            TemaVisual::PerlaArena => "Perla Arena",
            TemaVisual::CieloGlacial => "Cielo Glacial",
            TemaVisual::TitanioOscuro => "Titanio",
            TemaVisual::ZafiroNoche => "Zafiro Noche",
            TemaVisual::Esmeralda => "Esmeralda",
            TemaVisual::Carmesi => "Carmesí",
            TemaVisual::OroCarbon => "Oro y Carbón",
        }
    }

    pub fn etiqueta(self) -> &'static str {
        match self {
            TemaVisual::PrismaOscuro => "Logo",
            TemaVisual::NegroPuro => "AMOLED",
            TemaVisual::BlancoPuro => "Claro",
            TemaVisual::PerlaArena => "Claro",
            TemaVisual::CieloGlacial => "Claro",
            TemaVisual::TitanioOscuro => "Oscuro",
            TemaVisual::ZafiroNoche => "Oscuro",
            TemaVisual::Esmeralda => "Oscuro",
            TemaVisual::Carmesi => "Oscuro",
            TemaVisual::OroCarbon => "Oscuro",
        }
    }

    pub fn es_claro(self) -> bool {
        matches!(
            self,
            TemaVisual::BlancoPuro | TemaVisual::PerlaArena | TemaVisual::CieloGlacial
        )
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AcentoPersonalizado {
    #[default]
    DelTema,
    Hielo,
    Violeta,
    Azul,
    Esmeralda,
    Oro,
    Carmesi,
    Platino,
}

impl AcentoPersonalizado {
    pub fn todos() -> [AcentoPersonalizado; 8] {
        [
            AcentoPersonalizado::DelTema,
            AcentoPersonalizado::Hielo,
            AcentoPersonalizado::Violeta,
            AcentoPersonalizado::Azul,
            AcentoPersonalizado::Esmeralda,
            AcentoPersonalizado::Oro,
            AcentoPersonalizado::Carmesi,
            AcentoPersonalizado::Platino,
        ]
    }

    pub fn nombre(self) -> &'static str {
        match self {
            AcentoPersonalizado::DelTema => "Del tema",
            AcentoPersonalizado::Hielo => "Hielo",
            AcentoPersonalizado::Violeta => "Violeta",
            AcentoPersonalizado::Azul => "Azul",
            AcentoPersonalizado::Esmeralda => "Esmeralda",
            AcentoPersonalizado::Oro => "Oro",
            AcentoPersonalizado::Carmesi => "Carmesí",
            AcentoPersonalizado::Platino => "Platino",
        }
    }
}

// Tipos mantenidos por compatibilidad con data.rs y guardados previos
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TemaAcento {
    #[default]
    #[serde(alias = "CianAurora")]
    TitanioHielo,
    #[serde(alias = "EsmeraldaNeo")]
    ZafiroProfundo,
    #[serde(alias = "VioletaPulso")]
    PlatinoPuro,
    #[serde(alias = "AmbarSolar")]
    BronceOscuro,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ModoFondo {
    #[default]
    Oscuro,
    Claro,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CategoriaEjercicio {
    Pecho,
    Espalda,
    Piernas,
    HombrosBrazos,
    Core,
    Cardio,
}

impl CategoriaEjercicio {
    pub fn todos() -> [CategoriaEjercicio; 6] {
        [
            CategoriaEjercicio::Pecho,
            CategoriaEjercicio::Espalda,
            CategoriaEjercicio::Piernas,
            CategoriaEjercicio::HombrosBrazos,
            CategoriaEjercicio::Core,
            CategoriaEjercicio::Cardio,
        ]
    }

    pub fn nombre(self) -> &'static str {
        match self {
            CategoriaEjercicio::Pecho => "Pecho",
            CategoriaEjercicio::Espalda => "Espalda",
            CategoriaEjercicio::Piernas => "Piernas",
            CategoriaEjercicio::HombrosBrazos => "Brazos",
            CategoriaEjercicio::Core => "Core",
            CategoriaEjercicio::Cardio => "Cardio",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoMedida {
    Repeticiones,
    TiempoSegs,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ObjetivoPersona {
    #[default]
    Fuerza,
    Resistencia,
    Definicion,
    SaludGeneral,
}

impl ObjetivoPersona {
    pub fn todos() -> [ObjetivoPersona; 4] {
        [
            ObjetivoPersona::Fuerza,
            ObjetivoPersona::Resistencia,
            ObjetivoPersona::Definicion,
            ObjetivoPersona::SaludGeneral,
        ]
    }

    pub fn nombre(self) -> &'static str {
        match self {
            ObjetivoPersona::Fuerza => "Fuerza",
            ObjetivoPersona::Resistencia => "Resistencia",
            ObjetivoPersona::Definicion => "Definición",
            ObjetivoPersona::SaludGeneral => "Salud",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NivelPersona {
    Principiante,
    #[default]
    Intermedio,
    Avanzado,
}

impl NivelPersona {
    pub fn todos() -> [NivelPersona; 3] {
        [
            NivelPersona::Principiante,
            NivelPersona::Intermedio,
            NivelPersona::Avanzado,
        ]
    }

    pub fn nombre(self) -> &'static str {
        match self {
            NivelPersona::Principiante => "Principiante",
            NivelPersona::Intermedio => "Intermedio",
            NivelPersona::Avanzado => "Avanzado",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Ejercicio {
    pub id: u32,
    pub nombre: String,
    pub categoria: CategoriaEjercicio,
    pub tipo: TipoMedida,
    pub dificultad: String,
    pub descripcion: String,
    pub personalizado: bool,
}

impl Default for Ejercicio {
    fn default() -> Self {
        Self {
            id: 0,
            nombre: String::new(),
            categoria: CategoriaEjercicio::Pecho,
            tipo: TipoMedida::Repeticiones,
            dificultad: "Media".into(),
            descripcion: String::new(),
            personalizado: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct ConfigEjercicio {
    pub ejercicio_id: u32,
    pub activo: bool,
    pub series: u32,
    pub valor: u32,
    pub descanso_secs: u32,
}

impl Default for ConfigEjercicio {
    fn default() -> Self {
        Self {
            ejercicio_id: 0,
            activo: true,
            series: 3,
            valor: 12,
            descanso_secs: 60,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct PlanDia {
    pub dia_idx: usize,
    pub activo: bool,
    pub nombre_rutina: String,
    pub ejercicio_ids: Vec<u32>,
}

impl Default for PlanDia {
    fn default() -> Self {
        Self {
            dia_idx: 0,
            activo: false,
            nombre_rutina: "Descanso".into(),
            ejercicio_ids: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct RegistroSesion {
    pub fecha: String,
    pub dia_nombre: String,
    pub rutina: String,
    pub ejercicios_hechos: usize,
    pub series_totales: u32,
    pub duracion_mins: u32,
}

impl Default for RegistroSesion {
    fn default() -> Self {
        Self {
            fecha: String::new(),
            dia_nombre: String::new(),
            rutina: String::new(),
            ejercicios_hechos: 0,
            series_totales: 0,
            duracion_mins: 0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct PerfilPersona {
    pub id: u32,
    pub nombre: String,
    pub avatar_color_idx: usize,
    pub objetivo: ObjetivoPersona,
    pub nivel: NivelPersona,
    pub ejercicios: Vec<ConfigEjercicio>,
    pub plan_semanal: Vec<PlanDia>,
    pub historial: Vec<RegistroSesion>,
}

impl Default for PerfilPersona {
    fn default() -> Self {
        Self {
            id: 1,
            nombre: "Principal".into(),
            avatar_color_idx: 0,
            objetivo: ObjetivoPersona::Fuerza,
            nivel: NivelPersona::Intermedio,
            ejercicios: Vec::new(),
            plan_semanal: Vec::new(),
            historial: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct AjustesApp {
    pub tema: TemaVisual,
    pub acento_custom: AcentoPersonalizado,
    pub modo_fondo: ModoFondo,
    pub acento: TemaAcento,
    pub intensidad_cristal: f32,
    pub animaciones_fluidas: bool,
    pub ahorro_bateria: bool,
    pub descanso_default_secs: u32,
    pub auto_descanso: bool,
    pub mostrar_bienvenida: bool,
    pub zona_horaria_horas: i32,
    pub margen_superior: f32,
    pub margen_inferior: f32,
}

impl Default for AjustesApp {
    fn default() -> Self {
        Self {
            tema: TemaVisual::PrismaOscuro,
            acento_custom: AcentoPersonalizado::DelTema,
            modo_fondo: ModoFondo::Oscuro,
            acento: TemaAcento::TitanioHielo,
            intensidad_cristal: 0.76,
            animaciones_fluidas: true,
            ahorro_bateria: false,
            descanso_default_secs: 60,
            auto_descanso: true,
            mostrar_bienvenida: true,
            zona_horaria_horas: -5,
            margen_superior: 34.0,
            margen_inferior: 18.0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct AppData {
    pub siguiente_perfil_id: u32,
    pub siguiente_ejercicio_id: u32,
    pub perfil_activo_id: u32,
    pub ajustes: AjustesApp,
    pub catalogo: Vec<Ejercicio>,
    pub perfiles: Vec<PerfilPersona>,
}

impl AppData {
    pub fn perfil_activo_idx(&self) -> usize {
        self.perfiles
            .iter()
            .position(|p| p.id == self.perfil_activo_id)
            .unwrap_or(0)
    }

    pub fn buscar_ejercicio(&self, id: u32) -> Option<&Ejercicio> {
        self.catalogo.iter().find(|e| e.id == id)
    }

    pub fn sanitize(&mut self) {
        if self.catalogo.is_empty() {
            *self = crate::data::datos_iniciales();
            return;
        }
        if self.perfiles.is_empty() {
            let p = crate::data::crear_perfil_nuevo(
                1,
                "Principal".into(),
                ObjetivoPersona::Fuerza,
                NivelPersona::Intermedio,
                0,
                &self.catalogo,
                self.ajustes.descanso_default_secs,
            );
            self.perfiles.push(p);
            self.siguiente_perfil_id = self.siguiente_perfil_id.max(2);
        }
        if !self.perfiles.iter().any(|p| p.id == self.perfil_activo_id) {
            self.perfil_activo_id = self.perfiles[0].id;
        }
        self.siguiente_perfil_id = self
            .siguiente_perfil_id
            .max(self.perfiles.iter().map(|p| p.id).max().unwrap_or(0) + 1);
        self.siguiente_ejercicio_id = self
            .siguiente_ejercicio_id
            .max(self.catalogo.iter().map(|e| e.id).max().unwrap_or(0) + 1);

        let desc_def = self.ajustes.descanso_default_secs.clamp(15, 240);
        self.ajustes.descanso_default_secs = desc_def;
        self.ajustes.intensidad_cristal = self.ajustes.intensidad_cristal.clamp(0.3, 1.0);
        self.ajustes.zona_horaria_horas = self.ajustes.zona_horaria_horas.clamp(-12, 14);
        self.ajustes.margen_superior = self.ajustes.margen_superior.clamp(0.0, 80.0);
        self.ajustes.margen_inferior = self.ajustes.margen_inferior.clamp(0.0, 64.0);

        for perfil in &mut self.perfiles {
            if perfil.plan_semanal.len() != 7 {
                let mut nuevo = Vec::with_capacity(7);
                for d in 0..7 {
                    if let Some(ex) = perfil.plan_semanal.iter().find(|pd| pd.dia_idx == d) {
                        nuevo.push(ex.clone());
                    } else {
                        nuevo.push(PlanDia {
                            dia_idx: d,
                            activo: false,
                            nombre_rutina: "Descanso".into(),
                            ejercicio_ids: Vec::new(),
                        });
                    }
                }
                perfil.plan_semanal = nuevo;
            }
            for ej in &self.catalogo {
                if !perfil.ejercicios.iter().any(|c| c.ejercicio_id == ej.id) {
                    let valor = match ej.tipo {
                        TipoMedida::Repeticiones => 12,
                        TipoMedida::TiempoSegs => 40,
                    };
                    perfil.ejercicios.push(ConfigEjercicio {
                        ejercicio_id: ej.id,
                        activo: false,
                        series: 3,
                        valor,
                        descanso_secs: desc_def,
                    });
                }
            }
            perfil
                .ejercicios
                .retain(|c| self.catalogo.iter().any(|e| e.id == c.ejercicio_id));
            for pd in &mut perfil.plan_semanal {
                pd.ejercicio_ids
                    .retain(|id| self.catalogo.iter().any(|e| e.id == *id));
            }
        }
    }
}
