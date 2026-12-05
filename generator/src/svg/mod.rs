//! Shared theme and helpers for the hand-rolled SVGs. Everything renders in a
//! system monospace stack, so layout math assumes a 0.6em advance; text that
//! must line up exactly uses `textLength`.

pub mod annual;
pub mod arch;
pub mod card;
pub mod chart;
pub mod heatmap;
pub mod hero;

use std::fmt::Write as _;

use crate::model::Tone;

pub const BG: &str = "#0a0d12";
pub const PANEL: &str = "#0d1117";
pub const PANEL2: &str = "#161b22";
pub const BORDER: &str = "#30363d";
pub const GRID: &str = "#21262d";
pub const AMBER: &str = "#ffb000";
pub const UP: &str = "#3fb950";
pub const DOWN: &str = "#f85149";
pub const TEXT: &str = "#c9d1d9";
pub const BRIGHT: &str = "#f0f6fc";
pub const MUTED: &str = "#8b949e";
pub const CYAN: &str = "#39c5cf";

/// Monospace advance width as a fraction of font size.
pub const CW: f64 = 0.6;

pub const FONT: &str =
    "ui-monospace,SFMono-Regular,'SF Mono',Menlo,Consolas,'Liberation Mono',monospace";

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

pub fn text_w(s: &str, size: f64) -> f64 {
    s.chars().count() as f64 * CW * size
}

/// `<svg>` opening tag plus accessible title and the shared base style.
pub fn open(w: f64, h: f64, title: &str, extra_css: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" role=\"img\" aria-labelledby=\"t\">\
<title id=\"t\">{}</title>\
<style>text{{font-family:{FONT};}} .b{{font-weight:700}}\
@keyframes fi{{from{{opacity:0}}}}\
.fi{{animation:fi .45s ease-out both}}\
@media (prefers-reduced-motion:reduce){{.fi{{animation:none}}}}\
{extra_css}</style>",
        esc(title)
    )
}

pub fn text(x: f64, y: f64, size: f64, fill: &str, attrs: &str, body: &str) -> String {
    format!(
        "<text x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"{size}\" fill=\"{fill}\" {attrs}>{}</text>",
        esc(body)
    )
}

pub fn tone_color(t: Tone) -> &'static str {
    match t {
        Tone::Amber => AMBER,
        Tone::Green => UP,
        Tone::Cyan => CYAN,
    }
}

/// GitHub linguist colors for the languages these repos use.
pub fn lang_color(name: &str) -> &'static str {
    match name {
        "Rust" => "#dea584",
        "TypeScript" => "#3178c6",
        "JavaScript" => "#f1e05a",
        "Python" => "#3572a5",
        "CSS" => "#663399",
        "HTML" => "#e34c26",
        "Shell" => "#89e051",
        "PowerShell" => "#012456",
        "Dockerfile" => "#384d54",
        "Makefile" => "#427819",
        "MDX" => "#fcb32c",
        "Go" => "#00add8",
        _ => "#6e7681",
    }
}

/// 950 → "950", 58_123 → "58.1k", 312_400 → "312k", 1_234_567 → "1.23M".
pub fn fmt_k(n: f64) -> String {
    let a = n.abs();
    if a >= 1e6 {
        format!("{:.2}M", n / 1e6)
    } else if a >= 1e5 {
        format!("{:.0}k", n / 1e3)
    } else if a >= 1e3 {
        format!("{:.1}k", n / 1e3)
    } else {
        format!("{n:.0}")
    }
}

pub fn fmt_bytes(b: u64) -> String {
    let b = b as f64;
    if b >= 1e6 {
        format!("{:.2}MB", b / 1e6)
    } else if b >= 1e3 {
        format!("{:.0}KB", b / 1e3)
    } else {
        format!("{b:.0}B")
    }
}

pub fn fmt_int(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn fmt_pct(p: f64) -> String {
    format!("{}{:.1}%", if p >= 0.0 { "+" } else { "-" }, p.abs())
}

pub fn arrow(p: f64) -> &'static str {
    if p >= 0.0 { "▲" } else { "▼" }
}

pub fn move_color(p: f64) -> &'static str {
    if p >= 0.0 { UP } else { DOWN }
}

/// Greedy word wrap by character count (monospace).
pub fn wrap(s: &str, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let need = if cur.is_empty() {
            word.chars().count()
        } else {
            cur.chars().count() + 1 + word.chars().count()
        };
        if need > max && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// "Nice" axis step for roughly `n` ticks across `range`.
pub fn nice_step(range: f64, n: f64) -> f64 {
    let raw = (range / n).max(1e-9);
    let mag = 10f64.powf(raw.log10().floor());
    let f = raw / mag;
    let nice = if f <= 1.0 {
        1.0
    } else if f <= 2.0 {
        2.0
    } else if f <= 2.5 {
        2.5
    } else if f <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * mag
}

/// Rounded-pill badge, right-aligned at `right`, vertically centered on `cy`.
/// Returns the markup and the pill's left x.
pub fn pill(right: f64, cy: f64, label: &str, color: &str, size: f64) -> (String, f64) {
    let w = text_w(label, size) + 22.0;
    let x = right - w;
    let h = size + 12.0;
    let mut s = String::new();
    let _ = write!(
        s,
        "<rect x=\"{x:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"{h}\" rx=\"{:.1}\" fill=\"{color}\" fill-opacity=\".12\" stroke=\"{color}\" stroke-opacity=\".55\"/>",
        cy - h / 2.0,
        h / 2.0
    );
    s += &text(
        x + 11.0,
        cy + size * 0.36,
        size,
        color,
        "class=\"b\"",
        label,
    );
    (s, x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup() {
        assert_eq!(esc("a<b & \"c\""), "a&lt;b &amp; &quot;c&quot;");
    }

    #[test]
    fn formats_numbers() {
        assert_eq!(fmt_k(950.0), "950");
        assert_eq!(fmt_k(58_123.0), "58.1k");
        assert_eq!(fmt_k(312_400.0), "312k");
        assert_eq!(fmt_k(1_234_567.0), "1.23M");
        assert_eq!(fmt_int(1049), "1,049");
        assert_eq!(fmt_int(100), "100");
        assert_eq!(fmt_bytes(1_319_441), "1.32MB");
        assert_eq!(fmt_pct(-1.25), "-1.2%");
    }

    #[test]
    fn wraps_words() {
        assert_eq!(wrap("aa bb cc dd", 5), vec!["aa bb", "cc dd"]);
        assert_eq!(wrap("", 5), Vec::<String>::new());
    }
}
