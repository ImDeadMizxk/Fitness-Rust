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
pub enum TemaAcento {
    #[default]
    DuraznoCalido,
    #[serde(alias = "CianAurora")]
    TitanioHielo,
    #[serde(alias = "EsmeraldaNeo")]
    ZafiroProfundo,
    #[serde(alias = "VioletaPulso")]
    PlatinoPuro,
    VioletaPrisma,
    EsmeraldaCristal,
    #[serde(alias = "BronceOscuro", alias = "AmbarSolar")]
    AmbarDorado,
    RubiCristal,
    CoralVivo,
    MentaFresca,
    CobaltoElectrico,
    RosaCuarzo,
    OroChampan,
    CianGlaciar,
    LimaNeo,
}

impl TemaAcento {
    pub fn todos() -> [TemaAcento; 15] {
        [
            TemaAcento::DuraznoCalido,
            TemaAcento::TitanioHielo,
            TemaAcento::ZafiroProfundo,
            TemaAcento::PlatinoPuro,
            TemaAcento::VioletaPrisma,
            TemaAcento::EsmeraldaCristal,
            TemaAcento::AmbarDorado,
            TemaAcento::RubiCristal,
            TemaAcento::CoralVivo,
            TemaAcento::MentaFresca,
            TemaAcento::CobaltoElectrico,
            TemaAcento::RosaCuarzo,
            TemaAcento::OroChampan,
            TemaAcento::CianGlaciar,
            TemaAcento::LimaNeo,
        ]
    }

    pub fn nombre(self) -> &'static str {
        match self {
            TemaAcento::DuraznoCalido => "Durazno",
            TemaAcento::TitanioHielo => "Hielo",
            TemaAcento::ZafiroProfundo => "Zafiro",
            TemaAcento::PlatinoPuro => "Platino",
            TemaAcento::VioletaPrisma => "Prisma",
            TemaAcento::EsmeraldaCristal => "Esmeralda",
            TemaAcento::AmbarDorado => "Ámbar",
            TemaAcento::RubiCristal => "Rubí",
            TemaAcento::CoralVivo => "Coral",
            TemaAcento::MentaFresca => "Menta",
            TemaAcento::CobaltoElectrico => "Cobalto",
            TemaAcento::RosaCuarzo => "Rosa",
            TemaAcento::OroChampan => "Oro",
            TemaAcento::CianGlaciar => "Cian",
            TemaAcento::LimaNeo => "Lima",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ModoFondo {
    #[default]
    #[serde(alias = "RustifyOscuro")]
    GlassOscuro,
    #[serde(alias = "Oscuro")]
    Obsidiana,
    NegroOled,
    #[serde(alias = "Claro")]
    BlancoCristal,
    ArenaPerla,
    Grafito,
    ZafiroNocturno,
    EsmeraldaNocturno,
    AmatistaNocturna,
    CarmesiNocturno,
    OceanoProfundo,
    CremaSuave,
    PizarraFria,
}

impl ModoFondo {
    pub fn todos() -> [ModoFondo; 13] {
        [
            ModoFondo::GlassOscuro,
            ModoFondo::Obsidiana,
            ModoFondo::NegroOled,
            ModoFondo::BlancoCristal,
            ModoFondo::ArenaPerla,
            ModoFondo::Grafito,
            ModoFondo::ZafiroNocturno,
            ModoFondo::EsmeraldaNocturno,
            ModoFondo::AmatistaNocturna,
            ModoFondo::CarmesiNocturno,
            ModoFondo::OceanoProfundo,
            ModoFondo::CremaSuave,
            ModoFondo::PizarraFria,
        ]
    }

    pub fn nombre(self) -> &'static str {
        match self {
            ModoFondo::GlassOscuro => "Glass",
            ModoFondo::Obsidiana => "Obsidiana",
            ModoFondo::NegroOled => "Negro OLED",
            ModoFondo::BlancoCristal => "Blanco",
            ModoFondo::ArenaPerla => "Arena",
            ModoFondo::Grafito => "Grafito",
            ModoFondo::ZafiroNocturno => "Medianoche",
            ModoFondo::EsmeraldaNocturno => "Bosque",
            ModoFondo::AmatistaNocturna => "Amatista",
            ModoFondo::CarmesiNocturno => "Carmesí",
            ModoFondo::OceanoProfundo => "Océano",
            ModoFondo::CremaSuave => "Crema",
            ModoFondo::PizarraFria => "Pizarra",
        }
    }

    pub fn subtitulo(self) -> &'static str {
        match self {
            ModoFondo::GlassOscuro => "Carbón cálido",
            ModoFondo::Obsidiana => "Carbón sólido",
            ModoFondo::NegroOled => "Negro puro",
            ModoFondo::BlancoCristal => "Claro limpio",
            ModoFondo::ArenaPerla => "Marfil cálido",
            ModoFondo::Grafito => "Gris titanio",
            ModoFondo::ZafiroNocturno => "Azul profundo",
            ModoFondo::EsmeraldaNocturno => "Verde oscuro",
            ModoFondo::AmatistaNocturna => "Violeta oscuro",
            ModoFondo::CarmesiNocturno => "Vino oscuro",
            ModoFondo::OceanoProfundo => "Petróleo frío",
            ModoFondo::CremaSuave => "Beige claro",
            ModoFondo::PizarraFria => "Azul acero",
        }
    }

    pub fn es_claro(self) -> bool {
        matches!(
            self,
            ModoFondo::BlancoCristal | ModoFondo::ArenaPerla | ModoFondo::CremaSuave
        )
    }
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
    pub avatar_path: Option<String>,
    pub objetivo: ObjetivoPersona,
    pub nivel: NivelPersona,
    pub ejercicios: Vec<ConfigEjercicio>,
    pub plan_semanal: Vec<PlanDia>,
    pub historial: Vec<RegistroSesion>,
}

impl PerfilPersona {
    pub fn tiene_nombre_personalizado(&self) -> bool {
        let n = self.nombre.trim();
        !n.is_empty()
            && !n.eq_ignore_ascii_case("Principal")
            && !n.starts_with("Perfil ")
    }

    pub fn dias_activos(&self) -> usize {
        self.plan_semanal.iter().filter(|d| d.activo).count()
    }

    pub fn ejercicios_activos(&self) -> usize {
        self.ejercicios.iter().filter(|c| c.activo).count()
    }

    pub fn total_series_historial(&self) -> u32 {
        self.historial.iter().map(|r| r.series_totales).sum()
    }

    pub fn total_minutos_historial(&self) -> u32 {
        self.historial.iter().map(|r| r.duracion_mins).sum()
    }
}

impl Default for PerfilPersona {
    fn default() -> Self {
        Self {
            id: 1,
            nombre: "Principal".into(),
            avatar_color_idx: 0,
            avatar_path: None,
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
    pub modo_fondo: ModoFondo,
    pub acento: TemaAcento,
    pub intensidad_cristal: f32,
    pub escala_texto: f32,
    pub animaciones_fluidas: bool,
    pub fondo_animado: bool,
    pub descanso_default_secs: u32,
    pub auto_descanso: bool,
    pub mostrar_bienvenida: bool,
    pub onboarding_completado: bool,
    pub zona_horaria_horas: i32,
    pub margen_superior: f32,
    pub margen_inferior: f32,
}

impl Default for AjustesApp {
    fn default() -> Self {
        Self {
            modo_fondo: ModoFondo::GlassOscuro,
            acento: TemaAcento::DuraznoCalido,
            intensidad_cristal: 0.78,
            escala_texto: 1.0,
            animaciones_fluidas: true,
            fondo_animado: false,
            descanso_default_secs: 60,
            auto_descanso: true,
            mostrar_bienvenida: true,
            onboarding_completado: false,
            zona_horaria_horas: -5,
            margen_superior: 34.0,
            margen_inferior: 48.0,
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
        self.ajustes.intensidad_cristal = self.ajustes.intensidad_cristal.clamp(0.30, 1.0);
        if self.ajustes.escala_texto <= 0.1 || !self.ajustes.escala_texto.is_finite() {
            self.ajustes.escala_texto = 1.0;
        }
        self.ajustes.escala_texto = self.ajustes.escala_texto.clamp(0.88, 1.22);
        self.ajustes.zona_horaria_horas = self.ajustes.zona_horaria_horas.clamp(-12, 14);
        self.ajustes.margen_superior = self.ajustes.margen_superior.clamp(0.0, 80.0);
        self.ajustes.margen_inferior = self.ajustes.margen_inferior.clamp(0.0, 80.0);

        for perfil in &mut self.perfiles {
            if perfil.nombre.trim().is_empty() {
                perfil.nombre = format!("Perfil {}", perfil.id);
            }

            let mut nuevo_plan = Vec::with_capacity(7);
            for d in 0..7 {
                if let Some(ex) = perfil.plan_semanal.iter().find(|pd| pd.dia_idx == d) {
                    nuevo_plan.push(ex.clone());
                } else {
                    nuevo_plan.push(PlanDia {
                        dia_idx: d,
                        activo: false,
                        nombre_rutina: "Descanso".into(),
                        ejercicio_ids: Vec::new(),
                    });
                }
            }
            nuevo_plan.sort_by_key(|pd| pd.dia_idx);
            perfil.plan_semanal = nuevo_plan;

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
            for cfg in &mut perfil.ejercicios {
                cfg.series = cfg.series.clamp(1, 20);
                cfg.valor = cfg.valor.clamp(1, 600);
                cfg.descanso_secs = cfg.descanso_secs.clamp(10, 300);
            }

            for pd in &mut perfil.plan_semanal {
                let mut vistos = Vec::with_capacity(pd.ejercicio_ids.len());
                pd.ejercicio_ids.retain(|id| {
                    if self.catalogo.iter().any(|e| e.id == *id) && !vistos.contains(id) {
                        vistos.push(*id);
                        true
                    } else {
                        false
                    }
                });
            }
        }
    }
}
