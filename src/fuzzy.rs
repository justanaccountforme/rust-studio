use crate::App;
use eframe::egui;
use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;

pub fn render_fuzzy(ctx: &egui::Context, app: &mut App) {
    if !app.show_fuzzy {
        return;
    }

    egui::Window::new("🔍  Hızlı Dosya Aç (Ctrl+P)")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 80.0))
        .show(ctx, |ui| {
            ui.add_space(8.0);

            // Search input
            let response = ui.add(
                egui::TextEdit::singleline(&mut app.fuzzy_query)
                    .font(egui::FontId::new(16.0, egui::FontFamily::Proportional))
                    .hint_text("Dosya adı ara...")
                    .desired_width(500.0),
            );

            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                app.show_fuzzy = false;
                app.fuzzy_query.clear();
                app.fuzzy_results.clear();
            }

            // Auto-focus on first open
            if app.fuzzy_query.is_empty() {
                response.request_focus();
            }

            ui.add_space(8.0);

            if !app.fuzzy_query.is_empty() {
                let matcher = SkimMatcherV2::default();
                let mut scored: Vec<(i64, std::path::PathBuf)> = app
                    .all_files
                    .iter()
                    .filter_map(|p| {
                        matcher
                            .fuzzy_match(
                                p.file_name().unwrap_or_default().to_string_lossy().as_ref(),
                                app.fuzzy_query.as_str(),
                            )
                            .map(|s| (s, p.clone()))
                    })
                    .collect();
                scored.sort_by_key(|a| std::cmp::Reverse(a.0));
                app.fuzzy_results = scored.into_iter().map(|(_, p)| p).take(50).collect();
            }

            ui.separator();

            let results: Vec<std::path::PathBuf> = app.fuzzy_results.clone();

            egui::ScrollArea::vertical()
                .max_height(400.0)
                .show(ui, |ui| {
                    if results.is_empty() && !app.fuzzy_query.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(40.0);
                            ui.label(
                                egui::RichText::new("🔍  Sonuç bulunamadı")
                                    .font(egui::FontId::new(14.0, egui::FontFamily::Proportional))
                                    .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new(format!(
                                    "\"{}\" için sonuç yok",
                                    app.fuzzy_query
                                ))
                                .font(egui::FontId::new(12.0, egui::FontFamily::Monospace))
                                .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
                            );
                        });
                    }

                    for p in &results {
                        let rel_path = p
                            .strip_prefix(app.root.as_ref().unwrap_or(&std::path::PathBuf::new()))
                            .unwrap_or(p)
                            .display()
                            .to_string();

                        let res = ui.selectable_label(false, rel_path);
                        if res.clicked() {
                            app.open_file_content(p);
                            app.show_fuzzy = false;
                            app.fuzzy_query.clear();
                            app.fuzzy_results.clear();
                        }
                        if res.double_clicked() {
                            super::app::App::open_external(p);
                            app.show_fuzzy = false;
                        }
                    }

                    if app.fuzzy_results.is_empty() && app.fuzzy_query.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(40.0);
                            ui.label(
                                egui::RichText::new("💡  Dosya adı yazın...")
                                    .font(egui::FontId::new(14.0, egui::FontFamily::Proportional))
                                    .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new("Ctrl+P ile hızlı dosya aç")
                                    .font(egui::FontId::new(12.0, egui::FontFamily::Monospace))
                                    .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
                            );
                        });
                    }
                });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);

            // Shortcuts hint
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("↑↓  Navigate    |    Enter  Open    |    Esc  Close")
                        .font(egui::FontId::new(10.0, egui::FontFamily::Monospace))
                        .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
                );
            });
            ui.add_space(8.0);
        });
}
