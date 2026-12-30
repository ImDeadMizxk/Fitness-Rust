<div align="center">

<img src="icon-rounded.svg" alt="Fitness Glass Logo" width="136" height="136" />

# Fitness Glass

**Entrenamiento personal de precisión en Android con estética Glass Oscure, tipografía Roboto y controles nativos.**

![Versión](https://img.shields.io/badge/versión-3.2.0-0d1117?style=for-the-badge&labelColor=161b22&color=f0a67d)
![Plataforma](https://img.shields.io/badge/Android-7.0%2B%20(ARM64)-0d1117?style=for-the-badge&labelColor=161b22&color=50bc92)
![Lenguaje](https://img.shields.io/badge/Rust-eframe%20%2F%20egui-0d1117?style=for-the-badge&labelColor=161b22&color=ce6a4c)
![Fuente](https://img.shields.io/badge/Tipografía-Roboto-0d1117?style=for-the-badge&labelColor=161b22&color=a886f8)

</div>

---

## Novedades v3.2

- **Onboarding de primer inicio:** al abrir la app por primera vez solicita tu **nombre obligatorio** (`"Tú nombre"`) y **foto de perfil opcional**, anclado en la parte superior para que el teclado de Android no tape el campo antes de pasar a **Inicio**.
- **Teclado nativo de Android:** sin teclado virtual integrado (`keyboard.rs` desactivado); al tocar cualquier campo se utiliza el teclado real del teléfono.
- **Foto de perfil con recorte circular:** selector de galería con vista previa, arrastre para encuadrar y zoom interactivo.
- **Controles `-` / `+` alineados:** ajustes protegidos contra toques accidentales al deslizar (contraste, tamaño de texto, descanso base, zona horaria y márgenes) dispuestos en columna con ancho fijo para el valor central (`64.0 px`).
- **Tema Glass Oscure y personalización ampliada:**
  - Tema principal **`Glass Oscure`** por defecto (`fondo_animado: true`, `escala_texto: 1.0` / 100%) junto a temas oscuros y claros.
  - Selector de **16 colores de aro** para perfiles en cuadrícula (`horizontal_wrapped`) y múltiples colores de acento.
- **Navegación y animaciones fluidas:**
  - **Scroll independiente por pestaña** para no arrastrar la posición al cambiar entre vistas.
  - Pantalla *splash* personalizada, aviso flotante (*toast*) y transiciones suaves entre pestañas.
  - Dock inferior flotante con píldora deslizante, ícono y etiqueta reajustados para evitar recortes.
- **Autoguardado silencioso:** persistencia automática en segundo plano (sin badge visible en Ajustes) con escritura segura en `fitness_glass_data.json`.
- **Optimización Android:** compilación `release` (`opt-level = 3`, `lto = "thin"`, `strip`), tipografía Roboto incrustada y empaquetado como **`Fitness Glass`** con ícono adaptativo desde `icon.png`.

---

## Instalación en Android

1. Ve a **Releases** y abre la versión **Latest** (`v3.2.x`).
2. En **Assets**, descarga **`FitnessGlass.apk`**.
3. Instala el APK (se actualiza encima conservando tus perfiles, fotos y datos).

---

## Estructura

```text
.
├── .github/workflows/build.yml  # Descarga Roboto, genera íconos adaptativos y compila APK release
├── src/
│   ├── lib.rs                   # Entrada Android/eframe, transiciones, scroll por pestaña y capas superiores
│   ├── models.rs                # Structs/enums (AppData, AjustesApp, ModoFondo::GlassOscure, TemaAcento)
│   ├── data.rs                  # Datos iniciales, plantillas semanales y creación de perfiles
│   ├── state.rs                 # Estado global (FitnessApp), onboarding, temporizador y autoguardado
│   ├── theme/
│   │   ├── mod.rs               # Reexportaciones del tema
│   │   ├── typography.rs        # Fuentes Roboto y escalado de texto
│   │   ├── palette.rs           # Paletas (Glass Oscure), acentos y 16 colores de aro
│   │   └── glass.rs             # Tarjetas, botones, logo, anillo de temporizador y controles
│   └── ui/
│       ├── mod.rs               # Conecta components y screens
│       ├── components/
│       │   ├── mod.rs           # Expone dock, modals y overlays (sin teclado virtual)
│       │   ├── dock.rs          # Barra inferior flotante animada sin recortes
│       │   ├── modals.rs        # Recorte circular de foto y confirmación de restablecer todo
│       │   └── overlays.rs      # Splash, toast y onboarding anclado en la parte superior
│       └── screens/
│           ├── mod.rs           # Expone inicio, dias, ejercicios, entreno y ajustes
│           ├── inicio.rs        # Encabezado (avatar 62×62), perfiles, tarjeta hero y estadísticas
│           ├── dias.rs          # Plan semanal y plantillas rápidas (reordenamiento con ^ / v)
│           ├── ejercicios.rs    # Catálogo, filtros por categoría y ejercicios propios
│           ├── entreno.rs       # Temporizador circular, controles y ejercicios del día
│           └── ajustes.rs       # Perfil, 16 colores de aro, temas, controles - / + y reset
├── icon.png                     # Ícono fuente del APK, la app y este README
├── icon-rounded.svg             # Máscara con esquinas redondeadas para el logo en GitHub
└── Cargo.toml                   # Configuración optimizada de fitness_glass (v3.2.0)
