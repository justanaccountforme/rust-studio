use crate::App;
use eframe::egui;
use std::process::{Command, Stdio};

pub fn render_git(ui: &mut egui::Ui, app: &mut App) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("🔀  Git")
                .font(egui::FontId::new(13.0, egui::FontFamily::Proportional))
                .color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6))
                .strong(),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("✕").on_hover_text("Kapat").clicked() {
                app.show_git = false;
            }
            if ui.button("🔄").on_hover_text("Yenile").clicked() {
                refresh_git_status(app);
            }
        });
    });

    ui.separator();

    // Git status
    if app.git_status.is_empty() {
        refresh_git_status(app);
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false; 2])
        .show(ui, |ui| {
            if app.git_status.is_empty() || app.git_status.contains("Not a git repository") {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.label(
                        egui::RichText::new("🔀  Git repository not found")
                            .font(egui::FontId::new(14.0, egui::FontFamily::Proportional))
                            .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("Initialize git repository first")
                            .font(egui::FontId::new(12.0, egui::FontFamily::Monospace))
                            .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
                    );
                    ui.add_space(16.0);
                    if ui.button("🔧  Git Init").clicked() {
                        init_git_repo(app);
                    }
                });
            } else {
                // Show git status output
                for line in app.git_status.lines() {
                    let (color, prefix, content) = parse_git_status_line(line);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(4.0, 0.0);
                        if !prefix.is_empty() {
                            ui.label(
                                egui::RichText::new(prefix)
                                    .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                                    .color(color),
                            );
                        }
                        ui.label(
                            egui::RichText::new(content)
                                .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                                .color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6)),
                        );
                    });
                }
            }
        });

    ui.separator();

    // Quick actions
    ui.horizontal(|ui| {
        if ui.button("➕  Add All").clicked() {
            run_git_command(app, &["add", "."]);
        }
        if ui.button("📝  Commit").clicked() {
            // Could open a commit dialog
            app.log_text
                .push_str("[Git] Commit dialog not implemented yet\n");
        }
        if ui.button("⬆  Push").clicked() {
            run_git_command(app, &["push"]);
        }
        if ui.button("⬇  Pull").clicked() {
            run_git_command(app, &["pull"]);
        }
    });

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button("🌿  Branch").clicked() {
            run_git_command(app, &["branch", "-a"]);
        }
        if ui.button("📜  Log").clicked() {
            run_git_command(app, &["log", "--oneline", "-10"]);
        }
        if ui.button("🔄  Fetch").clicked() {
            run_git_command(app, &["fetch"]);
        }
    });
}

fn refresh_git_status(app: &mut App) {
    if let Some(root) = &app.root {
        let output = Command::new("git")
            .args(["status", "--short", "--branch"])
            .current_dir(root)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output();

        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);

                if !stderr.is_empty() && stderr.contains("Not a git repository") {
                    app.git_status = String::from("Not a git repository");
                } else {
                    app.git_status = stdout.to_string();
                }
            }
            Err(_) => {
                app.git_status = String::from("Error running git status");
            }
        }
    } else {
        app.git_status = String::from("No project open");
    }
}

fn init_git_repo(app: &mut App) {
    if let Some(root) = &app.root {
        let output = Command::new("git")
            .args(["init"])
            .current_dir(root)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output();

        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                if !stderr.is_empty() {
                    app.git_status = format!("Error: {}", stderr);
                } else {
                    app.git_status = format!("Initialized: {}", stdout);
                }
            }
            Err(e) => {
                app.git_status = format!("Error: {}", e);
            }
        }
    }
}

fn run_git_command(app: &mut App, args: &[&str]) {
    if let Some(root) = &app.root {
        let output = Command::new("git")
            .args(args)
            .current_dir(root)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output();

        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);

                if !stdout.is_empty() {
                    app.git_status = stdout.to_string();
                }
                if !stderr.is_empty() {
                    app.git_status.push_str(&format!("\nError: {}", stderr));
                }
            }
            Err(e) => {
                app.git_status = format!("Error: {}", e);
            }
        }
    }
}

fn parse_git_status_line(line: &str) -> (egui::Color32, String, String) {
    // Parse git status --short output: XY PATH
    // X = index status, Y = worktree status
    if line.len() < 3 {
        return (
            egui::Color32::from_rgb(0xA9, 0xB7, 0xC6),
            String::new(),
            line.to_string(),
        );
    }

    let index_status = line.chars().next().unwrap_or(' ');
    let worktree_status = line.chars().nth(1).unwrap_or(' ');
    let path = &line[3..];

    let (color, status_str) = match (index_status, worktree_status) {
        ('A', ' ') => (egui::Color32::from_rgb(0x6A, 0x87, 0x59), "A "), // Added to index - green
        ('M', ' ') => (egui::Color32::from_rgb(0x66, 0xD9, 0xEF), "M "), // Modified in index - blue
        ('D', ' ') => (egui::Color32::from_rgb(0xF4, 0x47, 0x47), "D "), // Deleted in index - red
        ('R', ' ') => (egui::Color32::from_rgb(0xBB, 0x64, 0xBB), "R "), // Renamed in index - purple
        ('C', ' ') => (egui::Color32::from_rgb(0xFF, 0xCB, 0x6B), "C "), // Copied in index - yellow
        (' ', 'M') => (egui::Color32::from_rgb(0xFF, 0xBB, 0x33), " M"), // Modified in worktree - yellow
        (' ', 'D') => (egui::Color32::from_rgb(0xF4, 0x47, 0x47), " D"), // Deleted in worktree - red
        ('?', '?') => (egui::Color32::from_rgb(0x80, 0x80, 0x80), "??"), // Untracked - gray
        ('!', '!') => (egui::Color32::from_rgb(0xF4, 0x47, 0x47), "!!"), // Ignored - red
        _ => (egui::Color32::from_rgb(0xA9, 0xB7, 0xC6), "  "),          // Default
    };

    (color, format!("{} ", status_str), path.to_string())
}
