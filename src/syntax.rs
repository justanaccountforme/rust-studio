use egui::RichText;
use std::collections::HashSet;

/// Darcula color palette
mod darcula {
    pub const KEYWORD: egui::Color32 = egui::Color32::from_rgb(0xCC, 0x78, 0x32); // #CC7832 - Orange
    #[allow(dead_code)]
    pub const FUNCTION: egui::Color32 = egui::Color32::from_rgb(0x66, 0xD9, 0xEF); // #66D9EF - Light blue
    pub const STRING: egui::Color32 = egui::Color32::from_rgb(0x6A, 0x87, 0x59); // #6A8759 - Green
    pub const COMMENT: egui::Color32 = egui::Color32::from_rgb(0x80, 0x80, 0x80); // #808080 - Gray
    pub const NUMBER: egui::Color32 = egui::Color32::from_rgb(0x68, 0x97, 0xBB); // #6897BB - Blue
    pub const TYPE: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xCB, 0x6B); // #FFCB6B - Yellow
    pub const OPERATOR: egui::Color32 = egui::Color32::from_rgb(0x89, 0xDD, 0xFF); // #89DDFF - Light blue
    pub const ANNOTATION: egui::Color32 = egui::Color32::from_rgb(0xBB, 0x64, 0xBB); // #BB64BB - Purple
    #[allow(dead_code)]
    pub const CONSTANT: egui::Color32 = egui::Color32::from_rgb(0x98, 0x76, 0xAA); // #9876AA - Purple
    pub const DEFAULT: egui::Color32 = egui::Color32::from_rgb(0xA9, 0xB7, 0xC6);
    // #A9B7C6 - Default text
}

/// Anahtar kelimeler dil bazlı.
fn keywords_for(lang: &str) -> &'static HashSet<&'static str> {
    static RUST: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    let rust = RUST.get_or_init(|| {
        HashSet::from([
            "fn", "let", "mut", "const", "static", "struct", "enum", "trait", "impl", "pub",
            "priv", "use", "mod", "crate", "self", "Super", "Self", "if", "else", "match", "loop",
            "while", "for", "in", "break", "continue", "return", "async", "await", "where", "as",
            "dyn", "box", "unsafe", "extern", "type", "fn", "true", "false", "Option", "Some",
            "None", "Result", "Ok", "Err", "Vec", "String", "ref", "move", "copy", "drop",
        ])
    });

    static KOTLIN: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    let kotlin = KOTLIN.get_or_init(|| {
        HashSet::from([
            "fun",
            "val",
            "var",
            "class",
            "object",
            "interface",
            "trait",
            "sealed",
            "enum",
            "if",
            "else",
            "when",
            "for",
            "while",
            "do",
            "return",
            "break",
            "continue",
            "try",
            "catch",
            "finally",
            "throw",
            "super",
            "this",
            "null",
            "true",
            "false",
            "is",
            "as",
            "in",
            "public",
            "private",
            "protected",
            "internal",
            "override",
            "abstract",
            "final",
            "open",
            "sealed",
            "annotation",
            "companion",
            "init",
            "by",
            "where",
            "import",
            "package",
            "typealias",
            "data",
            "suspend",
            "constructor",
            "init",
            "get",
            "set",
            "field",
            "property",
            "receiver",
            "inline",
            "noinline",
            "crossinline",
            "reified",
            "tailrec",
            "external",
            "expect",
            "actual",
            "platform",
            "inner",
            "inner",
            "outer",
            "sealed",
            "vararg",
            "operator",
            "infix",
            "extension",
            "companion",
            "data",
            "inner",
        ])
    });

    static JAVA: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    let java = JAVA.get_or_init(|| {
        HashSet::from([
            "class",
            "interface",
            "enum",
            "public",
            "private",
            "protected",
            "static",
            "final",
            "abstract",
            "synchronized",
            "volatile",
            "transient",
            "native",
            "strictfp",
            "if",
            "else",
            "for",
            "while",
            "do",
            "switch",
            "case",
            "default",
            "break",
            "continue",
            "return",
            "try",
            "catch",
            "finally",
            "throw",
            "throws",
            "new",
            "instanceof",
            "this",
            "super",
            "null",
            "true",
            "false",
            "void",
            "int",
            "long",
            "short",
            "byte",
            "char",
            "float",
            "double",
            "boolean",
            "import",
            "package",
            "extends",
            "implements",
            "throws",
            "assert",
            "const",
            "goto",
            "default",
            "record",
            "sealed",
            "permits",
            "non-sealed",
            "yield",
            "module",
            "requires",
            "exports",
            "opens",
            "uses",
            "provides",
            "with",
            "transitive",
            "static",
            "strictfp",
            "native",
            "transient",
            "volatile",
            "assert",
        ])
    });

    static XML: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    let xml = XML.get_or_init(HashSet::new);

    static GRADLE: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    let gradle = GRADLE.get_or_init(|| {
        HashSet::from([
            "plugins",
            "id",
            "version",
            "apply",
            "android",
            "namespace",
            "compileSdk",
            "defaultConfig",
            "applicationId",
            "minSdk",
            "targetSdk",
            "versionCode",
            "versionName",
            "buildTypes",
            "release",
            "debug",
            "minifyEnabled",
            "proguardFiles",
            "dependencies",
            "implementation",
            "api",
            "testImplementation",
            "androidTestImplementation",
            "ksp",
            "kapt",
            "annotationProcessor",
            "repositories",
            "google",
            "mavenCentral",
            "gradlePluginPortal",
            "dependencies",
            "constraints",
            "resolutionStrategy",
            "buildscript",
            "allprojects",
            "subprojects",
            "ext",
            "apply",
            "from",
            "to",
        ])
    });

    static JSON: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    let json = JSON.get_or_init(|| HashSet::from(["true", "false", "null"]));

    match lang {
        "Rust" => rust,
        "Kotlin" => kotlin,
        "Java" => java,
        "XML" => xml,
        "Gradle" => gradle,
        "JSON" => json,
        _ => xml,
    }
}

fn language_for_path(path: &std::path::Path) -> &str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("rs") => "Rust",
        Some("kt") | Some("ktx") => "Kotlin",
        Some("java") => "Java",
        Some("xml") => "XML",
        Some("gradle") | Some("kts") => "Gradle",
        Some("json") => "JSON",
        Some("toml") => "TOML",
        Some("ini") => "INI",
        Some("md") => "Markdown",
        Some("txt") => "Plain text",
        _ => "Plain text",
    }
}

/// Tek bir satırı (language, metin) alıp vurgulanmış span'lara döndürür.
fn highlight_line(lang: &str, line: &str) -> Vec<(egui::Color32, String)> {
    let keywords = keywords_for(lang);
    let mut result: Vec<(egui::Color32, String)> = Vec::new();
    let mut i = 0;
    let chars: Vec<char> = line.chars().collect();

    while i < chars.len() {
        let c = chars[i];

        // Yorum satırı (// ...)
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            let mut end = i + 2;
            while end < chars.len() && chars[end] != '\n' {
                end += 1;
            }
            let comment: String = chars[i..end].iter().collect();
            result.push((darcula::COMMENT, comment));
            i = end;
            continue;
        }

        // Block yorum (/* ... */)
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            let mut end = i + 2;
            while end + 1 < chars.len() && !(chars[end] == '*' && chars[end + 1] == '/') {
                end += 1;
            }
            end = end.min(chars.len() - 1);
            let comment: String = chars[i..=end].iter().collect();
            result.push((darcula::COMMENT, comment));
            i = end + 1;
            continue;
        }

        // String literal ("...")
        if c == '"' {
            let mut end = i + 1;
            while end < chars.len() && chars[end] != '"' {
                if chars[end] == '\\' && end + 1 < chars.len() {
                    end += 2;
                } else {
                    end += 1;
                }
            }
            end = end.min(chars.len() - 1);
            let s: String = chars[i..=end].iter().collect();
            result.push((darcula::STRING, s));
            i = end + 1;
            continue;
        }

        // Karakter literal ('...')
        if c == '\'' {
            let mut end = i + 1;
            while end < chars.len() && chars[end] != '\'' {
                if chars[end] == '\\' && end + 1 < chars.len() {
                    end += 2;
                } else {
                    end += 1;
                }
            }
            end = end.min(chars.len() - 1);
            let s: String = chars[i..=end].iter().collect();
            result.push((darcula::STRING, s));
            i = end + 1;
            continue;
        }

        // Sayı
        if c.is_ascii_digit() {
            let mut end = i + 1;
            while end < chars.len()
                && (chars[end].is_ascii_digit()
                    || chars[end] == '.'
                    || chars[end] == 'f'
                    || chars[end] == 'F'
                    || chars[end] == 'l'
                    || chars[end] == 'L')
            {
                end += 1;
            }
            let num: String = chars[i..end].iter().collect();
            result.push((darcula::NUMBER, num));
            i = end;
            continue;
        }

        // Annotations (@...)
        if c == '@' {
            let mut end = i + 1;
            while end < chars.len()
                && (chars[end].is_ascii_alphanumeric() || chars[end] == '_' || chars[end] == '.')
            {
                end += 1;
            }
            let annotation: String = chars[i..end].iter().collect();
            result.push((darcula::ANNOTATION, annotation));
            i = end;
            continue;
        }

        // Anahtar kelime / tanımlayıcı
        if c.is_ascii_alphabetic() || c == '_' {
            let mut end = i + 1;
            while end < chars.len() && (chars[end].is_ascii_alphanumeric() || chars[end] == '_') {
                end += 1;
            }
            let word: String = chars[i..end].iter().collect();
            if keywords.contains(word.as_str()) {
                result.push((darcula::KEYWORD, word));
            } else if word.chars().next().is_some_and(|c| c.is_uppercase()) {
                // Type/class names (start with uppercase)
                result.push((darcula::TYPE, word));
            } else {
                result.push((darcula::DEFAULT, word));
            }
            i = end;
            continue;
        }

        // Operators and punctuation
        if "+-*/%=<>!&|^~.:;,()[]{}?".contains(c) {
            result.push((darcula::OPERATOR, c.to_string()));
            i += 1;
            continue;
        }

        // Diğer karakterler
        result.push((darcula::DEFAULT, c.to_string()));
        i += 1;
    }

    result
}

/// Metni sözdizimine göre vurgulanmış satırlara döndürür.
pub fn highlight_text(path: &std::path::Path, text: &str) -> Vec<Vec<(egui::Color32, String)>> {
    let lang = language_for_path(path);
    text.lines()
        .map(|line| highlight_line(lang, line))
        .collect()
}

/// Vurgulanmış metni egui ile çizer. Salt okunur.
pub fn ui_highlighted(ui: &mut egui::Ui, path: &std::path::Path, text: &str) {
    let lines = highlight_text(path, text);
    egui::ScrollArea::vertical()
        .auto_shrink([false; 2])
        .show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            for spans in lines {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                    for (color, text) in spans {
                        let rich = RichText::new(text).color(color);
                        ui.label(rich);
                    }
                    ui.label(""); // satır sonu
                });
            }
        });
}
