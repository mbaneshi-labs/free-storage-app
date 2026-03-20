//! Color schemes and LS_COLORS integration.

use lscolors::LsColors;
use std::path::Path;

/// Colorize a filename using LS_COLORS from the environment.
pub fn colorize(ls_colors: &LsColors, path: &Path, name: &str) -> String {
    let style = ls_colors.style_for_path(path);
    match style {
        Some(s) => {
            let ansi = s.to_crossterm_style();
            format!("{}{}{}", crossterm_style_prefix(&ansi), name, "\x1b[0m")
        }
        None => name.to_string(),
    }
}

/// Convert a crossterm ContentStyle to an ANSI escape prefix.
fn crossterm_style_prefix(style: &crossterm::style::ContentStyle) -> String {
    use crossterm::style::Color;

    let mut codes = Vec::new();

    if let Some(fg) = style.foreground_color {
        match fg {
            Color::Black => codes.push("30".to_string()),
            Color::DarkRed => codes.push("31".to_string()),
            Color::DarkGreen => codes.push("32".to_string()),
            Color::DarkYellow => codes.push("33".to_string()),
            Color::DarkBlue => codes.push("34".to_string()),
            Color::DarkMagenta => codes.push("35".to_string()),
            Color::DarkCyan => codes.push("36".to_string()),
            Color::Grey => codes.push("37".to_string()),
            Color::DarkGrey => codes.push("90".to_string()),
            Color::Red => codes.push("91".to_string()),
            Color::Green => codes.push("92".to_string()),
            Color::Yellow => codes.push("93".to_string()),
            Color::Blue => codes.push("94".to_string()),
            Color::Magenta => codes.push("95".to_string()),
            Color::Cyan => codes.push("96".to_string()),
            Color::White => codes.push("97".to_string()),
            Color::Rgb { r, g, b } => codes.push(format!("38;2;{r};{g};{b}")),
            Color::AnsiValue(v) => codes.push(format!("38;5;{v}")),
            Color::Reset => {}
        }
    }

    if let Some(bg) = style.background_color {
        match bg {
            Color::Black => codes.push("40".to_string()),
            Color::DarkRed => codes.push("41".to_string()),
            Color::DarkGreen => codes.push("42".to_string()),
            Color::DarkYellow => codes.push("43".to_string()),
            Color::DarkBlue => codes.push("44".to_string()),
            Color::DarkMagenta => codes.push("45".to_string()),
            Color::DarkCyan => codes.push("46".to_string()),
            Color::Grey => codes.push("47".to_string()),
            Color::DarkGrey => codes.push("100".to_string()),
            Color::Red => codes.push("101".to_string()),
            Color::Green => codes.push("102".to_string()),
            Color::Yellow => codes.push("103".to_string()),
            Color::Blue => codes.push("104".to_string()),
            Color::Magenta => codes.push("105".to_string()),
            Color::Cyan => codes.push("106".to_string()),
            Color::White => codes.push("107".to_string()),
            Color::Rgb { r, g, b } => codes.push(format!("48;2;{r};{g};{b}")),
            Color::AnsiValue(v) => codes.push(format!("48;5;{v}")),
            Color::Reset => {}
        }
    }

    {
        use crossterm::style::Attribute;
        let attrs = style.attributes;
        if attrs.has(Attribute::Bold) {
            codes.push("1".to_string());
        }
        if attrs.has(Attribute::Dim) {
            codes.push("2".to_string());
        }
        if attrs.has(Attribute::Italic) {
            codes.push("3".to_string());
        }
        if attrs.has(Attribute::Underlined) {
            codes.push("4".to_string());
        }
    }

    if codes.is_empty() {
        String::new()
    } else {
        format!("\x1b[{}m", codes.join(";"))
    }
}

/// Colorize a filename with fallback colors when LS_COLORS has no match.
pub fn colorize_with_fallback(
    ls_colors: &LsColors,
    path: &Path,
    name: &str,
    is_dir: bool,
    is_symlink: bool,
    is_exec: bool,
) -> String {
    let styled = colorize(ls_colors, path, name);
    // If lscolors produced no styling (name unchanged), apply fallback
    if styled == name {
        if is_dir {
            format!("\x1b[1;34m{name}\x1b[0m")
        } else if is_symlink {
            format!("\x1b[1;36m{name}\x1b[0m")
        } else if is_exec {
            format!("\x1b[1;32m{name}\x1b[0m")
        } else {
            name.to_string()
        }
    } else {
        styled
    }
}
