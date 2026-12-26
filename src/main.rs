#![windows_subsystem = "windows"]

mod app;
mod build_deploy;
mod editor;
mod fuzzy;
mod git_panel;
mod log;
mod settings;
mod syntax;
mod terminal;

use crate::app::App;
use crate::settings::{load_settings, save_settings};
use eframe::egui;

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_command_output();
        self.poll_terminal_output();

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
        if ctx.input(|i| i.key_pressed(egui::Key::T) && i.modifiers.ctrl) {
            self.show_terminal = !self.show_terminal;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::G) && i.modifiers.ctrl) {
            self.show_git = !self.show_git;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::B) && i.modifiers.ctrl) {
            self.show_build_deploy = !self.show_build_deploy;
        }

        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                if ui.button("📁  Klasör Aç (Ctrl+O)").clicked() {
                    if let Some(rfd) = rfd::FileDialog::new().pick_folder() {
                        self.set_root(rfd);
                    }
                }
                ui.separator();
                if ui.button("🔍  Hızlı Aç (Ctrl+P)").clicked() {
                    self.show_fuzzy = true;
                    self.fuzzy_query.clear();
                    self.fuzzy_results.clear();
                }
                ui.separator();
                if ui.button("🔨  Build/Deploy (Ctrl+B)").clicked() {
                    self.show_build_deploy = !self.show_build_deploy;
                }
                if ui.button("🖥  Terminal (Ctrl+T)").clicked() {
                    self.show_terminal = !self.show_terminal;
                }
                if ui.button("🔀  Git (Ctrl+G)").clicked() {
                    self.show_git = !self.show_git;
                }
                ui.separator();
                ui.label("Ctrl+S: Kaydet  |  Çift tık: Dış editörde aç  |  F1: Yardım");
            });
        });

        egui::SidePanel::left("project_view")
            .default_width(280.0)
            .resizable(true)
            .show(ctx, |ui| {
                app::App::render_tree(ui, self);
            });

        // Right side panels - Build/Deploy, Terminal, Git
        let right_panel_width = 340.0;

        if self.show_build_deploy {
            egui::SidePanel::right("build_deploy_panel")
                .default_width(right_panel_width)
                .resizable(true)
                .show(ctx, |ui| {
                    build_deploy::render_build_deploy(ui, self);
                });
        }

        if self.show_terminal {
            egui::SidePanel::right("terminal_panel")
                .default_width(right_panel_width)
                .resizable(true)
                .show(ctx, |ui| {
                    terminal::render_terminal(ui, self);
                });
        }

        if self.show_git {
            egui::SidePanel::right("git_panel")
                .default_width(right_panel_width)
                .resizable(true)
                .show(ctx, |ui| {
                    git_panel::render_git(ui, self);
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.root.is_none() {
                render_welcome(ui, self);
            } else {
                editor::render_editor(ui, self);
            }
        });

        egui::TopBottomPanel::bottom("logcat_panel")
            .default_height(200.0)
            .resizable(true)
            .show(ctx, |ui| {
                log::render_log(ui, self);
            });

        fuzzy::render_fuzzy(ctx, self);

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
    ui.vertical_centered(|ui| {
        ui.add_space(60.0);

        // Logo
        ui.horizontal(|ui| {
            let logo = egui::RichText::new("RS")
                .font(egui::FontId::new(48.0, egui::FontFamily::Monospace))
                .color(egui::Color32::from_rgb(0x22, 0xC5, 0x5E))
                .strong();
            ui.label(logo);

            let title = egui::RichText::new("Rusty Studio")
                .font(egui::FontId::new(36.0, egui::FontFamily::Proportional))
                .color(egui::Color32::from_rgb(0xF8, 0xFA, 0xFC))
                .strong();
            ui.label(title);
        });

        ui.add_space(8.0);

        let subtitle = egui::RichText::new("Android Development Shell")
            .font(egui::FontId::new(16.0, egui::FontFamily::Proportional))
            .color(egui::Color32::from_rgb(0x94, 0xA3, 0xB8));
        ui.label(subtitle);

        ui.add_space(8.0);

        let desc = egui::RichText::new("Fast, lightweight Android development shell built in Rust")
            .font(egui::FontId::new(14.0, egui::FontFamily::Proportional))
            .color(egui::Color32::from_rgb(0x64, 0x74, 0x8B));
        ui.label(desc);

        ui.add_space(32.0);

        // Quick actions
        egui::Grid::new("welcome_grid")
            .num_columns(2)
            .spacing([20.0, 16.0])
            .show(ui, |ui| {
                ui.label(egui::RichText::new("📁  Klasör Aç:")
                    .color(egui::Color32::from_rgb(0xE2, 0xE8, 0xF0))
                    .strong());
                if ui.button("Klasör Seç (Ctrl+O)").clicked() {
                    if let Some(rfd) = rfd::FileDialog::new().pick_folder() {
                        app.set_root(rfd);
                    }
                }
                ui.end_row();

                ui.label(egui::RichText::new("🔍  Hızlı Dosya Aç:")
                    .color(egui::Color32::from_rgb(0xE2, 0xE8, 0xF0))
                    .strong());
                if ui.button("Hızlı Aç (Ctrl+P)").clicked() {
                    app.show_fuzzy = true;
                }
                ui.end_row();

                ui.label(egui::RichText::new("🔨  Build:")
                    .color(egui::Color32::from_rgb(0xE2, 0xE8, 0xF0))
                    .strong());
                if ui.button("Gradle Build (Ctrl+B)").clicked() {
                    if let Some(root) = &app.root {
                        app.run_streaming(
                            "cmd".to_string(),
                            vec![
                                "/c".to_string(),
                                "gradlew.bat".to_string(),
                                "assembleDebug".to_string(),
                            ],
                            root.clone(),
                            "gradle".to_string(),
                        );
                    }
                }
                ui.end_row();

                ui.label(egui::RichText::new("📱  Deploy:")
                    .color(egui::Color32::from_rgb(0xE2, 0xE8, 0xF0))
                    .strong());
                if ui.button("Cihazları Yenile").clicked() {
                    app.refresh_adb_devices();
                }
                ui.end_row();

                ui.label(egui::RichText::new("🖥  Terminal:")
                    .color(egui::Color32::from_rgb(0xE2, 0xE8, 0xF0))
                    .strong());
                if ui.button("Terminal Aç (Ctrl+T)").clicked() {
                    app.show_terminal = true;
                }
                ui.end_row();

                ui.label(egui::RichText::new("🔀  Git:")
                    .color(egui::Color32::from_rgb(0xE2, 0xE8, 0xF0))
                    .strong());
                if ui.button("Git Panel (Ctrl+G)").clicked() {
                    app.show_git = true;
                }
                ui.end_row();
            });

        ui.add_space(32.0);

        ui.separator();
        ui.add_space(8.0);

        ui.label(egui::RichText::new("Kısayollar:")
            .color(egui::Color32::from_rgb(0x94, 0xA3, 0xB8))
            .strong());
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Ctrl+O  Klasör aç    |    Ctrl+P  Hızlı dosya aç    |    Ctrl+S  Kaydet    |    Ctrl+B  Build").color(egui::Color32::from_rgb(0x64, 0x74, 0x8B)).font(egui::FontId::new(12.0, egui::FontFamily::Monospace)));
        ui.label(egui::RichText::new("Ctrl+T  Terminal    |    Ctrl+G  Git    |    F1  Yardım").color(egui::Color32::from_rgb(0x64, 0x74, 0x8B)).font(egui::FontId::new(12.0, egui::FontFamily::Monospace)));
    });
}

fn main() -> eframe::Result {
    let settings = load_settings();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([settings.window_width, settings.window_height])
            .with_min_inner_size([1000.0, 700.0])
            .with_title("Rusty Studio"),
        ..Default::default()
    };
    eframe::run_native(
        "rust-studio",
        options,
        Box::new(|cc| {
            setup_darcula_theme(cc);
            Ok(Box::<App>::default())
        }),
    )
}

fn setup_darcula_theme(cc: &eframe::CreationContext<'_>) {
    let ctx = &cc.egui_ctx;
    ctx.set_visuals(egui::Visuals::dark());

    ctx.style_mut(|style| {
        // Android Studio Darcula Color Palette
        // Background colors
        style.visuals.window_fill = egui::Color32::from_rgb(0x1F, 0x1F, 0x1F); // Main background #1F1F1F
        style.visuals.panel_fill = egui::Color32::from_rgb(0x2B, 0x2B, 0x2B); // Panel background #2B2B2B

        // Widget colors
        style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(0x2B, 0x2B, 0x2B); // #2B2B2B
        style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(0x3C, 0x3C, 0x3C); // #3C3C3C
        style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0x4A, 0x4A, 0x4A); // #4A4A4A
        style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0x3A, 0x7A, 0xC2); // #3A7AC2 - Darcula blue

        // Text colors
        style.visuals.widgets.noninteractive.fg_stroke =
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0xA9, 0xB7, 0xC6)); // #A9B7C6
        style.visuals.widgets.inactive.fg_stroke =
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0xA9, 0xB7, 0xC6));
        style.visuals.widgets.hovered.fg_stroke =
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0xFF, 0xFF, 0xFF));
        style.visuals.widgets.active.fg_stroke =
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0xFF, 0xFF, 0xFF));

        // Selection
        style.visuals.selection.bg_fill = egui::Color32::from_rgb(0x3A, 0x7A, 0xC2); // Darcula blue selection
        style.visuals.selection.stroke =
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0x3A, 0x7A, 0xC2));

        // Hyperlink
        style.visuals.hyperlink_color = egui::Color32::from_rgb(0x6A, 0xAB, 0xE6); // Darcula link blue

        // Window stroke
        style.visuals.window_stroke =
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0x3C, 0x3C, 0x3C));

        // Resize corner
        style.visuals.resize_corner_size = 12.0;

        // Spacing - Darcula uses compact spacing
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        style.spacing.menu_margin = egui::Margin::symmetric(8.0, 6.0);
        style.spacing.indent = 20.0;
        style.spacing.icon_width = 16.0;
        style.spacing.icon_spacing = 6.0;
        style.spacing.menu_margin = egui::Margin::symmetric(8.0, 6.0);
        style.spacing.combo_width = 200.0;
        style.spacing.text_edit_width = 280.0;
        style.spacing.slider_width = 200.0;

        // Rounding - Slightly rounded like Darcula
        style.visuals.widgets.noninteractive.rounding = egui::Rounding::same(4.0);
        style.visuals.widgets.inactive.rounding = egui::Rounding::same(4.0);
        style.visuals.widgets.hovered.rounding = egui::Rounding::same(4.0);
        style.visuals.widgets.active.rounding = egui::Rounding::same(4.0);
        style.visuals.widgets.noninteractive.expansion = 0.0;
        style.visuals.widgets.inactive.expansion = 0.0;
        style.visuals.widgets.hovered.expansion = 0.0;
        style.visuals.widgets.active.expansion = 0.0;

        // Typography - JetBrains Mono for code, clean sans for UI
        style.text_styles.insert(
            egui::TextStyle::Heading,
            egui::FontId::new(20.0, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::new(13.0, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Monospace,
            egui::FontId::new(12.0, egui::FontFamily::Monospace),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::new(12.0, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            egui::FontId::new(11.0, egui::FontFamily::Proportional),
        );

        // Interaction
        style.interaction.selectable_labels = true;
        style.interaction.tooltip_delay = 0.5;

        // Visuals
        style.visuals.extreme_bg_color = egui::Color32::from_rgb(0x1F, 0x1F, 0x1F);
        style.visuals.faint_bg_color = egui::Color32::from_rgb(0x2B, 0x2B, 0x2B);
        style.visuals.code_bg_color = egui::Color32::from_rgb(0x1F, 0x1F, 0x1F);
        style.visuals.warn_fg_color = egui::Color32::from_rgb(0xFF, 0xBB, 0x33);
        style.visuals.error_fg_color = egui::Color32::from_rgb(0xF4, 0x47, 0x47);

        // Clip rect
        style.visuals.clip_rect_margin = 4.0;
    });

    // Set default fonts to use system fonts that support JetBrains Mono-like rendering
    ctx.style_mut(|style| {
        style
            .text_styles
            .get_mut(&egui::TextStyle::Monospace)
            .unwrap()
            .family = egui::FontFamily::Monospace;
        style
            .text_styles
            .get_mut(&egui::TextStyle::Body)
            .unwrap()
            .family = egui::FontFamily::Proportional;
    });
}
