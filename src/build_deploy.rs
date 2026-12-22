use crate::app::LogLevel;
use crate::App;
use eframe::egui;

pub fn render_build_deploy(ui: &mut egui::Ui, app: &mut App) {
    ui.vertical(|ui| {
        ui.add_space(8.0);

        // Build section
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("🔨  Build")
                    .font(egui::FontId::new(13.0, egui::FontFamily::Proportional))
                    .color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6))
                    .strong(),
            );
        });
        ui.add_space(4.0);

        let gradlew_exists = app
            .root
            .as_ref()
            .map(|r| r.join("gradlew.bat").is_file())
            .unwrap_or(false);

        let build_enabled = !app.is_command_running && gradlew_exists;
        let build_btn = egui::Button::new(
            egui::RichText::new("▶  Assemble Debug")
                .font(egui::FontId::new(12.0, egui::FontFamily::Proportional)),
        )
        .fill(egui::Color32::from_rgb(0x3A, 0x7A, 0xC2));

        if ui.add_enabled(build_enabled, build_btn).clicked() {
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

        if !gradlew_exists {
            ui.label(
                egui::RichText::new("⚠ gradlew.bat bulunamadı")
                    .color(egui::Color32::from_rgb(0xFF, 0xBB, 0x33)),
            );
        }

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        // Device section
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("📱  Devices")
                    .font(egui::FontId::new(13.0, egui::FontFamily::Proportional))
                    .color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6))
                    .strong(),
            );
        });
        ui.add_space(4.0);

        match &app.adb_path {
            None => {
                ui.label(
                    egui::RichText::new("⚠ adb.exe bulunamadı (ANDROID_HOME)")
                        .color(egui::Color32::from_rgb(0xF4, 0x47, 0x47)),
                );
            }
            Some(_) => {
                ui.horizontal(|ui| {
                    let refresh_btn = egui::Button::new(
                        egui::RichText::new("↻  Yenile")
                            .font(egui::FontId::new(11.0, egui::FontFamily::Proportional)),
                    )
                    .fill(egui::Color32::from_rgb(0x3C, 0x3C, 0x3C));
                    if ui
                        .add_enabled(!app.is_command_running, refresh_btn)
                        .clicked()
                    {
                        app.refresh_adb_devices();
                    }
                });

                ui.add_space(4.0);

                ui.label(
                    egui::RichText::new(format!(
                        "Aktif: {}",
                        app.selected_device.as_deref().unwrap_or("Seçilmedi")
                    ))
                    .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                    .color(egui::Color32::from_rgb(0x6A, 0x87, 0x59)),
                );

                ui.add_space(4.0);

                egui::ScrollArea::vertical()
                    .max_height(150.0)
                    .show(ui, |ui| {
                        for (serial, _model) in &app.adb_devices {
                            let selected = app.selected_device.as_ref() == Some(serial);
                            let label = egui::RichText::new(serial.clone())
                                .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                                .color(if selected {
                                    egui::Color32::from_rgb(0x6A, 0x87, 0x59)
                                } else {
                                    egui::Color32::from_rgb(0xA9, 0xB7, 0xC6)
                                });
                            if ui.selectable_label(selected, label).clicked() {
                                app.selected_device = Some(serial.clone());
                            }
                        }
                    });
            }
        }

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        // Deploy section
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("📦  Deploy")
                    .font(egui::FontId::new(13.0, egui::FontFamily::Proportional))
                    .color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6))
                    .strong(),
            );
        });
        ui.add_space(4.0);

        let apk_selected = app.selected_device.is_some()
            && (app.apk_path.is_some()
                || app.active_tab.is_some_and(|i| {
                    app.open_files
                        .get(i)
                        .is_some_and(|(p, _)| p.extension().is_some_and(|e| e == "apk"))
                }));

        let install_enabled =
            !app.is_command_running && app.selected_device.is_some() && apk_selected;
        let install_btn = egui::Button::new(
            egui::RichText::new("📥  Install APK")
                .font(egui::FontId::new(12.0, egui::FontFamily::Proportional)),
        )
        .fill(egui::Color32::from_rgb(0x6A, 0x87, 0x59));

        if ui.add_enabled(install_enabled, install_btn).clicked() {
            let apk = app.apk_path.clone().or_else(|| {
                app.active_tab
                    .and_then(|i| app.open_files.get(i).map(|(p, _)| p.clone()))
            });
            if let Some(apk) = apk {
                if let Some(adb) = &app.adb_path {
                    if let Some(device) = &app.selected_device {
                        app.run_streaming(
                            adb.to_string_lossy().to_string(),
                            vec![
                                "-s".to_string(),
                                device.clone(),
                                "install".to_string(),
                                "-r".to_string(),
                                apk.to_string_lossy().to_string(),
                            ],
                            app.root.clone().unwrap_or_default(),
                            "adb-install".to_string(),
                        );
                    }
                }
            }
        }

        if let Some(apk) = &app.apk_path {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(format!("APK: {}", apk.display()))
                    .font(egui::FontId::new(10.0, egui::FontFamily::Monospace))
                    .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
            );
        }

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        // Logcat section
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("📋  Logcat")
                    .font(egui::FontId::new(13.0, egui::FontFamily::Proportional))
                    .color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6))
                    .strong(),
            );
        });
        ui.add_space(8.0);

        // Filters
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Tag:")
                    .font(egui::FontId::new(11.0, egui::FontFamily::Proportional))
                    .color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6)),
            );
            ui.add(
                egui::TextEdit::singleline(&mut app.logcat_filter)
                    .font(egui::FontId::new(11.0, egui::FontFamily::Proportional))
                    .hint_text("Tag filtresi (örn: MyApp)")
                    .desired_width(200.0),
            );
        });

        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Seviye:")
                    .font(egui::FontId::new(11.0, egui::FontFamily::Proportional))
                    .color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6)),
            );
            egui::ComboBox::new("logcat_level", "")
                .selected_text(match app.logcat_level {
                    LogLevel::All => "📋 Tümü",
                    LogLevel::Verbose => "🔤 Verbose",
                    LogLevel::Debug => "🐛 Debug",
                    LogLevel::Info => "ℹ  Info",
                    LogLevel::Warn => "⚠  Warn",
                    LogLevel::Error => "❌ Error",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.logcat_level, LogLevel::All, "📋 Tümü");
                    ui.selectable_value(&mut app.logcat_level, LogLevel::Verbose, "🔤 Verbose");
                    ui.selectable_value(&mut app.logcat_level, LogLevel::Debug, "🐛 Debug");
                    ui.selectable_value(&mut app.logcat_level, LogLevel::Info, "ℹ  Info");
                    ui.selectable_value(&mut app.logcat_level, LogLevel::Warn, "⚠  Warn");
                    ui.selectable_value(&mut app.logcat_level, LogLevel::Error, "❌ Error");
                });
        });

        ui.add_space(8.0);

        let logcat_enabled =
            !app.is_command_running && app.selected_device.is_some() && app.adb_path.is_some();
        let logcat_btn = egui::Button::new(
            egui::RichText::new("▶  Logcat Başlat")
                .font(egui::FontId::new(12.0, egui::FontFamily::Proportional)),
        )
        .fill(egui::Color32::from_rgb(0xBB, 0x64, 0xBB));

        if ui.add_enabled(logcat_enabled, logcat_btn).clicked() {
            if let Some(adb) = &app.adb_path {
                if let Some(device) = &app.selected_device {
                    let mut args = vec!["-s".to_string(), device.clone(), "logcat".to_string()];
                    if !app.logcat_filter.is_empty() {
                        args.push(app.logcat_filter.clone());
                    }
                    app.run_streaming(
                        adb.to_string_lossy().to_string(),
                        args,
                        app.root.clone().unwrap_or_default(),
                        "logcat".to_string(),
                    );
                }
            }
        }
    });
}
