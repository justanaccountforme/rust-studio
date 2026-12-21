use egui::RichText;
use std::collections::HashSet;

/// Anahtar kelimeler dil bazlı.
fn keywords_for(lang: &str) -> &'static HashSet<&'static str> {
    static RUST: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    let rust = RUST.get_or_init(|| {
        HashSet::from([
            "fn", "let", "mut", "const", "static", "struct", "enum", "trait", "impl", "pub",
            "priv", "use", "mod", "crate", "self", "Super", "Self", "if", "else", "match", "loop",
            "while", "for", "in", "break", "continue", "return", "async", "await", "where", "as",
            "dyn", "box", "unsafe", "extern", "type", "fn", "true", "false", "Option", "Some",
            "None", "Result", "Ok", "Err", "Vec", "String",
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
        ])
    });

    static XML: std::sync::OnceLock<HashSet<&'static str>> = std::sync::OnceLock::new();
    let xml = XML.get_or_init(HashSet::new);

    match lang {
        "Rust" => rust,
        "Kotlin" => kotlin,
        "Java" => java,
        "XML" => xml,
        _ => xml,
    }
}

fn language_for_path(path: &std::path::Path) -> &str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("rs") => "Rust",
        Some("kt") | Some("ktx") => "Kotlin",
        Some("java") => "Java",
        Some("xml") | Some("gradle") => "XML",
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

        // Yorum satırı
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            let mut end = i + 2;
            while end < chars.len() && chars[end] != '\n' {
                end += 1;
            }
            let comment: String = chars[i..end].iter().collect();
            result.push((egui::Color32::from_rgb(100, 150, 100), comment));
            i = end;
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            let mut end = i + 2;
            while end + 1 < chars.len() && !(chars[end] == '*' && chars[end + 1] == '/') {
                end += 1;
            }
            end = end.min(chars.len() - 1);
            let comment: String = chars[i..=end].iter().collect();
            result.push((egui::Color32::from_rgb(100, 150, 100), comment));
            i = end + 1;
            continue;
        }

        // String literal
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
            result.push((egui::Color32::from_rgb(200, 150, 100), s));
            i = end + 1;
            continue;
        }

        // Karakter literal (Rust/Kotlin/Java)
        if c == '\'' {
            let mut end = i + 1;
            while end < chars.len() && chars[end] != '\'' {
                end += 1;
            }
            end = end.min(chars.len() - 1);
            let s: String = chars[i..=end].iter().collect();
            result.push((egui::Color32::from_rgb(200, 150, 100), s));
            i = end + 1;
            continue;
        }

        // Sayı
        if c.is_ascii_digit() {
            let mut end = i + 1;
            while end < chars.len() && (chars[end].is_ascii_digit() || chars[end] == '.') {
                end += 1;
            }
            let num: String = chars[i..end].iter().collect();
            result.push((egui::Color32::from_rgb(180, 120, 220), num));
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
                result.push((egui::Color32::from_rgb(100, 150, 255), word));
            } else {
                result.push((egui::Color32::from_rgb(220, 220, 220), word));
            }
            i = end;
            continue;
        }

        // Diğer karakterler
        result.push((egui::Color32::from_rgb(220, 220, 220), c.to_string()));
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
