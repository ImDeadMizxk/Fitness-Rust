use eframe::egui;
use std::time::{Duration, Instant};

const EJERCICIOS: [&str; 4] = ["Flexiones", "Sentadillas", "Plancha", "Burpees"];

struct EjerciciosApp {
    ejercicio_idx: usize,
    series: u32,
    duracion_secs: u64,
    restante: Duration,
    corriendo: bool,
    ultimo_tick: Option<Instant>,
}

impl Default for EjerciciosApp {
    fn default() -> Self {
        Self {
            ejercicio_idx: 0,
            series: 0,
            duracion_secs: 45,
            restante: Duration::from_secs(45),
            corriendo: false,
            ultimo_tick: None,
        }
    }
}

impl EjerciciosApp {
    fn fijar_tiempo(&mut self, secs: u64) {
        self.duracion_secs = secs;
        self.restante = Duration::from_secs(secs);
        self.corriendo = false;
        self.ultimo_tick = None;
    }

    fn actualizar_reloj(&mut self) {
        if self.corriendo {
            let ahora = Instant::now();
            if let Some(prev) = self.ultimo_tick {
                let delta = ahora.saturating_duration_since(prev);
                self.restante = self.restante.saturating_sub(delta);
                if self.restante.is_zero() {
                    self.corriendo = false;
                    self.series += 1;
                }
            }
            self.ultimo_tick = Some(ahora);
        } else {
            self.ultimo_tick = None;
        }
    }
}

impl eframe::App for EjerciciosApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.actualizar_reloj();

        if self.corriendo {
            ctx.request_repaint_after(Duration::from_millis(100));
        }

        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(18, 20, 26);
        ctx.set_visuals(visuals);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(28.0);
                ui.heading(
                    egui::RichText::new("Ejercicios Rust")
                        .size(28.0)
                        .strong()
                        .color(egui::Color32::from_rgb(120, 210, 255)),
                );

                ui.add_space(20.0);

                // Selector de ejercicios
                ui.horizontal_wrapped(|ui| {
                    for (i, nombre) in EJERCICIOS.iter().enumerate() {
                        let seleccionado = i == self.ejercicio_idx;
                        let btn = egui::Button::new(
                            egui::RichText::new(*nombre).size(18.0).color(if seleccionado {
                                egui::Color32::BLACK
                            } else {
                                egui::Color32::WHITE
                            }),
                        )
                        .fill(if seleccionado {
                            egui::Color32::from_rgb(100, 220, 160)
                        } else {
                            egui::Color32::from_rgb(40, 44, 56)
                        })
                        .min_size(egui::vec2(140.0, 44.0));

                        if ui.add(btn).clicked() {
                            self.ejercicio_idx = i;
                        }
                    }
                });

                ui.add_space(28.0);

                // Ejercicio actual y temporizador grande
                ui.label(
                    egui::RichText::new(EJERCICIOS[self.ejercicio_idx])
                        .size(24.0)
                        .color(egui::Color32::LIGHT_GRAY),
                );

                let total_segs = self.restante.as_secs();
                let mins = total_segs / 60;
                let segs = total_segs % 60;
                let color_reloj = if total_segs == 0 {
                    egui::Color32::from_rgb(100, 240, 140)
                } else {
                    egui::Color32::WHITE
                };

                ui.label(
                    egui::RichText::new(format!("{mins:02}:{segs:02}"))
                        .size(84.0)
                        .strong()
                        .color(color_reloj),
                );

                ui.add_space(16.0);

                // Presets de tiempo
                ui.horizontal(|ui| {
                    for secs in [30_u64, 45, 60] {
                        let btn = egui::Button::new(egui::RichText::new(format!("{secs}s")).size(18.0))
                            .min_size(egui::vec2(88.0, 42.0));
                        if ui.add(btn).clicked() {
                            self.fijar_tiempo(secs);
                        }
                    }
                });

                ui.add_space(20.0);

                // Controles principales
                ui.horizontal(|ui| {
                    let texto_btn = if self.corriendo { "Pausar" } else { "Iniciar" };
                    let color_btn = if self.corriendo {
                        egui::Color32::from_rgb(235, 160, 60)
                    } else {
                        egui::Color32::from_rgb(60, 180, 110)
                    };

                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(texto_btn)
                                    .size(22.0)
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(color_btn)
                            .min_size(egui::vec2(140.0, 56.0)),
                        )
                        .clicked()
                    {
                        if self.restante.is_zero() {
                            self.restante = Duration::from_secs(self.duracion_secs);
                        }
                        self.corriendo = !self.corriendo;
                        self.ultimo_tick = if self.corriendo {
                            Some(Instant::now())
                        } else {
                            None
                        };
                    }

                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new("Reiniciar").size(20.0))
                                .min_size(egui::vec2(120.0, 56.0)),
                        )
                        .clicked()
                    {
                        self.fijar_tiempo(self.duracion_secs);
                    }
                });

                ui.add_space(36.0);

                // Contador de series
                ui.label(
                    egui::RichText::new(format!("Series completadas: {}", self.series))
                        .size(22.0)
                        .strong(),
                );
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new("+1 Serie").size(18.0))
                                .min_size(egui::vec2(120.0, 44.0)),
                        )
                        .clicked()
                    {
                        self.series += 1;
                    }

                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new("Poner en 0").size(18.0))
                                .min_size(egui::vec2(120.0, 44.0)),
                        )
                        .clicked()
                    {
                        self.series = 0;
                    }
                });
            });
        });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: eframe::winit::platform::android::activity::AndroidApp) {
    use eframe::winit::platform::android::EventLoopBuilderExtAndroid;

    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };

    let _ = eframe::run_native(
        "Ejercicios Rust",
        options,
        Box::new(|_cc| Ok(Box::new(EjerciciosApp::default()))),
    );
}
