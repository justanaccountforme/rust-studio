use crate::syntax;
use eframe::egui;

pub fn render_editor(ui: &mut egui::Ui, app: &mut super::App) {
    // Editor header with tabs
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        let mut close_tab: Option<usize> = None;
        for i in 0..app.open_files.len() {
            let (path, _) = &app.open_files[i];
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let active = app.active_tab == Some(i);

            let res = ui.selectable_label(active, name.as_ref());
            if res.clicked() {
                app.active_tab = Some(i);
                app.edit_mode = false;
            }
            if active {
                // Close button on active tab
                if ui
                    .button("✕")
                    .on_hover_text("Sekmeyi kapat (Ctrl+W)")
                    .clicked()
                {
                    close_tab = Some(i);
                }
            }
        }
        if let Some(i) = close_tab {
            app.close_tab(i);
        }

        // New file button
        ui.add_space(8.0);
        if ui
            .button("+")
            .on_hover_text("Yeni dosya (Ctrl+N)")
            .clicked()
        {
            // Could implement new file creation here
        }
    });

    ui.separator();

    // Get active tab info first to avoid borrow issues
    let active_info = app.active_tab.map(|idx| {
        let (path, content) = &app.open_files[idx];
        (path.clone(), content.clone(), idx)
    });

    match active_info {
        Some((path, mut content, idx)) => {
            // File path header
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                let path_text = egui::RichText::new(path.display().to_string())
                    .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                    .color(egui::Color32::from_rgb(0x80, 0x80, 0x80));
                ui.label(path_text);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Line/Column indicator
                    let line_col = format!(
                        "Ln {}, Col {}",
                        content.lines().count(),
                        content.lines().last().map(|l| l.len()).unwrap_or(0) + 1
                    );
                    ui.label(
                        egui::RichText::new(line_col)
                            .font(egui::FontId::new(10.0, egui::FontFamily::Monospace))
                            .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
                    );

                    ui.add_space(8.0);

                    if app.edit_mode {
                        if ui
                            .button("👁  Görünüm")
                            .on_hover_text("Görünüm moduna geç (Esc)")
                            .clicked()
                        {
                            app.edit_mode = false;
                        }
                        if ui.button("💾  Kaydet (Ctrl+S)").clicked() {
                            app.save_active_file();
                        }
                    } else {
                        if ui
                            .button("✏  Düzenle")
                            .on_hover_text("Düzenleme moduna geç (Enter)")
                            .clicked()
                        {
                            app.edit_mode = true;
                        }
                    }
                });
            });

            ui.separator();

            if app.edit_mode {
                // Edit mode - TextEdit with Darcula-like styling
                let text_edit = egui::TextEdit::multiline(&mut content)
                    .font(egui::FontId::new(13.0, egui::FontFamily::Monospace))
                    .desired_width(f32::INFINITY)
                    .desired_rows(30)
                    .frame(true)
                    .interactive(true)
                    .hint_text("Kod yazın...");

                let response = ui.add(text_edit);

                if response.changed() {
                    // Update the actual content in app.open_files
                    app.open_files[idx].1 = content.clone();
                }

                // Shortcuts
                ui.input(|i| {
                    if i.key_pressed(egui::Key::S) && i.modifiers.ctrl {
                        app.save_active_file();
                    }
                    if i.key_pressed(egui::Key::Escape) {
                        app.edit_mode = false;
                    }
                    if i.key_pressed(egui::Key::Enter) && !i.modifiers.ctrl && !i.modifiers.shift {
                        // Enter in view mode -> edit mode
                        if !app.edit_mode {
                            app.edit_mode = true;
                        }
                    }
                });
            } else {
                // View mode - Syntax highlighted
                syntax::ui_highlighted(ui, &path, &content);

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("✏  Düzenle (Enter)").clicked() {
                        app.edit_mode = true;
                    }
                    if ui.button("📋  Kopyala").clicked() {
                        ui.output_mut(|o| o.copied_text = content.clone());
                    }
                    ui.label(
                        egui::RichText::new("Salt okunur — Enter ile düzenle")
                            .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                            .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
                    );
                });
            }
        }
        None => {
            // No file selected - show placeholder
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);

                let icon = egui::RichText::new("📝")
                    .font(egui::FontId::new(64.0, egui::FontFamily::Proportional));
                ui.label(icon);
                ui.add_space(16.0);

                ui.label(
                    egui::RichText::new("Dosya Seçilmedi")
                        .font(egui::FontId::new(24.0, egui::FontFamily::Proportional))
                        .color(egui::Color32::from_rgb(0x80, 0x80, 0x80))
                        .strong(),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Sol panelden bir dosya seçin veya Ctrl+P ile hızlı açın")
                        .font(egui::FontId::new(14.0, egui::FontFamily::Proportional))
                        .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
                );
                ui.add_space(24.0);

                // Quick actions
                ui.horizontal(|ui| {
                    ui.add_space(100.0);
                    if ui.button("📁  Klasör Aç (Ctrl+O)").clicked() {
                        if let Some(rfd) = rfd::FileDialog::new().pick_folder() {
                            app.set_root(rfd);
                        }
                    }
                    if ui.button("🔍  Hızlı Aç (Ctrl+P)").clicked() {
                        app.show_fuzzy = true;
                    }
                });
            });
        }
    }
}
