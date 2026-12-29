<div align="center">

<img src="logo-readme.png" alt="Fitness Glass Logo" width="140" />

# Fitness Glass

**Entrenamiento personal de precisión en Android con estética Liquid Glass oscura.**

![Versión](https://img.shields.io/badge/versión-2.0.0-0d1117?style=for-the-badge&labelColor=161b22&color=94c0ec)
![Plataforma](https://img.shields.io/badge/Android-7.0%2B%20(ARM64)-0d1117?style=for-the-badge&labelColor=161b22&color=54b08c)
![Lenguaje](https://img.shields.io/badge/Rust-eframe%20%2F%20egui-0d1117?style=for-the-badge&labelColor=161b22&color=ce6a4c)
![Almacenamiento](https://img.shields.io/badge/Datos-100%25%20Local-0d1117?style=for-the-badge&labelColor=161b22&color=d4a056)

</div>

---

## Descripción

**Fitness Glass** es una aplicación nativa para Android desarrollada en **Rust** (`eframe` + `egui`) que combina un planificador de rutinas multiperfil, un cronógrafo de entrenamiento en vivo y una interfaz **Liquid Glass oscura** inspirada en vidrio ahumado y titanio cepillado.

Todo se ejecuta de forma local y sin conexión: sin cuentas en la nube, sin anuncios y con guardado automático instantáneo en el dispositivo.

---

## Características principales

- **Diseño Liquid Glass oscuro y fluido**
  - Dos modos de fondo sobrios: **Obsidiana** y **Titanio Oscuro**.
  - Cuatro acentos metálicos personalizables: **Titanio Hielo**, **Zafiro**, **Platino** y **Bronce**.
  - Cáusticas de luz en movimiento, biseles especulares, píldora deslizante en la barra de navegación, interruptores animados, reflejos diagonales y transiciones suaves entre pantallas.
  - Control de densidad del cristal ahumado y opción para activar o desactivar animaciones.

- **Gestión multiperfil**
  - Soporte para múltiples personas en el mismo teléfono, cada una con su propio nombre, objetivo (*Fuerza*, *Resistencia*, *Definición*, *Salud*), nivel (*Principiante*, *Intermedio*, *Avanzado*), ejercicios activos, agenda semanal e historial independiente.
  - Teclado táctil integrado para crear o renombrar perfiles y ejercicios.

- **Planificación semanal y plantillas**
  - Agenda interactiva de lunes a domingo con selección rápida de rutinas.
  - Cuatro plantillas preconfiguradas: *3 días Full Body*, *4 días Torso/Pierna*, *5 días PPL* y *6 días En casa*.

- **Catálogo de ejercicios editable**
  - Filtro por grupo muscular (*Pecho*, *Espalda*, *Piernas*, *Brazos*, *Core*, *Cardio*) y vista de solo activos.
  - Acordeón desplegable para ajustar **series**, **repeticiones o segundos** y **tiempo de descanso** por ejercicio.
  - Creación y eliminación de ejercicios personalizados.

- **Cronógrafo de entrenamiento en vivo**
  - Anillo de precisión con 60 divisiones, halo pulsante y presets rápidos (`30s`, `45s`, `60s`, `90s`, `120s`).
  - Modo **Rutina de hoy** o **Todos mis activos**.
  - Registro de series con auto-descanso configurable, barra de progreso de sesión e historial de las últimas 30 sesiones.

- **Ajustes adaptables a cualquier pantalla**
  - Calibración manual de **margen superior** (cámara / notch) y **margen inferior** (barra de gestos).
  - Ajuste de zona horaria (UTC) para fechas y día activo precisos.
  - Guardado atómico en almacenamiento interno (`fitnessglass_data.json`) con migración automática desde versiones anteriores.

---

## Instalación en Android

1. Ve a la sección **Releases** de este repositorio.
2. Abre la versión más reciente (**Latest**).
3. En **Assets**, descarga **`FitnessGlass.apk`**.
4. Ábrelo en tu teléfono Android y confirma la instalación. *(Si es la primera vez, permite instalar apps de fuentes desconocidas en tu navegador o gestor de archivos).*

> **Requisitos:** Android 7.0 (API 24) o superior con arquitectura `arm64-v8a` (`aarch64`).  
> **Nota:** La app se actualiza encima de versiones previas manteniendo tus perfiles y datos guardados (`com.evan.ejercicios`).

---

## Estructura del proyecto

```text
.
├── .github/workflows/
│   └── build.yml          # Compilación automática del APK y publicación en Releases
├── src/
│   ├── lib.rs             # Lógica principal, vistas, navegación y punto de entrada Android
│   ├── models.rs          # Estructuras de datos, perfiles, planes y sanitización
│   ├── data.rs            # Catálogo base de ejercicios y plantillas semanales
│   ├── storage.rs         # Persistencia local atómica y migración de datos previos
│   └── theme.rs           # Sistema visual Liquid Glass, paletas, iconos y cronógrafo
├── icon.png               # Ícono fuente (genera res/mipmap-*/ic_launcher.png al compilar)
└── Cargo.toml             # Dependencias y metadatos de Android (cargo-apk)
