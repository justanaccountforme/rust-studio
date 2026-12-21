mod app;
mod build_deploy;
mod editor;
mod fuzzy;
mod log;
mod settings;
mod syntax;

use crate::app::App;
use crate::settings::{load_settings, save_settings};
use eframe::egui;

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_command_output();

        if ctx.input(|i| i.key_pressed(egui::Key::P) && i.modifiers.ctrl) {
            self.show_fuzzy = true;
            self.fuzzy_query.clear();
            self.fuzzy_results.clear();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::O) && i.modifiers.ctrl) {
            if let Some(rfd) = rfd::FileDialog::new().pick_folder() {
                self.set_root(rfd);
            }
        }

        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                if ui.button("Klasör Aç (Ctrl+O)").clicked() {
                    if let Some(rfd) = rfd::FileDialog::new().pick_folder() {
                        self.set_root(rfd);
                    }
                }
                ui.label("Ctrl+P: hızlı dosya aç  |  Ctrl+S: kaydet  |  Çift tık: dış editörde aç");
            });
        });

        egui::SidePanel::left("tree")
            .default_width(260.0)
            .show(ctx, |ui| {
                app::App::render_tree(ui, self);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.root.is_none() {
                render_welcome(ui, self);
            } else {
                editor::render_editor(ui, self);
            }
        });

        egui::TopBottomPanel::bottom("log")
            .default_height(160.0)
            .show(ctx, |ui| {
                log::render_log(ui, self);
            });

        fuzzy::render_fuzzy(ctx, self);

        egui::Window::new("🔧 Build / Deploy")
            .default_pos([270.0, 40.0])
            .default_size([300.0, 500.0])
            .show(ctx, |ui| {
                build_deploy::render_build_deploy(ui, self);
            });

        // Pencere boyutunu hatırla
        let rect = ctx.screen_rect();
        let size = rect.size();
        if (self.window_width - size.x).abs() > 1.0 || (self.window_height - size.y).abs() > 1.0 {
            self.window_width = size.x;
            self.window_height = size.y;
            let mut settings = crate::settings::load_settings();
            settings.window_width = size.x;
            settings.window_height = size.y;
            save_settings(&settings);
        }
    }
}

fn render_welcome(ui: &mut egui::Ui, app: &mut App) {
    ui.heading("Rusty Studio");
    ui.label("Hızlı, hafif Android geliştirme kabuğu.");
    ui.separator();

    egui::Grid::new("welcome_grid")
        .num_columns(2)
        .spacing([20.0, 10.0])
        .show(ui, |ui| {
            ui.label("Klasör aç:");
            if ui.button("Klasör Seç (Ctrl+O)").clicked() {
                if let Some(rfd) = rfd::FileDialog::new().pick_folder() {
                    app.set_root(rfd);
                }
            }
            ui.end_row();

            ui.label("Hızlı dosya aç:");
            if ui.button("Hızlı Aç (Ctrl+P)").clicked() {
                app.show_fuzzy = true;
            }
            ui.end_row();

            ui.label("Yapım aşaması:");
            ui.label("P0-P3 tamamlandı · P4 paketleme");
            ui.end_row();
        });

    ui.separator();
    ui.label("Özellikler:");
    ui.label("• Dosya gezgini + fuzzy arama (Ctrl+P)");
    ui.label("• İç editör: aç / kaydet / sekmeler (Ctrl+S)");
    ui.label("• gradlew assembleDebug build");
    ui.label("• adb cihazları, APK kurulumu, logcat");
    ui.label("• Çift tık: dış editörde aç");
}

fn main() -> eframe::Result {
    let settings = load_settings();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([settings.window_width, settings.window_height])
            .with_title("Rusty Studio"),
        ..Default::default()
    };
    eframe::run_native(
        "rust-studio",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            cc.egui_ctx.style_mut(|style| {
                style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(38, 38, 45);
                style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(63, 118, 210);
                style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(45, 45, 52);
                style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(55, 55, 62);
                style.visuals.window_fill = egui::Color32::from_rgb(30, 30, 36);
                style.visuals.panel_fill = egui::Color32::from_rgb(34, 34, 40);
                style.spacing.icon_width = 18.0;
                style.spacing.button_padding = egui::vec2(12.0, 10.0);
                style.spacing.item_spacing = egui::vec2(10.0, 8.0);
                style.spacing.menu_margin = egui::Margin::symmetric(10.0, 8.0);
                style
                    .text_styles
                    .get_mut(&egui::TextStyle::Heading)
                    .unwrap()
                    .size = 20.0;
                style
                    .text_styles
                    .get_mut(&egui::TextStyle::Body)
                    .unwrap()
                    .size = 14.0;
                style
                    .text_styles
                    .get_mut(&egui::TextStyle::Monospace)
                    .unwrap()
                    .size = 13.0;
            });
            Ok(Box::<App>::default())
        }),
    )
}
