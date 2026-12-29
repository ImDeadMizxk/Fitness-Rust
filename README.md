<div align="center">

<img src="icon.png" alt="Fitness Glass Logo" width="136" />

# Fitness Glass

**Entrenamiento personal de precisión en Android con estética Glass, tipografía Roboto y controles nativos.**

![Versión](https://img.shields.io/badge/versión-3.2.0-0d1117?style=for-the-badge&labelColor=161b22&color=f0a67d)
![Plataforma](https://img.shields.io/badge/Android-7.0%2B%20(ARM64)-0d1117?style=for-the-badge&labelColor=161b22&color=50bc92)
![Lenguaje](https://img.shields.io/badge/Rust-eframe%20%2F%20egui-0d1117?style=for-the-badge&labelColor=161b22&color=ce6a4c)
![Fuente](https://img.shields.io/badge/Tipografía-Roboto-0d1117?style=for-the-badge&labelColor=161b22&color=a886f8)

</div>

---

## Novedades v3.2

- **Onboarding de primer inicio:** al abrir la app por primera vez solicita tu **foto de perfil** y **nombre** (además de objetivo y nivel) y guarda todo localmente antes de pasar a **Inicio**.
- **Teclado nativo de Android:** sin teclado virtual integrado; al tocar cualquier campo de texto se abre un cuadro nativo oscuro que usa el teclado real del teléfono.
- **Foto de perfil con recorte circular:** selector de galería mediante JNI con vista previa, arrastre para encuadrar y zoom interactivo.
- **Sliders seguros y botones `-` / `+`:** controles protegidos contra toques accidentales y arrastre vertical en pantallas con scroll (descanso, series, repeticiones/tiempo y márgenes).
- **Tema Glass y personalización ampliada:**
  - Tema principal **Glass** (carbón suave con acento durazno cálido) junto a **13 temas** oscuros y claros.
  - **14+ colores de acento**, escala de texto ajustable (*88%–122%*) y márgenes superior/inferior configurables.
- **Animaciones fluidas y bienvenida inteligente:** pantalla *splash* personalizada que detecta si tienes nombre configurado, indicador deslizante en el dock inferior, transiciones suaves entre pestañas y modales animados (activables/desactivables desde Ajustes).
- **Guardado atómico local:** persistencia segura en `fitness_glass_data.json` con escritura temporal (`.tmp`) y migración automática desde archivos de versiones anteriores.
- **Optimización Android:** compilación `release` (`opt-level = 3`, `lto = "thin"`, `strip`), fuente Roboto incrustada y empaquetado como **`Fitness Glass`** con ícono adaptativo desde `icon.png`.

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
│   ├── lib.rs                   # Interfaz, onboarding, puente JNI, dock deslizante, modales y entrada Android
│   ├── models.rs                # Temas, acentos, perfiles, agenda, ajustes y sanitización
│   ├── data.rs                  # Catálogo base y plantillas semanales
│   └── theme.rs                 # Roboto, recorte circular, slider seguro, paletas Glass y animaciones
├── icon.png                     # Ícono fuente del APK, la app y este README
└── Cargo.toml                   # Configuración optimizada de fitness_glass (v3.2.0)
