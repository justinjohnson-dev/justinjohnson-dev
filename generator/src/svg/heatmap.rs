//! Finviz-style market map: sectors are positions, tiles are languages sized
//! by bytes and filled with GitHub's language colors. Each sector's header
//! carries its 4-week change in total lines.

use std::fmt::Write as _;

use super::*;
use crate::treemap::{Rect, squarify};
use crate::view::View;

const W: f64 = 900.0;
const H: f64 = 350.0;
const MAP: Rect = Rect {
    x: 24.0,
    y: 52.0,
    w: 852.0,
    h: 266.0,
};
/// How far a tile's language color is pulled toward the panel, so a page
/// of saturated tiles sits in the dark theme.
const DIM: f64 = 0.2;

fn rgb(hex: &str) -> (f64, f64, f64) {
    let h = hex.trim_start_matches('#');
    let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f64;
    (c(0), c(2), c(4))
}

/// A language's GitHub color, dimmed toward the panel.
pub fn tile_fill(lang: &str) -> String {
    let (a, b) = (rgb(lang_color(lang)), rgb(PANEL2));
    let m = |x: f64, y: f64| (x + (y - x) * DIM).round() as u8;
    format!("#{:02x}{:02x}{:02x}", m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// WCAG relative luminance.
fn luminance(hex: &str) -> f64 {
    let lin = |c: f64| {
        let c = c / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = rgb(hex);
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

/// Light or dark text, whichever contrasts more with the tile.
pub fn ink(fill: &str) -> &'static str {
    let l = luminance(fill);
    let contrast = |other: &str| {
        let o = luminance(other);
        (l.max(o) + 0.05) / (l.min(o) + 0.05)
    };
    if contrast(BRIGHT) >= contrast(BG) {
        BRIGHT
    } else {
        BG
    }
}

pub fn render(v: &View) -> String {
    let mut b = String::new();
    let _ = write!(
        b,
        "<rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"{PANEL}\" stroke=\"{BORDER}\"/>",
        W - 1.0,
        H - 1.0
    );
    b += &text(
        24.0,
        34.0,
        16.0,
        AMBER,
        "class=\"b\" letter-spacing=\"1\"",
        "MARKET MAP",
    );
    b += &text(
        150.0,
        33.0,
        12.0,
        MUTED,
        "",
        "code by language · header = 4W change in lines",
    );
    b += &text(
        876.0,
        33.0,
        11.0,
        MUTED,
        "text-anchor=\"end\"",
        "fill = GitHub language color",
    );

    let sectors: Vec<f64> = v.positions.iter().map(|p| p.bytes() as f64).collect();
    let rects = squarify(&sectors, MAP);
    let mut tile_i = 0usize;
    for (pv, r) in v.positions.iter().zip(rects) {
        if r.w < 1.0 || r.h < 1.0 {
            continue;
        }
        let r = r.inset(1.5);
        let _ = write!(
            b,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{PANEL2}\"/>",
            r.x, r.y, r.w, r.h
        );
        let pct = if pv.p.private { None } else { pv.pct4 };
        let header = 18.0;
        let mut spans = format!(
            "<tspan fill=\"{AMBER}\" class=\"b\">${}</tspan>",
            esc(&pv.p.ticker)
        );
        match pct {
            Some(p) => {
                let _ = write!(
                    spans,
                    "<tspan fill=\"{}\"> {}</tspan>",
                    move_color(p),
                    fmt_pct(p)
                );
            }
            None if pv.p.private => {
                let _ = write!(spans, "<tspan fill=\"{MUTED}\"> private</tspan>");
            }
            None => {}
        }
        let _ = write!(
            b,
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" xml:space=\"preserve\">{spans}</text>",
            r.x + 6.0,
            r.y + 13.0
        );
        let inner = Rect {
            x: r.x,
            y: r.y + header,
            w: r.w,
            h: (r.h - header).max(0.0),
        };

        // Languages under 1.5% of a sector fold into "other".
        let total = pv.bytes() as f64;
        let mut tiles: Vec<(String, u64)> = Vec::new();
        let mut other = 0u64;
        for (name, bytes) in &pv.langs {
            if (*bytes as f64) < total * 0.015 {
                other += bytes;
            } else {
                tiles.push((name.clone(), *bytes));
            }
        }
        if other > 0 {
            tiles.push(("other".into(), other));
        }
        let vals: Vec<f64> = tiles.iter().map(|t| t.1 as f64).collect();
        for ((name, bytes), tr) in tiles.iter().zip(squarify(&vals, inner)) {
            let t = tr.inset(1.0);
            if t.w < 1.0 || t.h < 1.0 {
                continue;
            }
            let fill = tile_fill(name);
            let ink = ink(&fill);
            let _ = write!(
                b,
                "<g class=\"fi\" style=\"animation-delay:{:.2}s\"><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"2\" fill=\"{fill}\"/>",
                tile_i as f64 * 0.06,
                t.x,
                t.y,
                t.w,
                t.h
            );
            tile_i += 1;
            let fit = |size: f64| ((t.w - 12.0) / (CW * size)).floor().max(0.0) as usize;
            if t.w >= 70.0 && t.h >= 42.0 {
                let n = fit(13.0);
                b += &text(
                    t.x + 8.0,
                    t.y + 21.0,
                    13.0,
                    ink,
                    "class=\"b\"",
                    &truncate(name, n),
                );
                b += &text(
                    t.x + 8.0,
                    t.y + 37.0,
                    11.0,
                    ink,
                    "opacity=\".8\"",
                    &truncate(&fmt_bytes(*bytes), fit(11.0)),
                );
            } else if t.w >= 34.0 && t.h >= 18.0 {
                let n = fit(10.0);
                if n >= 2 {
                    b += &text(t.x + 5.0, t.y + 13.0, 10.0, ink, "", &truncate(name, n));
                }
            }
            b += "</g>";
        }
    }
    b += &text(
        24.0,
        338.0,
        10.5,
        MUTED,
        "",
        "tile area = bytes of source per language (GitHub linguist) · private positions show no change figure",
    );

    let mut svg = open(
        W,
        H,
        "Market map: languages across my projects, sized by bytes of code",
        "",
    );
    svg += &b;
    svg += "</svg>";
    svg
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else if n <= 1 {
        String::new()
    } else {
        format!("{}…", s.chars().take(n - 1).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles() {
        // 80% language color, 20% panel.
        assert_eq!(tile_fill("TypeScript"), "#2c65a5");
        assert_eq!(tile_fill("unknown"), "#5c646e");
        // Dark text on light tiles, light text on dark ones.
        assert_eq!(ink(&tile_fill("JavaScript")), BG);
        assert_eq!(ink(&tile_fill("Rust")), BG);
        assert_eq!(ink(&tile_fill("TypeScript")), BRIGHT);
        assert_eq!(ink(&tile_fill("PowerShell")), BRIGHT);
        assert_eq!(truncate("TypeScript", 5), "Type…");
    }
}
