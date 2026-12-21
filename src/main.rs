use std::collections::HashSet;
use std::io::BufRead;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;

use eframe::egui;
use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use walkdir::WalkDir;

struct TreeNode {
    path: PathBuf,
    is_dir: bool,
    children: Option<Vec<TreeNode>>,
}

struct App {
    // P1
    root: Option<PathBuf>,
    nodes: Vec<TreeNode>,
    expanded: HashSet<PathBuf>,
    all_files: Vec<PathBuf>,
    log_text: String,
    show_fuzzy: bool,
    fuzzy_query: String,
    fuzzy_results: Vec<PathBuf>,
    watcher: Option<RecommendedWatcher>,

    // P2
    rx_command: Option<mpsc::Receiver<String>>,
    is_command_running: bool,
    adb_path: Option<PathBuf>,
    adb_devices: Vec<(String, String)>,
    selected_device: Option<String>,
    apk_path: Option<PathBuf>,

    // P3
    open_files: Vec<(PathBuf, String)>,
    active_tab: Option<usize>,
}

impl App {
    fn new() -> Self {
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
            open_files: Vec::new(),
            active_tab: None,
        }
    }

    fn log(&mut self, msg: impl ToString) {
        self.log_text.push_str(&msg.to_string());
        self.log_text.push('\n');
        let lines: Vec<&str> = self.log_text.lines().collect();
        if lines.len() > 2000 {
            self.log_text = lines[lines.len() - 2000..].join("\n") + "\n";
        }
    }

    fn set_root(&mut self, root: PathBuf) {
        self.root = Some(root.clone());
        self.nodes = Self::load_top_level(&root);
        self.all_files = Self::collect_files(&root);
        self.expanded.clear();
        self.apk_path = Self::find_debug_apk(&root);
        self.open_files.clear();
        self.active_tab = None;
        self.log(format!("Kök ayarlandı: {}", root.display()));
        Self::start_watcher(&root, self);
    }

    fn load_top_level(root: &Path) -> Vec<TreeNode> {
        let mut nodes = Vec::new();
        for entry in WalkDir::new(root)
            .min_depth(1)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| !self_should_skip(e.path()))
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
            .filter(|e| !self_should_skip(e.path()))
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

    fn refresh_adb_devices(&mut self) {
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

    fn run_streaming(&mut self, cmd: String, args: Vec<String>, workdir: PathBuf, tag: String) {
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
                let reader = BufReader::new(stdout);
                for l in reader.lines().map_while(Result::ok) {
                    let _ = tx.send(format!("[{}] {}", tag_clone, l));
                }
            }
            if let Some(stderr) = child.stderr.take() {
                let reader = BufReader::new(stderr);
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

    fn poll_command_output(&mut self) {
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
            self.log(line);
        }
        if finished {
            self.is_command_running = false;
            self.rx_command = None;
        }
    }

    fn save_active_file(&mut self) {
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

    fn load_children(node: &mut TreeNode) {
        if node.children.is_some() || !node.is_dir {
            return;
        }
        let mut kids = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&node.path) {
            for e in entries.filter_map(|e| e.ok()) {
                let p = e.path();
                if self_should_skip(&p) {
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

    fn render_welcome(ui: &mut egui::Ui, app: &mut App) {
        ui.heading("Rusty Studio");
        ui.label("Hızlı, hafif Android geliştirme kabuğu.");
        ui.separator();

        egui::Grid::new("welcome_grid")
            .num_columns(2)
            .spacing([20.0, 10.0])
            .show(ui, |ui| {
                ui.label("Klasör aç:");
                if ui.button("Klasör Seç (Ctrl+O)").clicked() {
                    if let Some(rfd) = rfd::FileDialog::new().pick_folder() {
                        app.set_root(rfd);
                    }
                }
                ui.end_row();

                ui.label("Hızlı dosya aç:");
                if ui.button("Hızlı Aç (Ctrl+P)").clicked() {
                    app.show_fuzzy = true;
                }
                ui.end_row();

                ui.label("Yapım aşaması:");
                ui.label("P0-P3 tamamlandı · P4 paketleme");
                ui.end_row();
            });

        ui.separator();
        ui.label("Özellikler:");
        ui.label("• Dosya gezgini + fuzzy arama (Ctrl+P)");
        ui.label("• İç editör: aç / kaydet / sekmeler (Ctrl+S)");
        ui.label("• gradlew assembleDebug build");
        ui.label("• adb cihazları, APK kurulumu, logcat");
        ui.label("• Çift tık: dış editörde aç");
    }

    fn render_tree(ui: &mut egui::Ui, app: &mut App) {
        ui.heading("📁 Dosya Gezgini");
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
            ui.label("Kök klasör seçilmedi.");
        }
    }

    fn render_node(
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

        ui.horizontal(|ui| {
            ui.add_space(depth as f32 * 16.0);

            if has_children {
                let arrow = if is_expanded { "▾" } else { "▸" };
                let label = format!(
                    "{} {}",
                    arrow,
                    node.path.file_name().unwrap_or_default().to_string_lossy()
                );
                let res = ui.selectable_label(is_active || is_open, label);
                if res.clicked() {
                    if is_expanded {
                        expanded.remove(&node.path);
                    } else {
                        expanded.insert(node.path.clone());
                        Self::load_children(node);
                    }
                }
            } else {
                let dot = if is_active { "● " } else { "" };
                let label = format!(
                    "{}{}",
                    dot,
                    node.path.file_name().unwrap_or_default().to_string_lossy()
                );
                let res = ui.selectable_label(is_active, label);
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

    fn open_external(path: &Path) {
        let path_str = path.to_string_lossy().to_string();
        let _ = std::process::Command::new("cmd")
            .args(["/c", "start", "", &path_str])
            .spawn();
    }

    fn render_fuzzy(ctx: &egui::Context, app: &mut App) {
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
                    let matcher = SkimMatcherV2::default();
                    let mut scored: Vec<(i64, PathBuf)> = app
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
                let results: Vec<PathBuf> = app.fuzzy_results.clone();
                egui::ScrollArea::vertical()
                    .max_height(250.0)
                    .show(ui, |ui| {
                        for p in &results {
                            let label = p.display().to_string();
                            let res = ui.selectable_label(false, label);
                            if res.clicked() {
                                if let Some(pos) = app.open_files.iter().position(|(fp, _)| fp == p)
                                {
                                    app.active_tab = Some(pos);
                                } else {
                                    let content = match std::fs::read_to_string(p) {
                                        Ok(c) => c,
                                        Err(e) => {
                                            app.log(format!("Okunamadı: {}", e));
                                            continue;
                                        }
                                    };
                                    app.open_files.push((p.clone(), content));
                                    app.active_tab = Some(app.open_files.len() - 1);
                                }
                                app.show_fuzzy = false;
                                app.fuzzy_query.clear();
                                app.fuzzy_results.clear();
                            }
                            if res.double_clicked() {
                                Self::open_external(p);
                                app.show_fuzzy = false;
                            }
                        }
                    });
            });
    }

    fn render_editor(ui: &mut egui::Ui, app: &mut App) {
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
                    }
                    if ui.button("✕").on_hover_text("Sekmeyi kapat").clicked() {
                        close_tab = Some(i);
                    }
                }
                if let Some(i) = close_tab {
                    app.open_files.remove(i);
                    if app.open_files.is_empty() {
                        app.active_tab = None;
                    } else if let Some(active) = app.active_tab {
                        app.active_tab = Some(active.min(app.open_files.len() - 1));
                    }
                }
            });
        });

        ui.separator();

        match app.active_tab {
            Some(idx) => {
                let (path, content) = &mut app.open_files[idx];
                ui.label(format!("{}", path.display()));
                egui::TextEdit::multiline(content)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
                    .desired_rows(20)
                    .show(ui);
                if ui.button("Kaydet (Ctrl+S)").clicked() {
                    app.save_active_file();
                }
                ui.input(|i| {
                    if i.key_pressed(egui::Key::S) && i.modifiers.ctrl {
                        app.save_active_file();
                    }
                });
            }
            None => {
                ui.label("Dosya seçilmedi. Dosya Gezgini'den bir dosyaya tıklayın.");
            }
        }
    }

    fn render_build_deploy(ui: &mut egui::Ui, app: &mut App) {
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
            let logcat_enabled =
                !app.is_command_running && app.selected_device.is_some() && app.adb_path.is_some();
            if ui
                .add_enabled(logcat_enabled, egui::Button::new("Logcat Başlat"))
                .clicked()
            {
                if let Some(adb) = &app.adb_path {
                    if let Some(device) = &app.selected_device {
                        app.run_streaming(
                            adb.to_string_lossy().to_string(),
                            vec!["-s".to_string(), device.clone(), "logcat".to_string()],
                            app.root.clone().unwrap_or_default(),
                            "logcat".to_string(),
                        );
                    }
                }
            }
        });
    }

    fn render_log(ui: &mut egui::Ui, app: &mut App) {
        ui.heading("Log");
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

    fn start_watcher(_root: &Path, _app: &mut Self) {
        let (tx, rx) = mpsc::channel();
        let mut watcher = match notify::recommended_watcher(tx) {
            Ok(w) => w,
            Err(e) => {
                let _ = e;
                return;
            }
        };
        if let Err(e) = watcher.watch(_root, RecursiveMode::Recursive) {
            let _ = e;
            return;
        }
        thread::spawn(move || for _ev in rx {});
        _app.watcher = Some(watcher);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_command_output();

        if ctx.input(|i| i.key_pressed(egui::Key::P) && i.modifiers.ctrl) {
            self.show_fuzzy = true;
            self.fuzzy_query.clear();
            self.fuzzy_results.clear();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::O) && i.modifiers.ctrl) {
            if let Some(rfd) = rfd::FileDialog::new().pick_folder() {
                self.set_root(rfd);
            }
        }

        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                if ui.button("Klasör Aç (Ctrl+O)").clicked() {
                    if let Some(rfd) = rfd::FileDialog::new().pick_folder() {
                        self.set_root(rfd);
                    }
                }
                ui.label("Ctrl+P: hızlı dosya aç  |  Ctrl+S: kaydet  |  Çift tık: dış editörde aç");
            });
        });

        egui::SidePanel::left("tree")
            .default_width(260.0)
            .show(ctx, |ui| {
                Self::render_tree(ui, self);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.root.is_none() {
                Self::render_welcome(ui, self);
            } else {
                Self::render_editor(ui, self);
            }
        });

        egui::TopBottomPanel::bottom("log")
            .default_height(160.0)
            .show(ctx, |ui| {
                Self::render_log(ui, self);
            });

        Self::render_fuzzy(ctx, self);

        egui::Window::new("🔧 Build / Deploy")
            .default_pos([270.0, 40.0])
            .default_size([300.0, 500.0])
            .show(ctx, |ui| {
                Self::render_build_deploy(ui, self);
            });
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_title("Rusty Studio"),
        ..Default::default()
    };
    eframe::run_native(
        "rust-studio",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            cc.egui_ctx.style_mut(|style| {
                style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(38, 38, 45);
                style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(63, 118, 210);
                style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(45, 45, 52);
                style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(55, 55, 62);
                style.visuals.window_fill = egui::Color32::from_rgb(30, 30, 36);
                style.visuals.panel_fill = egui::Color32::from_rgb(34, 34, 40);
                style.spacing.icon_width = 18.0;
                style.spacing.button_padding = egui::vec2(12.0, 10.0);
                style.spacing.item_spacing = egui::vec2(10.0, 8.0);
                style.spacing.menu_margin = egui::Margin::symmetric(10.0, 8.0);
                style
                    .text_styles
                    .get_mut(&egui::TextStyle::Heading)
                    .unwrap()
                    .size = 20.0;
                style
                    .text_styles
                    .get_mut(&egui::TextStyle::Body)
                    .unwrap()
                    .size = 14.0;
                style
                    .text_styles
                    .get_mut(&egui::TextStyle::Monospace)
                    .unwrap()
                    .size = 13.0;
            });
            Ok(Box::<App>::default())
        }),
    )
}

fn self_should_skip(path: &Path) -> bool {
    let skip = [".git", ".idea", ".gradle", "build"];
    path.iter()
        .filter_map(|s| s.to_str())
        .any(|p| skip.contains(&p))
}
