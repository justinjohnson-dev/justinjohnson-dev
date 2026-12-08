//! One "open position" card per project.

use std::fmt::Write as _;

use super::*;
use crate::series;
use crate::view::PosView;

const W: f64 = 900.0;
const H: f64 = 290.0;
const LEFT_W: f64 = 500.0;
const CHART: (f64, f64, f64, f64) = (556.0, 96.0, 876.0, 204.0); // x0, y0, x1, y1
const WEEKS: usize = 26;
/// A young position's chart spans only its own history, but never fewer
/// weeks than this, so a few candles stay readable instead of hugging the
/// right edge of a 26-week window.
const MIN_WEEKS: usize = 8;
/// Widest candle body, so a short window doesn't draw slabs.
const MAX_BODY: f64 = 16.0;

/// Weeks the mini chart spans for a history of `len` weeks.
fn window(len: usize) -> usize {
    len.clamp(MIN_WEEKS, WEEKS)
}

pub fn render(pv: &PosView) -> String {
    let p = pv.p;
    let tone = tone_color(p.tone);
    let mut b = String::new();
    let _ = write!(
        b,
        "<rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"{PANEL}\" stroke=\"{BORDER}\"/>\
         <rect x=\"0\" y=\"0\" width=\"4\" height=\"{H}\" fill=\"{tone}\" clip-path=\"url(#cc)\"/>",
        W - 1.0,
        H - 1.0
    );

    // Header.
    let ticker = format!("${}", p.ticker);
    b += &text(28.0, 40.0, 24.0, AMBER, "class=\"b\"", &ticker);
    b += &text(
        28.0 + text_w(&ticker, 24.0) + 14.0,
        39.0,
        16.0,
        TEXT,
        "",
        &p.name,
    );
    let (pill_svg, pill_x) = pill(876.0, 32.0, &format!("● {}", p.status), tone, 11.5);
    b += &pill_svg;
    if !p.private
        && let Some(pushed) = pv.feed.as_ref().and_then(|f| f.pushed)
    {
        b += &text(
            pill_x - 12.0,
            37.0,
            12.0,
            MUTED,
            "text-anchor=\"end\"",
            &format!("last fill {}", pushed.format("%b %d")),
        );
    }
    let _ = write!(
        b,
        "<line x1=\"24\" y1=\"58\" x2=\"876\" y2=\"58\" stroke=\"{GRID}\"/>"
    );

    // Left column: tagline, live counts, curated stats, stack chips.
    let max_chars = (LEFT_W / (CW * 15.0)) as usize;
    let mut lines = wrap(&p.tagline, max_chars);
    if lines.len() > 3 {
        eprintln!("warn: {} tagline wraps past 3 lines; trimming", p.ticker);
        lines.truncate(3);
        lines[2].push('…');
    }
    for (i, l) in lines.iter().enumerate() {
        b += &text(28.0, 88.0 + i as f64 * 22.0, 15.0, TEXT, "", l);
    }
    if let Some(f) = &pv.feed {
        let mut live = format!(
            "{} PRs merged · {} commits on main",
            pv.count(f.prs_merged),
            pv.count(f.commits)
        );
        if !p.private
            && let Some(c) = f.created
        {
            live += &format!(" · since {}", c.format("%b %Y"));
        }
        b += &text(28.0, 164.0, 13.0, CYAN, "", &live);
    }
    b += &stat_lines(&p.stats, 28.0, 186.0);
    b += &chips(&p.stack, 28.0, 218.0, p.ticker.as_str());

    // Right column.
    if p.private {
        b += &redacted();
    } else {
        b += &mini_chart(pv);
    }

    // Language bar + legend.
    b += &lang_bar(pv, 28.0, 256.0, 848.0);

    let mut svg = open(
        W,
        H,
        &format!("${} {} — {}", p.ticker, p.name, p.tagline),
        "",
    );
    let _ = write!(
        svg,
        "<defs><clipPath id=\"cc\"><rect width=\"{W}\" height=\"{H}\" rx=\"10\"/></clipPath>"
    );
    svg += "<pattern id=\"hatch\" width=\"8\" height=\"8\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(45)\"><rect width=\"3\" height=\"8\" fill=\"#ffffff\" opacity=\".05\"/></pattern></defs>";
    svg += &b;
    svg += "</svg>";
    svg
}

fn stat_lines(stats: &[String], x: f64, y: f64) -> String {
    let size = 13.0;
    let max = (LEFT_W / (CW * size)) as usize;
    let mut rows: Vec<Vec<&str>> = vec![Vec::new()];
    let mut len = 0;
    for s in stats {
        let add = s.chars().count() + if len == 0 { 0 } else { 3 };
        if len + add > max && len > 0 {
            rows.push(Vec::new());
            len = 0;
        }
        len += s.chars().count()
            + if rows.last().unwrap().is_empty() {
                0
            } else {
                3
            };
        rows.last_mut().unwrap().push(s);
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
            "<text x=\"{x}\" y=\"{}\" font-size=\"{size}\" xml:space=\"preserve\">{spans}</text>",
            y + i as f64 * 20.0
        );
    }
    out
}

fn chips(stack: &[String], x0: f64, y: f64, ticker: &str) -> String {
    let size = 11.5;
    let mut x = x0;
    let mut out = String::new();
    for s in stack {
        let w = text_w(s, size) + 18.0;
        if x + w > x0 + LEFT_W {
            eprintln!("warn: {ticker} stack chips overflow; dropping {s}");
            break;
        }
        let _ = write!(
            out,
            "<rect x=\"{x:.1}\" y=\"{y}\" width=\"{w:.1}\" height=\"22\" rx=\"11\" fill=\"{PANEL2}\" stroke=\"{BORDER}\"/>"
        );
        out += &text(x + 9.0, y + 15.0, size, TEXT, "", s);
        x += w + 8.0;
    }
    out
}

fn mini_chart(pv: &PosView) -> String {
    let (x0, y0, x1, y1) = CHART;
    let mut out = String::new();
    let c = series::tail(&pv.candles, WEEKS);
    let weeks = window(c.len());
    out += &text(
        x0,
        82.0,
        11.0,
        MUTED,
        "letter-spacing=\".5\"",
        &format!("lines, all files · {weeks}W"),
    );
    if c.is_empty() {
        out += &text(
            (x0 + x1) / 2.0,
            (y0 + y1) / 2.0,
            12.0,
            MUTED,
            "text-anchor=\"middle\"",
            "awaiting first feed",
        );
        return out;
    }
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
            "<text x=\"{x1}\" y=\"82\" font-size=\"12\" text-anchor=\"end\" xml:space=\"preserve\">{spans}</text>"
        );
    }
    let lo = c.iter().map(|k| k.low).fold(f64::INFINITY, f64::min);
    let hi = c.iter().map(|k| k.high).fold(0.0, f64::max);
    let pad = ((hi - lo) * 0.08).max(1.0);
    let (lo, hi) = (lo - pad, hi + pad);
    let y = |v: f64| y1 - (v - lo) / (hi - lo) * (y1 - y0);
    for i in 0..4 {
        let gy = y0 + (y1 - y0) * i as f64 / 3.0;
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
    // First date sits under the first candle, not at the empty left edge,
    // and is dropped when it would run into the last date.
    if x1 - (x0 + offset) >= 100.0 {
        out += &text(x0 + offset, 222.0, 10.5, MUTED, "", &c[0].week_label());
    }
    out += &text(
        x1,
        222.0,
        10.5,
        MUTED,
        "text-anchor=\"end\"",
        &c[c.len() - 1].week_label(),
    );
    out
}

/// Shared by the mini charts and the composite chart.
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

fn redacted() -> String {
    let (x0, y0, x1, y1) = CHART;
    let mut out = String::new();
    out += &text(
        x0,
        82.0,
        11.0,
        MUTED,
        "letter-spacing=\".5\"",
        "lines, all files · 26W",
    );
    out += &text(
        x1,
        82.0,
        11.0,
        MUTED,
        "text-anchor=\"end\"",
        "not disclosed",
    );
    let _ = write!(
        out,
        "<rect x=\"{x0}\" y=\"{y0}\" width=\"{}\" height=\"{}\" rx=\"6\" fill=\"{PANEL2}\" stroke=\"{BORDER}\"/>\
         <rect x=\"{x0}\" y=\"{y0}\" width=\"{}\" height=\"{}\" rx=\"6\" fill=\"url(#hatch)\"/>",
        x1 - x0,
        y1 - y0,
        x1 - x0,
        y1 - y0
    );
    // A few redaction bars where a chart would be.
    for (i, w) in [180.0, 240.0, 130.0].iter().enumerate() {
        let _ = write!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{w}\" height=\"9\" rx=\"2\" fill=\"{BORDER}\"/>",
            x0 + 20.0,
            y0 + 18.0 + i as f64 * 16.0
        );
    }
    let cx = (x0 + x1) / 2.0;
    out += &text(
        cx,
        y1 - 26.0,
        12.5,
        TEXT,
        "text-anchor=\"middle\" class=\"b\" letter-spacing=\"2\"",
        "CHART WITHHELD",
    );
    out += &text(
        cx,
        y1 - 10.0,
        11.0,
        MUTED,
        "text-anchor=\"middle\"",
        "private position · sized, never dated",
    );
    out
}

fn lang_bar(pv: &PosView, x0: f64, y: f64, w: f64) -> String {
    let total = pv.bytes() as f64;
    let mut out = String::new();
    if total <= 0.0 {
        return out;
    }
    let _ = write!(
        out,
        "<clipPath id=\"lb\"><rect x=\"{x0}\" y=\"{y}\" width=\"{w}\" height=\"5\" rx=\"2.5\"/></clipPath><g clip-path=\"url(#lb)\">"
    );
    let mut x = x0;
    for (name, bytes) in &pv.langs {
        let lw = *bytes as f64 / total * w;
        let _ = write!(
            out,
            "<rect x=\"{x:.2}\" y=\"{y}\" width=\"{:.2}\" height=\"5\" fill=\"{}\"/>",
            lw + 0.5,
            lang_color(name)
        );
        x += lw;
    }
    out += "</g>";
    let mut lx = x0;
    for (name, bytes) in pv.langs.iter().take(5) {
        let share = *bytes as f64 / total * 100.0;
        if share < 0.5 {
            break;
        }
        let label = format!("{name} {share:.1}%");
        let _ = write!(
            out,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{}\"/>",
            lx + 4.0,
            y + 21.0,
            lang_color(name)
        );
        out += &text(lx + 13.0, y + 25.0, 11.0, MUTED, "", &label);
        lx += 13.0 + text_w(&label, 11.0) + 18.0;
    }
    out
}

trait WeekLabel {
    fn week_label(&self) -> String;
}

impl WeekLabel for series::Candle {
    fn week_label(&self) -> String {
        chrono::DateTime::from_timestamp(self.week, 0)
            .map(|d| d.format("%b %d").to_string())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_fits_young_histories() {
        assert_eq!(window(0), MIN_WEEKS);
        assert_eq!(window(2), MIN_WEEKS);
        assert_eq!(window(12), 12);
        assert_eq!(window(26), WEEKS);
        assert_eq!(window(80), WEEKS);
    }
}
