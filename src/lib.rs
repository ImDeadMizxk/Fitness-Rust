mod data;
mod models;
mod state;
mod theme;
mod ui;

use eframe::egui::{self, Color32, Margin};
use state::{FitnessApp, Tab};
use theme::Palette;

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let app_for_loop = app.clone();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("Fitness Glass"),
        event_loop_builder: Some(Box::new(move |builder| {
            use winit::platform::android::EventLoopBuilderExtAndroid;
            builder.with_android_app(app_for_loop.clone());
        })),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Fitness Glass",
        options,
        Box::new(move |cc| Ok(Box::new(FitnessApp::new(cc, Some(app))))),
    );
}

impl eframe::App for FitnessApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.revisar_galeria_pendiente(ctx);
        self.tick_entreno(ctx);
        self.procesar_autoguardado(ctx);

        let pal = Palette::from_ajustes(&self.data.ajustes);
        theme::aplicar_estilo_global(ctx, &pal);

        let time = ctx.input(|i| i.time);
        let screen = ctx.screen_rect();
        theme::dibujar_fondo_solido(
            &ctx.layer_painter(egui::LayerId::background()),
            screen,
            time,
            &pal,
            self.data.ajustes.fondo_animado,
        );

        // Barra inferior flotante estilo Rustify
        egui::TopBottomPanel::bottom("dock_bottom_panel")
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
            .show_separator_line(false)
            .show(ctx, |ui| {
                self.render_dock(ui, &pal);
            });

        // Contenido principal desplazable
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                let m_top = self.data.ajustes.margen_superior + 10.0;
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::none()
                            .inner_margin(Margin {
                                left: 14.0,
                                right: 14.0,
                                top: m_top,
                                bottom: 18.0,
                            })
                            .show(ui, |ui| match self.tab {
                                Tab::Inicio => self.render_inicio(ui, ctx, &pal),
                                Tab::Dias => self.render_dias(ui, &pal),
                                Tab::Ejercicios => self.render_ejercicios(ui, &pal),
                                Tab::Entreno => self.render_entreno(ui, &pal, time),
                                Tab::Ajustes => self.render_ajustes(ui, ctx, &pal),
                            });
                    });
            });

        // Capas superiores: teclado opcional, recorte circular, confirmación reset, bienvenida y aviso
        self.render_teclado_virtual(ctx, &pal);
        self.render_modal_recorte(ctx, &pal);
        self.render_modal_reset(ctx, &pal);
        self.render_splash(ctx, &pal);
        self.render_toast(ctx, &pal);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.dirty {
            self.guardar_ahora_interno();
        }
    }
}
