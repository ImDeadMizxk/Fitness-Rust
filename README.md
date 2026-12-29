<div align="center">

<img src="icon.png" alt="Fitness Glass Logo" width="136" />

# Fitness Glass

**Entrenamiento personal de precisión en Android con estética Liquid Glass y tipografía Roboto.**

![Versión](https://img.shields.io/badge/versión-3.0.0-0d1117?style=for-the-badge&labelColor=161b22&color=8ac2f2)
![Plataforma](https://img.shields.io/badge/Android-7.0%2B%20(ARM64)-0d1117?style=for-the-badge&labelColor=161b22&color=50bc92)
![Lenguaje](https://img.shields.io/badge/Rust-eframe%20%2F%20egui-0d1117?style=for-the-badge&labelColor=161b22&color=ce6a4c)
![Fuente](https://img.shields.io/badge/Tipografía-Roboto-0d1117?style=for-the-badge&labelColor=161b22&color=a886f8)

</div>

---

## Novedades v3.0

- **Identidad real al instalar:** empaquetado optimizado como **`Fitness Glass`** (`label = "Fitness Glass"`, ícono adaptativo desde `icon.png` sin bordes blancos y logo integrado en la app).
- **Tipografía Roboto profesional:** pesos *Regular*, *Medium* y *Bold* incrustados en el binario, con selector de tamaño (*Pequeña*, *Normal*, *Grande* y ajuste fino del 88% al 122%).
- **8 temas Liquid Glass y 7 colores de acento:**
  - *Oscuros:* **Obsidiana**, **Negro OLED**, **Grafito**, **Medianoche**, **Bosque** y **Amatista**.
  - *Claros:* **Blanco Cristal** y **Arena Perla**.
  - *Acentos:* **Hielo**, **Zafiro**, **Platino**, **Prisma**, **Esmeralda**, **Ámbar** y **Rubí**.
- **Optimización Android:** compilación `release` (`opt-level = 3`, `lto = "thin"`, `strip`), caché de estilo global, refresco adaptativo por batería y opción para pausar el fondo animado.
- **Guardado con respaldo automático:** persistencia atómica local (`fitnessglass_data.json` + `.bak`) y migración automática desde versiones previas.

---

## Instalación en Android

1. Ve a **Releases** y abre la versión **Latest** (`v3.0.x`).
2. En **Assets**, descarga **`FitnessGlass.apk`**.
3. Instala el APK (se actualiza encima manteniendo tus perfiles y datos).

---

## Estructura

```text
.
├── .github/workflows/build.yml  # Descarga Roboto, genera íconos adaptativos y compila APK release
├── src/
│   ├── lib.rs                   # Interfaz, navegación dock, cronógrafo y punto de entrada Android
│   ├── models.rs                # 8 temas, 7 acentos, perfiles, agenda y sanitización
│   ├── data.rs                  # Catálogo base y plantillas semanales
│   ├── storage.rs               # Persistencia atómica local con respaldo .bak
│   └── theme.rs                 # Roboto, textura del logo, paletas y componentes Liquid Glass
├── icon.png                     # Ícono fuente del APK, la app y este README
└── Cargo.toml                   # Configuración optimizada de fitness_glass (v3.0.0)
