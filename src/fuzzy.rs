use crate::App;
use eframe::egui;
use fuzzy_matcher::FuzzyMatcher;

pub fn render_fuzzy(ctx: &egui::Context, app: &mut App) {
    if !app.show_fuzzy {
        return;
    }
    egui::Window::new("Ctrl+P — Hızlı Aç")
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.label("Dosya adı ile ara:");
            ui.text_edit_singleline(&mut app.fuzzy_query);
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                app.show_fuzzy = false;
                app.fuzzy_query.clear();
                app.fuzzy_results.clear();
            }
            if !app.fuzzy_query.is_empty() {
                let matcher = fuzzy_matcher::skim::SkimMatcherV2::default();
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
            let results: Vec<std::path::PathBuf> = app.fuzzy_results.clone();
            egui::ScrollArea::vertical()
                .max_height(250.0)
                .show(ui, |ui| {
                    for p in &results {
                        let label = p.display().to_string();
                        let res = ui.selectable_label(false, label);
                        if res.clicked() {
                            app.open_file_content(p);
                            app.show_fuzzy = false;
                            app.fuzzy_query.clear();
                            app.fuzzy_results.clear();
                        }
                        if res.double_clicked() {
                            App::open_external(p);
                            app.show_fuzzy = false;
                        }
                    }
                });
        });
}
