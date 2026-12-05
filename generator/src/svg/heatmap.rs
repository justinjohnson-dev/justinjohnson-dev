//! Finviz-style market map: sectors are positions, tiles are languages sized
//! by bytes, colored by momentum: the last 4 weeks of activity against the
//! position's own average. Private positions are sized, never colored.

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
const NEUTRAL: (u8, u8, u8) = (0x41, 0x45, 0x54);
// Finviz's deeper shades: a full tile still reads as red or green, and
// keeps text legible (light on red, dark on green).
const GREEN: (u8, u8, u8) = (0x2f, 0x9e, 0x4f);
const RED: (u8, u8, u8) = (0xbf, 0x40, 0x45);
const PRIVATE: &str = "#2d333b";
/// Momentum at which a tile reaches full color: twice its average activity
/// for green, half for red. The scale is logarithmic, so 1.41× and 0.71×
/// sit halfway.
const FULL: f64 = 2.0;

/// Finviz-style fill for a momentum multiple.
pub fn heat(m: f64) -> String {
    let t = if m > 0.0 {
        (m.ln() / FULL.ln()).clamp(-1.0, 1.0)
    } else {
        -1.0
    };
    let to = if t >= 0.0 { GREEN } else { RED };
    let mix = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t.abs()).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        mix(NEUTRAL.0, to.0),
        mix(NEUTRAL.1, to.1),
        mix(NEUTRAL.2, to.2)
    )
}

/// Header word for a momentum multiple, and its color.
fn trend(m: f64) -> (&'static str, &'static str) {
    if m >= 1.2 {
        ("▲ heating", UP)
    } else if m <= 1.0 / 1.2 {
        ("▼ cooling", DOWN)
    } else {
        ("● steady", MUTED)
    }
}

fn rgb(hex: &str) -> (f64, f64, f64) {
    let h = hex.trim_start_matches('#');
    let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f64;
    (c(0), c(2), c(4))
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
        "code by language · color = 4W activity vs its average",
    );
    for (i, (m, label)) in [
        (0.5, "0.5×"),
        (0.71, "0.7×"),
        (1.0, "avg"),
        (1.41, "1.4×"),
        (2.0, "2×"),
    ]
    .iter()
    .enumerate()
    {
        let x = 686.0 + i as f64 * 38.0;
        let fill = heat(*m);
        let _ = write!(
            b,
            "<rect x=\"{x}\" y=\"20\" width=\"36\" height=\"18\" rx=\"2\" fill=\"{fill}\"/>"
        );
        b += &text(
            x + 18.0,
            33.0,
            9.5,
            ink(&fill),
            "text-anchor=\"middle\"",
            label,
        );
    }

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
        if let Some(m) = pv.momentum {
            let (word, color) = trend(m);
            let _ = write!(
                spans,
                "<tspan fill=\"{MUTED}\"> · </tspan><tspan fill=\"{color}\">{word}</tspan>"
            );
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
        let fill = match pv.momentum {
            Some(m) => heat(m),
            None if pv.p.private => PRIVATE.to_string(),
            None => heat(1.0),
        };
        let ink = ink(&fill);
        let vals: Vec<f64> = tiles.iter().map(|t| t.1 as f64).collect();
        for ((name, bytes), tr) in tiles.iter().zip(squarify(&vals, inner)) {
            let t = tr.inset(1.0);
            if t.w < 1.0 || t.h < 1.0 {
                continue;
            }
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
        "tile area = bytes per language (GitHub linguist) · activity = lines added + deleted · private: sized, never colored",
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
    fn heat_scale() {
        assert_eq!(heat(1.0), "#414554");
        assert_eq!(heat(FULL), "#2f9e4f");
        assert_eq!(heat(FULL * 3.0), "#2f9e4f");
        assert_eq!(heat(1.0 / FULL), "#bf4045");
        assert_eq!(heat(0.0), "#bf4045");
        // Small moves still tint, short of full color.
        assert_ne!(heat(1.2), heat(1.0));
        assert_ne!(heat(1.2), heat(FULL));
        assert_eq!(trend(1.55).0, "▲ heating");
        assert_eq!(trend(0.01).0, "▼ cooling");
        assert_eq!(trend(1.05).0, "● steady");
        // Light text on neutral and red tiles, dark on green.
        assert_eq!(ink(&heat(1.0)), BRIGHT);
        assert_eq!(ink(&heat(0.0)), BRIGHT);
        assert_eq!(ink(&heat(FULL)), BG);
        assert_eq!(truncate("TypeScript", 5), "Type…");
    }
}
