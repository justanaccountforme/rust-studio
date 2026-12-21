use crate::syntax;
use eframe::egui;

pub fn render_editor(ui: &mut egui::Ui, app: &mut super::App) {
    ui.heading("Düzenleyici");
    ui.separator();

    egui::ScrollArea::horizontal().show(ui, |ui| {
        ui.horizontal(|ui| {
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
                if ui.button("✕").on_hover_text("Sekmeyi kapat").clicked() {
                    close_tab = Some(i);
                }
            }
            if let Some(i) = close_tab {
                app.close_tab(i);
            }
        });
    });

    ui.separator();

    match app.active_tab {
        Some(idx) => {
            let (path, content) = &mut app.open_files[idx];
            ui.label(format!("{}", path.display()));

            if app.edit_mode {
                egui::TextEdit::multiline(content)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .desired_rows(20)
                    .show(ui);
                if ui.button("Görünüm'e Geç").clicked() {
                    app.edit_mode = false;
                }
                if ui.button("Kaydet (Ctrl+S)").clicked() {
                    app.save_active_file();
                }
                ui.input(|i| {
                    if i.key_pressed(egui::Key::S) && i.modifiers.ctrl {
                        app.save_active_file();
                    }
                });
            } else {
                syntax::ui_highlighted(ui, path, content.as_str());
                if ui.button("Düzenle").clicked() {
                    app.edit_mode = true;
                }
                ui.label("Salt okunur görünüm — 'Düzenle' ile metni değiştirebilirsiniz.");
            }
        }
        None => {
            ui.label("Dosya seçilmedi. Dosya Gezgini'den bir dosyaya tıklayın.");
        }
    }
}
