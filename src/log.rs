use crate::App;
use eframe::egui;

pub fn render_log(ui: &mut egui::Ui, app: &mut App) {
    ui.heading("📋 Log");
    ui.separator();
    egui::ScrollArea::vertical()
        .auto_shrink([false; 2])
        .show(ui, |ui| {
            egui::TextEdit::multiline(&mut app.log_text)
                .font(egui::TextStyle::Monospace)
                .interactive(false)
                .desired_width(f32::INFINITY)
                .show(ui);
        });
}
