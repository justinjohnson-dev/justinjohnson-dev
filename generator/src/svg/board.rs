//! Open positions: one board with a row per project. The first position in
//! `content.toml` is featured (tagline, stats, stack, full language legend);
//! the rest are compact one-line rows. Each row has a weekly candle chart
//! sized to its own history, or a withheld panel for private positions.

use std::fmt::Write as _;

use super::*;
use crate::series;
use crate::view::{PosView, View};

const W: f64 = 900.0;
const L: f64 = 28.0;
const R: f64 = 876.0;
/// Left column (copy) ends here; the chart column starts at `CX0`.
const LEFT_R: f64 = 584.0;
const CX0: f64 = 616.0;
const HEAD_H: f64 = 56.0;
const FOOT_H: f64 = 40.0;
const COMPACT_H: f64 = 108.0;
/// Weeks a chart spans at most, and at least: a young position's few
/// candles stay readable instead of hugging the right edge.
const WEEKS: usize = 26;
const MIN_WEEKS: usize = 8;
/// Widest candle body, so a short window doesn't draw slabs.
const MAX_BODY: f64 = 14.0;

pub fn render(v: &View) -> String {
    let mut rows = String::new();
    let mut y = HEAD_H;
    for (i, pv) in v.positions.iter().enumerate() {
        if i > 0 {
            let _ = write!(
                rows,
                "<line x1=\"{L}\" y1=\"{y}\" x2=\"{R}\" y2=\"{y}\" stroke=\"{GRID}\"/>"
            );
        }
        let (svg, h) = row(pv, y, i == 0, i);
        rows += &svg;
        y += h;
    }
    let h = y + FOOT_H;

    let mut b = String::new();
    let _ = write!(
        b,
        "<rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"{PANEL}\" stroke=\"{BORDER}\"/>",
        W - 1.0,
        h - 1.0
    );
    b += &header(v);
    b += &rows;
    b += &footer(y);

    let mut svg = open(W, h, &title(v), "");
    let _ = write!(
        svg,
        "<defs><clipPath id=\"bc\"><rect width=\"{W}\" height=\"{h}\" rx=\"10\"/></clipPath>\
         <pattern id=\"hatch\" width=\"8\" height=\"8\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(45)\"><rect width=\"3\" height=\"8\" fill=\"#ffffff\" opacity=\".05\"/></pattern></defs>"
    );
    let _ = write!(svg, "<g clip-path=\"url(#bc)\">{b}</g></svg>");
    svg
}

fn header(v: &View) -> String {
    let mut s = String::new();
    let label = "OPEN POSITIONS";
    s += &text(
        L,
        34.0,
        13.0,
        AMBER,
        "class=\"b\" letter-spacing=\"1.5\"",
        label,
    );
    let n = v.positions.len();
    s += &text(
        L + text_w(label, 13.0) + 14.0 * 1.5 + 14.0,
        34.0,
        12.0,
        MUTED,
        "",
        &format!(
            "{n} private repo{} · aggregates only",
            if n == 1 { "" } else { "s" }
        ),
    );
    if let Some(c) = v.composite.last() {
        let mut spans = format!(
            "<tspan fill=\"{AMBER}\" class=\"b\">$JJX </tspan><tspan fill=\"{BRIGHT}\" class=\"b\">{}</tspan>",
            fmt_k(c.close)
        );
        if let Some(p) = v.composite_pct4 {
            let _ = write!(
                spans,
                "<tspan fill=\"{}\"> {} {}</tspan><tspan fill=\"{MUTED}\"> 4W</tspan>",
                move_color(p),
                arrow(p),
                fmt_pct(p)
            );
        }
        let _ = write!(
            s,
            "<text x=\"{R}\" y=\"34\" font-size=\"12.5\" text-anchor=\"end\" xml:space=\"preserve\">{spans}</text>"
        );
    }
    let _ = write!(
        s,
        "<line x1=\"0\" y1=\"{HEAD_H}\" x2=\"{W}\" y2=\"{HEAD_H}\" stroke=\"{BORDER}\"/>"
    );
    s
}

fn footer(y: f64) -> String {
    let mut s = String::new();
    let _ = write!(
        s,
        "<line x1=\"0\" y1=\"{y}\" x2=\"{W}\" y2=\"{y}\" stroke=\"{BORDER}\"/>"
    );
    s += &text(
        L,
        y + 25.0,
        10.5,
        MUTED,
        "",
        "price = lines, all files · 1W candles · heating/cooling = last 4W vs its own average · private: never dated",
    );
    s
}

/// One position. Returns the markup and the row's height.
fn row(pv: &PosView, y: f64, featured: bool, idx: usize) -> (String, f64) {
    let p = pv.p;
    let tone = tone_color(p.tone);
    let mut s = String::new();

    // Ticker, name, status.
    let (tsize, nsize) = if featured { (22.0, 15.0) } else { (17.0, 13.5) };
    let hy = y + if featured { 36.0 } else { 30.0 };
    let ticker = format!("${}", p.ticker);
    s += &text(L, hy, tsize, AMBER, "class=\"b\"", &ticker);
    s += &text(
        L + text_w(&ticker, tsize) + 12.0,
        hy - 1.0,
        nsize,
        TEXT,
        "",
        &p.name,
    );
    s += &pill(
        LEFT_R,
        hy - tsize * 0.34,
        &format!("● {}", p.status),
        tone,
        10.5,
    )
    .0;

    // Copy.
    let mut cy = hy;
    if featured {
        let size = 14.0;
        let mut lines = wrap(&p.tagline, ((LEFT_R - L) / (CW * size)) as usize);
        if lines.len() > 3 {
            eprintln!("warn: {} tagline wraps past 3 lines; trimming", p.ticker);
            lines.truncate(3);
            lines[2].push('…');
        }
        cy += 12.0;
        for l in &lines {
            cy += 21.0;
            s += &text(L, cy, size, TEXT, "", l);
        }
        let (stats, n) = stat_lines(&p.stats, cy + 26.0);
        s += &stats;
        cy += 26.0 + (n.max(1) - 1) as f64 * 19.0;
        cy += 21.0;
        s += &text(L, cy, 11.5, MUTED, "", &p.stack.join(" · "));
    } else {
        let size = 13.0;
        cy += 24.0;
        s += &text(
            L,
            cy,
            size,
            TEXT,
            "",
            &truncate(&p.tagline, ((LEFT_R - L) / (CW * size)) as usize),
        );
    }
    cy += 22.0;
    s += &meta(pv, cy, !featured);
    cy += 12.0;
    s += &lang_bar(pv, cy, featured, idx);
    cy += if featured { 34.0 } else { 18.0 };
    let h = if featured {
        cy - y
    } else {
        (cy - y).max(COMPACT_H)
    };

    // Tone stripe down the row's left edge.
    let _ = write!(
        s,
        "<rect x=\"0\" y=\"{y}\" width=\"4\" height=\"{h}\" fill=\"{tone}\"/>"
    );

    // Chart column.
    let top = y + if featured { 24.0 } else { 18.0 };
    let bottom = y + h - if featured { 34.0 } else { 14.0 };
    if p.private {
        s += &withheld(top, bottom);
    } else {
        s += &chart(pv, top, bottom, featured);
    }
    (s, h)
}

/// Live counts from the feed, then (compact rows) the top language.
fn meta(pv: &PosView, y: f64, top_lang: bool) -> String {
    let p = pv.p;
    let Some(f) = &pv.feed else {
        return text(L, y, 11.5, MUTED, "", "awaiting first feed");
    };
    let mut parts = vec![
        format!("{} PRs merged", pv.count(f.prs_merged)),
        format!("{} commits", pv.count(f.commits)),
    ];
    if !p.private
        && let Some(c) = f.created
    {
        parts.push(format!("since {}", c.format("%b %Y")));
    }
    if top_lang {
        let total = pv.bytes() as f64;
        if let Some((name, bytes)) = pv.langs.first()
            && total > 0.0
        {
            parts.push(format!("{name} {:.0}%", *bytes as f64 / total * 100.0));
        }
    }
    let mut spans = String::new();
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            let _ = write!(spans, "<tspan fill=\"{BORDER}\"> · </tspan>");
        }
        let _ = write!(spans, "<tspan fill=\"{CYAN}\">{}</tspan>", esc(part));
    }
    if let Some(m) = pv.momentum {
        let (word, color) = trend(m);
        let _ = write!(
            spans,
            "<tspan fill=\"{BORDER}\"> · </tspan><tspan fill=\"{color}\">{word}</tspan>"
        );
    }
    format!("<text x=\"{L}\" y=\"{y}\" font-size=\"11.5\" xml:space=\"preserve\">{spans}</text>")
}

/// Word for a momentum multiple (last 4 weeks of activity over the
/// project's own average), and its color.
fn trend(m: f64) -> (&'static str, &'static str) {
    if m >= 1.2 {
        ("▲ heating", UP)
    } else if m <= 1.0 / 1.2 {
        ("▼ cooling", DOWN)
    } else {
        ("● steady", MUTED)
    }
}

/// Curated stats joined with dots, wrapped to at most two lines. Returns the
/// markup and the number of lines.
fn stat_lines(stats: &[String], y: f64) -> (String, usize) {
    let size = 12.5;
    let max = ((LEFT_R - L) / (CW * size)) as usize;
    let mut rows: Vec<Vec<&str>> = Vec::new();
    let mut len = 0;
    for s in stats {
        let n = s.chars().count();
        match rows.last_mut() {
            Some(row) if len + 3 + n <= max => {
                row.push(s);
                len += 3 + n;
            }
            _ => {
                rows.push(vec![s]);
                len = n;
            }
        }
    }
    if rows.len() > 2 {
        eprintln!("warn: stats wrap past 2 lines; trimming");
        rows.truncate(2);
    }
    let mut out = String::new();
    for (i, row) in rows.iter().enumerate() {
        let mut spans = String::new();
        for (j, s) in row.iter().enumerate() {
            if j > 0 {
                let _ = write!(spans, "<tspan fill=\"{MUTED}\"> · </tspan>");
            }
            let _ = write!(spans, "<tspan fill=\"{BRIGHT}\">{}</tspan>", esc(s));
        }
        let _ = write!(
            out,
            "<text x=\"{L}\" y=\"{}\" font-size=\"{size}\" xml:space=\"preserve\">{spans}</text>",
            y + i as f64 * 19.0
        );
    }
    (out, rows.len())
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut cut: String = s.chars().take(max.saturating_sub(1)).collect();
    // Prefer a word boundary when one is close.
    if let Some(i) = cut.rfind(' ')
        && cut.len() - i < 16
    {
        cut.truncate(i);
    }
    format!("{}…", cut.trim_end_matches([',', ';', ':', ' ']))
}

/// Weeks a chart spans for a history of `len` weeks.
fn window(len: usize) -> usize {
    len.clamp(MIN_WEEKS, WEEKS)
}

fn chart(pv: &PosView, y0: f64, y1: f64, featured: bool) -> String {
    let (x0, x1) = (CX0, R);
    let mut out = String::new();
    let c = series::tail(&pv.candles, WEEKS);
    let weeks = window(c.len());
    out += &text(
        x0,
        y0 + 12.0,
        10.5,
        MUTED,
        "letter-spacing=\".5\"",
        &format!("lines · {weeks}W"),
    );
    if let Some(last) = pv.last {
        let mut spans = format!(
            "<tspan fill=\"{BRIGHT}\" class=\"b\">{}</tspan>",
            fmt_k(last)
        );
        if let Some(p) = pv.pct4 {
            let _ = write!(
                spans,
                "<tspan fill=\"{}\"> {} {}</tspan><tspan fill=\"{MUTED}\"> 4W</tspan>",
                move_color(p),
                arrow(p),
                fmt_pct(p)
            );
        }
        let _ = write!(
            out,
            "<text x=\"{x1}\" y=\"{:.1}\" font-size=\"12\" text-anchor=\"end\" xml:space=\"preserve\">{spans}</text>",
            y0 + 12.0
        );
    }
    let (y0, y1) = (y0 + 24.0, y1 - if featured { 16.0 } else { 0.0 });
    if c.is_empty() {
        out += &text(
            (x0 + x1) / 2.0,
            (y0 + y1) / 2.0 + 4.0,
            11.5,
            MUTED,
            "text-anchor=\"middle\"",
            "awaiting first feed",
        );
        return out;
    }
    let lo = c.iter().map(|k| k.low).fold(f64::INFINITY, f64::min);
    let hi = c.iter().map(|k| k.high).fold(0.0, f64::max);
    let pad = ((hi - lo) * 0.08).max(1.0);
    let (lo, hi) = (lo - pad, hi + pad);
    let y = |v: f64| y1 - (v - lo) / (hi - lo) * (y1 - y0);
    let grid = if featured { 4 } else { 2 };
    for i in 0..grid {
        let gy = y0 + (y1 - y0) * i as f64 / (grid - 1) as f64;
        let _ = write!(
            out,
            "<line x1=\"{x0}\" y1=\"{gy:.1}\" x2=\"{x1}\" y2=\"{gy:.1}\" stroke=\"{GRID}\" stroke-dasharray=\"3 4\"/>"
        );
    }
    let slot = (x1 - x0) / weeks as f64;
    let offset = (weeks - c.len()) as f64 * slot;
    let body = (slot * 0.62).min(MAX_BODY);
    for (i, k) in c.iter().enumerate() {
        let cx = x0 + offset + slot * (i as f64 + 0.5);
        out += &candle(k, cx, body, &y, i as f64 * 0.03);
    }
    if featured {
        // First date under the first candle, dropped if it would run into the last.
        if x1 - (x0 + offset) >= 100.0 {
            out += &text(
                x0 + offset,
                y1 + 16.0,
                10.5,
                MUTED,
                "",
                &week_label(c[0].week),
            );
        }
        out += &text(
            x1,
            y1 + 16.0,
            10.5,
            MUTED,
            "text-anchor=\"end\"",
            &week_label(c[c.len() - 1].week),
        );
    }
    out
}

/// Shared by the board and the composite chart.
pub fn candle(k: &series::Candle, cx: f64, bw: f64, y: &dyn Fn(f64) -> f64, delay: f64) -> String {
    let flat = (k.close - k.open).abs() < 0.5 && (k.high - k.low).abs() < 0.5;
    let color = if flat {
        MUTED
    } else if k.up() {
        UP
    } else {
        DOWN
    };
    let top = y(k.open.max(k.close));
    let bot = y(k.open.min(k.close));
    let h = (bot - top).max(1.5);
    format!(
        "<g class=\"fi\" style=\"animation-delay:{delay:.2}s\"><line x1=\"{cx:.1}\" y1=\"{:.1}\" x2=\"{cx:.1}\" y2=\"{:.1}\" stroke=\"{color}\" stroke-width=\"1.2\"/>\
         <rect x=\"{:.1}\" y=\"{top:.1}\" width=\"{bw:.1}\" height=\"{h:.1}\" fill=\"{color}\" rx=\"1\"/></g>",
        y(k.high),
        y(k.low),
        cx - bw / 2.0
    )
}

fn withheld(y0: f64, y1: f64) -> String {
    let (x0, x1) = (CX0, R);
    let mut out = String::new();
    out += &text(
        x0,
        y0 + 12.0,
        10.5,
        MUTED,
        "letter-spacing=\".5\"",
        "lines · 26W",
    );
    out += &text(
        x1,
        y0 + 12.0,
        10.5,
        MUTED,
        "text-anchor=\"end\"",
        "not disclosed",
    );
    let y0 = y0 + 22.0;
    let _ = write!(
        out,
        "<rect x=\"{x0}\" y=\"{y0}\" width=\"{}\" height=\"{}\" rx=\"5\" fill=\"{PANEL2}\" stroke=\"{BORDER}\"/>\
         <rect x=\"{x0}\" y=\"{y0}\" width=\"{}\" height=\"{}\" rx=\"5\" fill=\"url(#hatch)\"/>",
        x1 - x0,
        y1 - y0,
        x1 - x0,
        y1 - y0
    );
    out += &text(
        (x0 + x1) / 2.0,
        (y0 + y1) / 2.0 + 4.0,
        10.5,
        TEXT,
        "text-anchor=\"middle\" class=\"b\" letter-spacing=\"2\"",
        "CHART WITHHELD",
    );
    out
}

/// Bytes by language as one bar, with a legend for the featured row.
fn lang_bar(pv: &PosView, y: f64, legend: bool, idx: usize) -> String {
    let total = pv.bytes() as f64;
    let mut out = String::new();
    if total <= 0.0 {
        return out;
    }
    let (x0, w) = (L, LEFT_R - L);
    let _ = write!(
        out,
        "<clipPath id=\"lb{idx}\"><rect x=\"{x0}\" y=\"{y}\" width=\"{w}\" height=\"4\" rx=\"2\"/></clipPath><g clip-path=\"url(#lb{idx})\">"
    );
    let mut x = x0;
    for (name, bytes) in &pv.langs {
        let lw = *bytes as f64 / total * w;
        let _ = write!(
            out,
            "<rect x=\"{x:.2}\" y=\"{y}\" width=\"{:.2}\" height=\"4\" fill=\"{}\"/>",
            lw + 0.5,
            lang_color(name)
        );
        x += lw;
    }
    out += "</g>";
    if legend {
        let mut lx = x0;
        for (name, bytes) in pv.langs.iter().take(4) {
            let share = *bytes as f64 / total * 100.0;
            if share < 0.5 {
                break;
            }
            let label = format!("{name} {share:.1}%");
            let _ = write!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3.5\" fill=\"{}\"/>",
                lx + 4.0,
                y + 18.0,
                lang_color(name)
            );
            out += &text(lx + 12.0, y + 22.0, 10.5, MUTED, "", &label);
            lx += 12.0 + text_w(&label, 10.5) + 16.0;
        }
    }
    out
}

fn week_label(week: i64) -> String {
    chrono::DateTime::from_timestamp(week, 0)
        .map(|d| d.format("%b %d").to_string())
        .unwrap_or_default()
}

/// Accessible title: every position with its status and tagline.
fn title(v: &View) -> String {
    let rows: Vec<String> = v
        .positions
        .iter()
        .map(|pv| {
            format!(
                "${} {}, {}: {}",
                pv.p.ticker,
                pv.p.name,
                pv.p.status.to_lowercase(),
                pv.p.tagline
            )
        })
        .collect();
    format!("Open positions. {}", rows.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_fits_young_histories() {
        assert_eq!(window(0), MIN_WEEKS);
        assert_eq!(window(2), MIN_WEEKS);
        assert_eq!(window(12), 12);
        assert_eq!(window(80), WEEKS);
    }

    #[test]
    fn trend_words() {
        assert_eq!(trend(1.55).0, "▲ heating");
        assert_eq!(trend(0.01).0, "▼ cooling");
        assert_eq!(trend(1.05).0, "● steady");
    }

    #[test]
    fn truncates_at_a_word() {
        assert_eq!(truncate("short", 10), "short");
        assert_eq!(
            truncate("A self-hosted Rust agent harness for trading.", 30),
            "A self-hosted Rust agent…"
        );
    }

    #[test]
    fn stats_wrap_to_two_lines() {
        let s: Vec<String> = ["aaaa", "bbbb", "cccc"].map(String::from).to_vec();
        assert_eq!(stat_lines(&s, 0.0).1, 1);
    }
}
