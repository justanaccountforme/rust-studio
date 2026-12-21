use crate::app::LogLevel;
use crate::App;
use eframe::egui;

pub fn render_build_deploy(ui: &mut egui::Ui, app: &mut App) {
    ui.group(|ui| {
        ui.label("Build / Deploy");
        let gradlew_exists = app
            .root
            .as_ref()
            .map(|r| r.join("gradlew.bat").is_file())
            .unwrap_or(false);
        let build_enabled = !app.is_command_running && gradlew_exists;
        if ui
            .add_enabled(
                build_enabled,
                egui::Button::new("Build (gradlew assembleDebug)"),
            )
            .clicked()
        {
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
            ui.label("gradlew.bat bulunamadı bu klasörde.");
        }

        ui.separator();
        match &app.adb_path {
            None => {
                ui.label("adb.exe bulunamadı (ANDROID_HOME).");
            }
            Some(_) => {
                if ui
                    .add_enabled(
                        !app.is_command_running,
                        egui::Button::new("Cihazları Yenile (adb devices)"),
                    )
                    .clicked()
                {
                    app.refresh_adb_devices();
                }
                ui.label(format!(
                    "Cihaz: {}",
                    app.selected_device.as_deref().unwrap_or("yok")
                ));
                for (serial, _model) in &app.adb_devices {
                    let selected = app.selected_device.as_ref() == Some(serial);
                    if ui
                        .add(egui::SelectableLabel::new(selected, serial.clone()))
                        .clicked()
                    {
                        app.selected_device = Some(serial.clone());
                    }
                }
            }
        }

        ui.separator();
        let apk_selected = app.selected_device.is_some()
            && (app.apk_path.is_some()
                || app.active_tab.is_some_and(|i| {
                    app.open_files
                        .get(i)
                        .is_some_and(|(p, _)| p.extension().is_some_and(|e| e == "apk"))
                }));
        let install_enabled =
            !app.is_command_running && app.selected_device.is_some() && apk_selected;
        if ui
            .add_enabled(
                install_enabled,
                egui::Button::new("APK Yükle (adb install)"),
            )
            .clicked()
        {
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
            ui.label(format!("Oto APK: {}", apk.display()));
        }

        ui.separator();
        ui.label("Logcat filtreleri:");
        ui.horizontal(|ui| {
            ui.label("Tag:");
            ui.text_edit_singleline(&mut app.logcat_filter);
        });
        ui.horizontal(|ui| {
            ui.label("Seviye:");
            egui::ComboBox::new("logcat_level", "")
                .selected_text(match app.logcat_level {
                    LogLevel::All => "Tümü",
                    LogLevel::Verbose => "Verbose",
                    LogLevel::Debug => "Debug",
                    LogLevel::Info => "Info",
                    LogLevel::Warn => "Warn",
                    LogLevel::Error => "Error",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.logcat_level, LogLevel::All, "Tümü");
                    ui.selectable_value(&mut app.logcat_level, LogLevel::Verbose, "Verbose");
                    ui.selectable_value(&mut app.logcat_level, LogLevel::Debug, "Debug");
                    ui.selectable_value(&mut app.logcat_level, LogLevel::Info, "Info");
                    ui.selectable_value(&mut app.logcat_level, LogLevel::Warn, "Warn");
                    ui.selectable_value(&mut app.logcat_level, LogLevel::Error, "Error");
                });
        });

        ui.separator();
        let logcat_enabled =
            !app.is_command_running && app.selected_device.is_some() && app.adb_path.is_some();
        if ui
            .add_enabled(logcat_enabled, egui::Button::new("Logcat Başlat"))
            .clicked()
        {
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
