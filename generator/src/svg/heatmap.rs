//! Finviz-style market map: sectors are positions, tiles are languages sized
//! by bytes, colored by the position's 4-week change in lines of code.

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
const GREEN: (u8, u8, u8) = (0x30, 0xcc, 0x5a);
const RED: (u8, u8, u8) = (0xf6, 0x35, 0x38);
const PRIVATE: &str = "#2d333b";
/// Change at which a tile reaches full saturation.
const FULL: f64 = 6.0;

pub fn heat(p: f64) -> String {
    let t = (p.abs() / FULL).min(1.0);
    let to = if p >= 0.0 { GREEN } else { RED };
    let mix = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        mix(NEUTRAL.0, to.0),
        mix(NEUTRAL.1, to.1),
        mix(NEUTRAL.2, to.2)
    )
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
        "code by language · color = 4W change in lines",
    );
    for (i, p) in [-FULL, -FULL / 2.0, 0.0, FULL / 2.0, FULL]
        .iter()
        .enumerate()
    {
        let x = 686.0 + i as f64 * 38.0;
        let _ = write!(
            b,
            "<rect x=\"{x}\" y=\"20\" width=\"36\" height=\"18\" rx=\"2\" fill=\"{}\"/>",
            heat(*p)
        );
        let label = if *p == 0.0 {
            "0".to_string()
        } else {
            format!("{}{:.0}%", if *p > 0.0 { "+" } else { "" }, p)
        };
        b += &text(
            x + 18.0,
            33.0,
            9.5,
            BRIGHT,
            "text-anchor=\"middle\"",
            &label,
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
        let fill = pct
            .map(heat)
            .unwrap_or_else(|| (if pv.p.private { PRIVATE } else { "#414554" }).to_string());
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
                    BRIGHT,
                    "class=\"b\"",
                    &truncate(name, n),
                );
                b += &text(
                    t.x + 8.0,
                    t.y + 37.0,
                    11.0,
                    BRIGHT,
                    "opacity=\".8\"",
                    &truncate(&fmt_bytes(*bytes), fit(11.0)),
                );
            } else if t.w >= 34.0 && t.h >= 18.0 {
                let n = fit(10.0);
                if n >= 2 {
                    b += &text(t.x + 5.0, t.y + 13.0, 10.0, BRIGHT, "", &truncate(name, n));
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
        "tile area = bytes of source per language (GitHub linguist) · private positions are sized, never colored",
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
        assert_eq!(heat(0.0), "#414554");
        assert_eq!(heat(FULL * 2.0), "#30cc5a");
        assert_eq!(heat(-FULL), "#f63538");
        assert_eq!(truncate("TypeScript", 5), "Type…");
    }
}
