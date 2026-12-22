use crate::App;
use eframe::egui;

pub fn render_log(ui: &mut egui::Ui, app: &mut App) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("📋  Logcat")
                .font(egui::FontId::new(13.0, egui::FontFamily::Proportional))
                .color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6))
                .strong(),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Clear button
            if ui.button("🗑  Temizle").clicked() {
                app.log_text.clear();
            }

            ui.add_space(8.0);

            // Copy button
            if ui.button("📋  Kopyala").clicked() {
                ui.output_mut(|o| o.copied_text = app.log_text.clone());
            }

            ui.add_space(8.0);

            // Auto-scroll toggle
            let mut auto_scroll = true;
            ui.checkbox(&mut auto_scroll, "Auto-scroll")
                .on_hover_text("Yeni loglarda otomatik kaydır");
        });
    });

    ui.separator();

    // Render log lines as selectable labels for mouse selection
    egui::ScrollArea::vertical()
        .auto_shrink([false; 2])
        .stick_to_bottom(true)
        .max_height(f32::INFINITY)
        .show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);

            let log_lines: Vec<&str> = app.log_text.lines().collect();
            for line in log_lines {
                let (color, prefix, content) = parse_log_line(line);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 0.0);

                    if !prefix.is_empty() {
                        let prefix_clone = prefix.clone();
                        let line_clone = line.to_string();
                        let label = ui.selectable_label(
                            false,
                            egui::RichText::new(&prefix)
                                .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                                .color(color),
                        );
                        label.context_menu(|ui| {
                            if ui.button("Kopyala").clicked() {
                                ui.output_mut(|o| {
                                    o.copied_text = format!("{}{}", prefix_clone, line_clone)
                                });
                                ui.close_menu();
                            }
                        });
                    }

                    let content_clone = content.clone();
                    let label = ui.selectable_label(
                        false,
                        egui::RichText::new(&content)
                            .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                            .color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6)),
                    );
                    label.context_menu(|ui| {
                        if ui.button("Kopyala").clicked() {
                            ui.output_mut(|o| o.copied_text = content_clone);
                            ui.close_menu();
                        }
                    });
                });
            }
        });
}

fn parse_log_line(line: &str) -> (egui::Color32, String, String) {
    // Parse different log formats
    // [tag] message
    // [tag] ERR message
    // [gradle] message
    // [adb-install] message
    // [logcat] message

    if let Some(rest) = line.strip_prefix("[logcat] ") {
        // Parse logcat format: V/D/I/W/E tag: message
        let parts: Vec<&str> = rest.splitn(3, ' ').collect();
        if parts.len() >= 3 {
            let level = parts[0];
            let tag = parts[1];
            let message = parts[2..].join(" ");

            let (color, level_str) = match level {
                "V" => (egui::Color32::from_rgb(0x80, 0x80, 0x80), "V"), // Verbose - gray
                "D" => (egui::Color32::from_rgb(0x6A, 0x87, 0x59), "D"), // Debug - green
                "I" => (egui::Color32::from_rgb(0x66, 0xD9, 0xEF), "I"), // Info - blue
                "W" => (egui::Color32::from_rgb(0xFF, 0xBB, 0x33), "W"), // Warn - yellow
                "E" => (egui::Color32::from_rgb(0xF4, 0x47, 0x47), "E"), // Error - red
                "F" => (egui::Color32::from_rgb(0xFF, 0x44, 0x44), "F"), // Fatal - bright red
                _ => (egui::Color32::from_rgb(0xA9, 0xB7, 0xC6), ""),    // Default
            };

            let prefix = if level_str.is_empty() {
                String::new()
            } else {
                format!("[{}] ", level_str)
            };

            return (color, format!("{} [{}] ", prefix, tag), message.to_string());
        }
        return (
            egui::Color32::from_rgb(0xA9, 0xB7, 0xC6),
            "[logcat] ".to_string(),
            rest.to_string(),
        );
    }

    if let Some(rest) = line.strip_prefix("[gradle] ") {
        return (
            egui::Color32::from_rgb(0x66, 0xD9, 0xEF),
            "[gradle] ".to_string(),
            rest.to_string(),
        );
    }

    if let Some(rest) = line.strip_prefix("[adb-install] ") {
        return (
            egui::Color32::from_rgb(0x6A, 0x87, 0x59),
            "[install] ".to_string(),
            rest.to_string(),
        );
    }

    if let Some(rest) = line.strip_prefix("[adb] ") {
        return (
            egui::Color32::from_rgb(0xFF, 0xBB, 0x33),
            "[adb] ".to_string(),
            rest.to_string(),
        );
    }

    // Default
    (
        egui::Color32::from_rgb(0xA9, 0xB7, 0xC6),
        String::new(),
        line.to_string(),
    )
}
