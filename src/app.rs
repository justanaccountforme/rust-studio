use std::collections::HashSet;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;

use crate::settings::save_settings;
use eframe::egui;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use walkdir::WalkDir;

pub struct App {
    // P1
    pub(crate) root: Option<PathBuf>,
    pub(crate) nodes: Vec<TreeNode>,
    pub(crate) expanded: HashSet<PathBuf>,
    pub(crate) all_files: Vec<PathBuf>,
    pub(crate) log_text: String,
    pub(crate) show_fuzzy: bool,
    pub(crate) fuzzy_query: String,
    pub(crate) fuzzy_results: Vec<PathBuf>,
    pub(crate) watcher: Option<RecommendedWatcher>,

    // P2
    pub(crate) rx_command: Option<mpsc::Receiver<String>>,
    pub(crate) is_command_running: bool,
    pub(crate) adb_path: Option<PathBuf>,
    pub(crate) adb_devices: Vec<(String, String)>,
    pub(crate) selected_device: Option<String>,
    pub(crate) apk_path: Option<PathBuf>,
    pub(crate) logcat_filter: String,
    pub(crate) logcat_level: LogLevel,

    // P3
    pub(crate) open_files: Vec<(PathBuf, String)>,
    pub(crate) active_tab: Option<usize>,
    pub(crate) edit_mode: bool,
    pub(crate) window_width: f32,
    pub(crate) window_height: f32,

    // Right side panels
    pub(crate) show_build_deploy: bool,
    pub(crate) show_terminal: bool,
    pub(crate) show_git: bool,
    pub(crate) terminal_input: String,
    pub(crate) terminal_output: String,
    pub(crate) terminal_rx: Option<std::sync::mpsc::Receiver<String>>,
    pub(crate) git_status: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogLevel {
    #[default]
    All,
    Verbose,
    Debug,
    Info,
    Warn,
    Error,
}

pub(crate) struct TreeNode {
    path: PathBuf,
    is_dir: bool,
    children: Option<Vec<TreeNode>>,
}

impl App {
    pub fn new() -> Self {
        let settings = crate::settings::load_settings();
        Self {
            root: None,
            nodes: Vec::new(),
            expanded: HashSet::new(),
            all_files: Vec::new(),
            log_text: String::new(),
            show_fuzzy: false,
            fuzzy_query: String::new(),
            fuzzy_results: Vec::new(),
            watcher: None,
            rx_command: None,
            is_command_running: false,
            adb_path: Self::adb_exe(),
            adb_devices: Vec::new(),
            selected_device: None,
            apk_path: None,
            logcat_filter: String::new(),
            logcat_level: LogLevel::All,
            open_files: Vec::new(),
            active_tab: None,
            edit_mode: false,
            window_width: settings.window_width,
            window_height: settings.window_height,
            show_build_deploy: true,
            show_terminal: false,
            show_git: false,
            terminal_input: String::new(),
            terminal_output: String::from("Rusty Studio Terminal\n$ "),
            terminal_rx: None,
            git_status: String::new(),
        }
    }

    pub fn log(&mut self, msg: impl ToString) {
        self.log_text.push_str(&msg.to_string());
        self.log_text.push('\n');
        let lines: Vec<&str> = self.log_text.lines().collect();
        if lines.len() > 2000 {
            self.log_text = lines[lines.len() - 2000..].join("\n") + "\n";
        }
    }

    pub fn set_root(&mut self, root: PathBuf) {
        self.root = Some(root.clone());
        self.nodes = Self::load_top_level(&root);
        self.all_files = Self::collect_files(&root);
        self.expanded.clear();
        self.apk_path = Self::find_debug_apk(&root);
        self.open_files.clear();
        self.active_tab = None;
        self.edit_mode = false;
        self.log(format!("Kök ayarlandı: {}", root.display()));
        Self::start_watcher(&root, self);
        let mut settings = crate::settings::load_settings();
        settings.last_root = root.to_str().map(|s| s.to_string());
        save_settings(&settings);
    }

    fn load_top_level(root: &Path) -> Vec<TreeNode> {
        let mut nodes = Vec::new();
        for entry in WalkDir::new(root)
            .min_depth(1)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| !Self::should_skip(e.path()))
        {
            let path = entry.path().to_path_buf();
            nodes.push(TreeNode {
                is_dir: path.is_dir(),
                children: None,
                path,
            });
        }
        nodes.sort_by(|a, b| a.path.cmp(&b.path));
        nodes
    }

    fn collect_files(root: &Path) -> Vec<PathBuf> {
        WalkDir::new(root)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .filter(|e| !Self::should_skip(e.path()))
            .map(|e| e.path().to_path_buf())
            .collect()
    }

    fn find_debug_apk(root: &Path) -> Option<PathBuf> {
        let candidates = [
            "app/build/outputs/apk/debug/app-debug.apk",
            "build/outputs/apk/debug/app-debug.apk",
        ];
        for rel in candidates {
            let p = root.join(rel);
            if p.is_file() {
                return Some(p);
            }
        }
        None
    }

    fn adb_exe() -> Option<PathBuf> {
        let sdk = std::env::var("ANDROID_HOME")
            .or_else(|_| std::env::var("ANDROID_SDK_ROOT"))
            .ok()?;
        let p = Path::new(&sdk).join("platform-tools").join("adb.exe");
        if p.is_file() {
            Some(p)
        } else {
            None
        }
    }

    pub fn refresh_adb_devices(&mut self) {
        let Some(adb) = &self.adb_path else {
            self.log("[ADB] adb.exe bulunamadı (ANDROID_HOME kontrol edin).");
            return;
        };
        self.adb_devices.clear();
        self.selected_device = None;
        let out = Command::new(adb).arg("devices").output();
        match out {
            Ok(o) => {
                let txt = String::from_utf8_lossy(&o.stdout);
                for line in txt.lines().skip(1) {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 2 && parts[1] == "device" {
                        self.adb_devices
                            .push((parts[0].to_string(), parts[0].to_string()));
                    }
                }
                if let Some((serial, _)) = self.adb_devices.first() {
                    self.selected_device = Some(serial.clone());
                }
                self.log(format!("[ADB] {} cihaz bulundu.", self.adb_devices.len()));
            }
            Err(e) => self.log(format!("[ADB] Hata: {}", e)),
        }
    }

    pub fn run_streaming(&mut self, cmd: String, args: Vec<String>, workdir: PathBuf, tag: String) {
        let (tx, rx) = mpsc::channel();
        let tag_clone = tag.clone();
        thread::spawn(move || {
            let mut child = match Command::new(&cmd)
                .args(&args)
                .current_dir(&workdir)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
            {
                Ok(c) => c,
                Err(e) => {
                    let _ = tx.send(format!("[{}] Başlatılamadı: {}", tag_clone, e));
                    return;
                }
            };

            if let Some(stdout) = child.stdout.take() {
                let reader = std::io::BufReader::new(stdout);
                for l in reader.lines().map_while(Result::ok) {
                    let _ = tx.send(format!("[{}] {}", tag_clone, l));
                }
            }
            if let Some(stderr) = child.stderr.take() {
                let reader = std::io::BufReader::new(stderr);
                for l in reader.lines().map_while(Result::ok) {
                    let _ = tx.send(format!("[{}] ERR {}", tag_clone, l));
                }
            }
            let _ = child.wait();
            let _ = tx.send(format!("[{}] Bitti.", tag_clone));
        });

        self.rx_command = Some(rx);
        self.is_command_running = true;
        self.log(format!("[{}] Başlatıldı...", tag));
    }

    pub fn poll_command_output(&mut self) {
        let mut lines = Vec::new();
        if let Some(rx) = &self.rx_command {
            while let Ok(line) = rx.try_recv() {
                lines.push(line);
            }
        }
        let mut finished = false;
        for line in &lines {
            if line.contains("Bitti.") {
                finished = true;
            }
            if self.should_show_log_line(line) {
                self.log(line);
            }
        }
        if finished {
            self.is_command_running = false;
            self.rx_command = None;
        }
    }

    pub fn poll_terminal_output(&mut self) {
        if let Some(rx) = &self.terminal_rx {
            while let Ok(output) = rx.try_recv() {
                // Remove the "[Running in background...]" line and replace with actual output
                if self
                    .terminal_output
                    .ends_with("[Running in background...]\n$ ")
                {
                    self.terminal_output
                        .truncate(self.terminal_output.len() - 30);
                }
                self.terminal_output.push_str(&output);
                self.terminal_output.push_str("$ ");
            }
        }
    }

    fn should_show_log_line(&self, line: &str) -> bool {
        let Some(rest) = line.strip_prefix("[logcat] ") else {
            return true;
        };

        if !self.logcat_filter.is_empty()
            && !rest
                .to_lowercase()
                .contains(&self.logcat_filter.to_lowercase())
        {
            return false;
        }

        let level_char = rest.chars().next();
        match self.logcat_level {
            LogLevel::All => true,
            LogLevel::Verbose => level_char == Some('V'),
            LogLevel::Debug => level_char == Some('D'),
            LogLevel::Info => level_char == Some('I'),
            LogLevel::Warn => level_char == Some('W'),
            LogLevel::Error => level_char == Some('E'),
        }
    }

    pub fn open_file_content(&mut self, path: &Path) {
        if let Some(pos) = self.open_files.iter().position(|(p, _)| p == path) {
            self.active_tab = Some(pos);
            self.edit_mode = false;
            return;
        }
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) => {
                self.log(format!("Okunamadı: {}", e));
                return;
            }
        };
        self.open_files.push((path.to_path_buf(), content));
        self.active_tab = Some(self.open_files.len() - 1);
        self.edit_mode = false;
    }

    pub fn save_active_file(&mut self) {
        if let Some(idx) = self.active_tab {
            if let Some((path, content)) = self.open_files.get_mut(idx) {
                let path_clone = path.clone();
                if let Err(e) = std::fs::write(&path_clone, content) {
                    self.log(format!("Kaydedilemedi: {}", e));
                } else {
                    self.log(format!("Kaydedildi: {}", path_clone.display()));
                }
            }
        }
    }

    pub fn close_tab(&mut self, idx: usize) {
        self.open_files.remove(idx);
        if self.open_files.is_empty() {
            self.active_tab = None;
        } else if let Some(active) = self.active_tab {
            self.active_tab = Some(active.min(self.open_files.len() - 1));
        }
        self.edit_mode = false;
    }

    fn should_skip(path: &Path) -> bool {
        let skip = [".git", ".idea", ".gradle", "build"];
        path.iter()
            .filter_map(|s| s.to_str())
            .any(|p| skip.contains(&p))
    }

    fn load_children(node: &mut TreeNode) {
        if node.children.is_some() || !node.is_dir {
            return;
        }
        let mut kids = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&node.path) {
            for e in entries.filter_map(|e| e.ok()) {
                let p = e.path();
                if Self::should_skip(&p) {
                    continue;
                }
                kids.push(TreeNode {
                    is_dir: p.is_dir(),
                    children: None,
                    path: p,
                });
            }
        }
        kids.sort_by(|a, b| a.path.cmp(&b.path));
        node.children = Some(kids);
    }

    /// Get file icon and color based on file extension
    fn file_icon_and_color(path: &Path) -> (&'static str, egui::Color32) {
        if path.is_dir() {
            return ("📁", egui::Color32::from_rgb(0x66, 0xD9, 0xEF)); // Blue for folders
        }

        let ext = path
            .extension()
            .and_then(|e| e.to_str().map(|s| s.to_lowercase()));
        match ext.as_deref() {
            Some("kt") | Some("kts") => ("🟣", egui::Color32::from_rgb(0xA9, 0x7B, 0xF5)), // Purple for Kotlin
            Some("gradle") => ("🐘", egui::Color32::from_rgb(0x0D, 0x9B, 0xE5)), // Blue for Gradle
            Some("java") => ("☕", egui::Color32::from_rgb(0xF8, 0x98, 0x20)),   // Orange for Java
            Some("xml") => ("📄", egui::Color32::from_rgb(0xE8, 0x7D, 0x3E)),    // Orange for XML
            Some("rs") => ("🦀", egui::Color32::from_rgb(0xDE, 0x4D, 0x3E)),     // Red for Rust
            Some("json") => ("📋", egui::Color32::from_rgb(0xF0, 0xDB, 0x4F)),   // Yellow for JSON
            Some("toml") => ("⚙️", egui::Color32::from_rgb(0x9C, 0x42, 0xF5)),   // Purple for TOML
            Some("md") | Some("markdown") => ("📝", egui::Color32::from_rgb(0x66, 0xD9, 0xEF)), // Blue for Markdown
            Some("txt") => ("📄", egui::Color32::from_rgb(0x80, 0x80, 0x80)), // Gray for text
            Some("ktm") | Some("ktx") => ("🟣", egui::Color32::from_rgb(0xA9, 0x7B, 0xF5)),
            Some("png") | Some("jpg") | Some("jpeg") | Some("webp") | Some("svg") => {
                ("🖼️", egui::Color32::from_rgb(0xF5, 0xA6, 0x23))
            }
            Some("class") => ("☕", egui::Color32::from_rgb(0xF8, 0x98, 0x20)),
            Some("jar") | Some("aar") => ("📦", egui::Color32::from_rgb(0xFF, 0xBB, 0x33)),
            Some("apk") => ("📱", egui::Color32::from_rgb(0x6A, 0x87, 0x59)),
            Some("so") => ("⚙️", egui::Color32::from_rgb(0xBB, 0x64, 0xBB)),
            Some("properties") => ("📋", egui::Color32::from_rgb(0xF0, 0xDB, 0x4F)),
            Some("yml") | Some("yaml") => ("⚙️", egui::Color32::from_rgb(0x9C, 0x42, 0xF5)),
            _ => ("📄", egui::Color32::from_rgb(0x80, 0x80, 0x80)),
        }
    }

    pub fn render_tree(ui: &mut egui::Ui, app: &mut App) {
        ui.horizontal(|ui| {
            ui.heading(
                egui::RichText::new("📁  Project")
                    .font(egui::FontId::new(14.0, egui::FontFamily::Proportional))
                    .color(egui::Color32::from_rgb(0xA9, 0xB7, 0xC6))
                    .strong(),
            );
        });
        ui.separator();
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                for i in 0..app.nodes.len() {
                    Self::render_node(
                        ui,
                        &mut app.expanded,
                        &mut app.open_files,
                        &mut app.active_tab,
                        &mut app.log_text,
                        &mut app.nodes[i],
                        0,
                    );
                }
            });
        if app.root.is_none() {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                ui.label(
                    egui::RichText::new("📁  Klasör seçilmedi")
                        .font(egui::FontId::new(13.0, egui::FontFamily::Proportional))
                        .color(egui::Color32::from_rgb(0x80, 0x80, 0x80)),
                );
                ui.add_space(8.0);
                if ui.button("📁  Klasör Aç (Ctrl+O)").clicked() {
                    if let Some(rfd) = rfd::FileDialog::new().pick_folder() {
                        app.set_root(rfd);
                    }
                }
            });
        }
    }

    pub fn render_node(
        ui: &mut egui::Ui,
        expanded: &mut HashSet<PathBuf>,
        open_files: &mut Vec<(PathBuf, String)>,
        active_tab: &mut Option<usize>,
        log: &mut String,
        node: &mut TreeNode,
        depth: usize,
    ) {
        let is_expanded = expanded.contains(&node.path);
        let has_children = node.is_dir;
        let is_open = open_files.iter().any(|(p, _)| p == &node.path);
        let is_active =
            active_tab.is_some_and(|i| open_files.get(i).is_some_and(|(p, _)| p == &node.path));

        // Extract file name before closure to avoid borrow issues
        let file_name = node
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let is_dir = node.is_dir;

        ui.horizontal(|ui| {
            ui.add_space(depth as f32 * 16.0);

            if is_dir {
                let arrow = if is_expanded { "▾" } else { "▸" };

                // Folder row with icon
                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    let arrow_label = egui::RichText::new(arrow)
                        .font(egui::FontId::new(11.0, egui::FontFamily::Monospace))
                        .color(if is_active || is_open {
                            egui::Color32::from_rgb(0x66, 0xD9, 0xEF)
                        } else {
                            egui::Color32::from_rgb(0x80, 0x80, 0x80)
                        });
                    ui.label(arrow_label);

                    let folder_icon = egui::RichText::new("📁")
                        .font(egui::FontId::new(13.0, egui::FontFamily::Proportional))
                        .color(egui::Color32::from_rgb(0x66, 0xD9, 0xEF));
                    ui.label(folder_icon);

                    let label_color = if is_active || is_open {
                        egui::Color32::from_rgb(0x66, 0xD9, 0xEF)
                    } else {
                        egui::Color32::from_rgb(0xA9, 0xB7, 0xC6)
                    };
                    let label = egui::RichText::new(&file_name)
                        .font(egui::FontId::new(12.0, egui::FontFamily::Proportional))
                        .color(label_color)
                        .strong();

                    let res = ui.selectable_label(is_active || is_open, label);
                    if res.clicked() {
                        if is_expanded {
                            expanded.remove(&node.path);
                        } else {
                            expanded.insert(node.path.clone());
                            Self::load_children(node);
                        }
                    }
                });
            } else {
                // File row with icon and color
                let (icon, icon_color) = Self::file_icon_and_color(&node.path);
                let dot = if is_active { "● " } else { "" };

                ui.horizontal(|ui| {
                    ui.add_space(4.0);

                    let icon_text = egui::RichText::new(icon)
                        .font(egui::FontId::new(13.0, egui::FontFamily::Proportional))
                        .color(icon_color);
                    ui.label(icon_text);

                    let dot_color = if is_active {
                        egui::Color32::from_rgb(0x6A, 0x87, 0x59)
                    } else {
                        egui::Color32::from_rgb(0x80, 0x80, 0x80)
                    };
                    let dot_text = egui::RichText::new(dot)
                        .font(egui::FontId::new(10.0, egui::FontFamily::Monospace))
                        .color(dot_color);
                    ui.label(dot_text);

                    let label_color = if is_active {
                        egui::Color32::from_rgb(0x6A, 0x87, 0x59)
                    } else if is_open {
                        egui::Color32::from_rgb(0x66, 0xD9, 0xEF)
                    } else {
                        egui::Color32::from_rgb(0xA9, 0xB7, 0xC6)
                    };

                    let res = ui.selectable_label(is_active, "");
                    if res.clicked() {
                        if let Some(pos) = open_files.iter().position(|(p, _)| p == &node.path) {
                            *active_tab = Some(pos);
                        } else {
                            let content = match std::fs::read_to_string(&node.path) {
                                Ok(c) => c,
                                Err(e) => {
                                    log.push_str(&format!("Okunamadı: {}\n", e));
                                    return;
                                }
                            };
                            open_files.push((node.path.clone(), content));
                            *active_tab = Some(open_files.len() - 1);
                        }
                    }
                    if res.double_clicked() {
                        Self::open_external(&node.path);
                        log.push_str(&format!("Açıldı (dış): {}\n", node.path.display()));
                    }

                    // Show filename next to icon
                    let name_label = egui::RichText::new(&file_name)
                        .font(egui::FontId::new(12.0, egui::FontFamily::Proportional))
                        .color(label_color);
                    ui.label(name_label);
                });
            }
        });

        if is_expanded && has_children {
            if let Some(children) = &mut node.children {
                for child in children {
                    Self::render_node(ui, expanded, open_files, active_tab, log, child, depth + 1);
                }
            }
        }
    }

    pub(crate) fn open_external(path: &Path) {
        let path_str = path.to_string_lossy().to_string();
        let _ = std::process::Command::new("cmd")
            .args(["/c", "start", "", &path_str])
            .spawn();
    }

    fn start_watcher(_root: &Path, _app: &mut Self) {
        let (tx, rx) = mpsc::channel();
        let mut watcher = match notify::recommended_watcher(tx) {
            Ok(w) => w,
            Err(_) => return,
        };
        if watcher.watch(_root, RecursiveMode::Recursive).is_err() {
            return;
        }
        thread::spawn(move || for _ev in rx {});
        _app.watcher = Some(watcher);
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
