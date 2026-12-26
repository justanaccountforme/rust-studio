use crate::App;
use eframe::egui;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

pub fn render_terminal(ui: &mut egui::Ui, app: &mut App) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("🖥  Terminal")
                .font(egui::FontId::new(13.0, egui::FontFamily::Proportional))
                .color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6))
                .strong(),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("✕").on_hover_text("Kapat").clicked() {
                app.show_terminal = false;
            }
            if ui.button("🗑").on_hover_text("Temizle").clicked() {
                app.terminal_output = String::from("Rusty Studio Terminal\n$ ");
            }
        });
    });

    ui.separator();

    // Terminal output
    egui::ScrollArea::vertical()
        .auto_shrink([false; 2])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);

            egui::TextEdit::multiline(&mut app.terminal_output)
                .font(egui::FontId::new(12.0, egui::FontFamily::Monospace))
                .desired_width(f32::INFINITY)
                .desired_rows(20)
                .interactive(false)
                .text_color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6))
                .show(ui);
        });

    ui.separator();

    // Command input
    {
        let mut cmd_input_ref = app.terminal_input.clone();
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("$")
                    .font(egui::FontId::new(13.0, egui::FontFamily::Monospace))
                    .color(egui::Color32::from_rgb(0x66, 0xD9, 0xEF)),
            );

            let response = ui.add(
                egui::TextEdit::singleline(&mut cmd_input_ref)
                    .font(egui::FontId::new(13.0, egui::FontFamily::Monospace))
                    .desired_width(f32::INFINITY)
                    .hint_text("Komut girin..."),
            );

            // Auto-focus
            if app.terminal_input.is_empty() {
                response.request_focus();
            }

            let enter_pressed =
                response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let run_clicked = ui.button("▶ Çalıştır").clicked();

            if enter_pressed || run_clicked {
                app.terminal_input = cmd_input_ref.clone();
                execute_terminal_command(app);
            }

            app.terminal_input = cmd_input_ref;
        });
    }

    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("Enter ile çalıştır | cls ile temizle | adb/git komutları desteklenir")
            .font(egui::FontId::new(10.0, egui::FontFamily::Monospace))
            .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
    );
}

fn execute_terminal_command(app: &mut App) {
    let cmd = app.terminal_input.trim().to_string();
    if cmd.is_empty() {
        return;
    }

    app.terminal_output.push_str(&format!("$ {}\n", cmd));
    app.terminal_input.clear();

    // Built-in commands
    if cmd == "cls" || cmd == "clear" {
        app.terminal_output = String::from("Rusty Studio Terminal\n$ ");
        return;
    }

    if cmd == "exit" {
        app.show_terminal = false;
        return;
    }

    if cmd == "pwd" {
        if let Some(root) = &app.root {
            app.terminal_output
                .push_str(&format!("{}\n$ ", root.display()));
        } else {
            app.terminal_output.push_str("No project open\n$ ");
        }
        return;
    }

    if let Some(stripped) = cmd.strip_prefix("cd ") {
        let path = stripped.trim();
        let new_path = if path.starts_with("/")
            || path.starts_with("\\")
            || path.len() >= 2 && path.chars().nth(1) == Some(':')
        {
            std::path::PathBuf::from(path)
        } else if let Some(root) = &app.root {
            root.join(path)
        } else {
            std::path::PathBuf::from(path)
        };

        if new_path.exists() && new_path.is_dir() {
            app.set_root(new_path);
            app.terminal_output.push_str(&format!(
                "Changed to: {}\n$ ",
                app.root.as_ref().unwrap().display()
            ));
        } else {
            app.terminal_output
                .push_str(&format!("Directory not found: {}\n$ ", path));
        }
        return;
    }

    // Handle adb commands specially - run in background
    if cmd.starts_with("adb ") {
        run_async_command(app, &cmd);
        return;
    }

    // Handle git commands specially - run in background
    if cmd.starts_with("git ") {
        run_async_command(app, &cmd);
        return;
    }

    // Execute external command asynchronously
    run_async_command(app, &cmd);
}

fn run_async_command(app: &mut App, cmd: &str) {
    app.terminal_output.push_str("[Running...]\n");

    let cmd_str = cmd.to_string();
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let output = if cfg!(target_os = "windows") {
            Command::new("cmd")
                .args(["/C", &cmd_str])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .creation_flags(0x08000000) // CREATE_NO_WINDOW
                .spawn()
        } else {
            Command::new("sh")
                .args(["-c", &cmd_str])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
        };

        match output {
            Ok(mut child) => {
                let mut output_text = String::new();

                if let Some(stdout) = child.stdout.take() {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines().map_while(Result::ok) {
                        output_text.push_str(&line);
                        output_text.push('\n');
                    }
                }
                if let Some(stderr) = child.stderr.take() {
                    let reader = BufReader::new(stderr);
                    for line in reader.lines().map_while(Result::ok) {
                        output_text.push_str(&line);
                        output_text.push('\n');
                    }
                }
                let _ = child.wait();

                let _ = tx.send(output_text);
            }
            Err(e) => {
                let _ = tx.send(format!("Error: {}", e));
            }
        }
    });

    // Store receiver for polling - we'll check it on next frame
    app.terminal_rx = Some(rx);
    app.terminal_output
        .push_str("[Running in background...]\n$ ");
}
