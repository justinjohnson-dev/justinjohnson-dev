//! $JJX: composite "price" (running total of lines added, all files, across
//! every repo) as weekly candles over a stack of each repo's share, with
//! MA(4), IPO flags, contribution volume and a pane of lines retired.

use std::fmt::Write as _;

use super::board::candle;
use super::*;
use crate::series::{self, month_abbrev};
use crate::view::{Band, BandKind, View};

const W: f64 = 900.0;
const H: f64 = 488.0;
const X0: f64 = 24.0;
const X1: f64 = 808.0;
/// Price pane.
const Y0: f64 = 94.0;
const Y1: f64 = 298.0;
/// Volume pane: bars stand on `V1`.
const V0: f64 = 316.0;
const V1: f64 = 370.0;
/// Retired pane: bars hang from `R0`.
const R0: f64 = 382.0;
const R1: f64 = 426.0;
const WEEKS: usize = 52;
/// A band gets its name written inside it when it is at least this tall.
const LABEL_MIN_H: f64 = 18.0;

/// For a band whose position shares its tone with an earlier one. Checked
/// against the three tones and the gray of OTHER for color-blind readers.
const SPARE: &str = "#a371f7";

/// (fill, fill opacity, edge) of a band. The undated base is hatched on top.
fn band_paint(kind: BandKind) -> (&'static str, f64, &'static str) {
    match kind {
        BandKind::Position(t) => (tone_color(t), 0.14, tone_color(t)),
        BandKind::Repeat => (SPARE, 0.16, SPARE),
        BandKind::Other => (MUTED, 0.16, MUTED),
        BandKind::Undated => (PANEL2, 1.0, BORDER),
    }
}

/// A legend swatch for a band, 8 wide, sitting on the text baseline `y`.
fn swatch(band: &Band, x: f64, y: f64) -> String {
    let (fill, _, edge) = band_paint(band.kind);
    let top = y - 9.0;
    match band.kind {
        BandKind::Undated => format!(
            "<rect x=\"{x:.1}\" y=\"{top}\" width=\"8\" height=\"10\" fill=\"{fill}\" stroke=\"{edge}\"/>\
             <rect x=\"{x:.1}\" y=\"{top}\" width=\"8\" height=\"10\" fill=\"url(#hatch)\"/>"
        ),
        _ => format!(
            "<rect x=\"{x:.1}\" y=\"{top}\" width=\"8\" height=\"10\" fill=\"{fill}\" fill-opacity=\".45\" stroke=\"{edge}\" stroke-opacity=\".8\"/>"
        ),
    }
}

pub fn render(v: &View) -> String {
    // Resting state is fully drawn; only the animation starts it hidden.
    let css = "@keyframes draw{from{stroke-dashoffset:1}to{stroke-dashoffset:0}}.ma{stroke-dasharray:1;animation:draw 2.4s ease-out .4s both}\
               @media (prefers-reduced-motion:reduce){.ma{animation:none}}";
    let mut b = String::new();
    let _ = write!(
        b,
        "<rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"{PANEL}\" stroke=\"{BORDER}\"/>",
        W - 1.0,
        H - 1.0
    );
    b += &text(X0, 36.0, 20.0, AMBER, "class=\"b\"", "$JJX");
    b += &text(
        X0 + 62.0,
        35.0,
        12.0,
        MUTED,
        "",
        "COMPOSITE · lines added, all repos · 1W candles",
    );

    let c = series::tail(&v.composite, WEEKS);
    if c.is_empty() {
        b += &text(
            W / 2.0,
            (Y0 + Y1) / 2.0,
            13.0,
            MUTED,
            "text-anchor=\"middle\"",
            "awaiting first feed",
        );
        return finish(b, css);
    }
    let last = *c.last().unwrap();
    let mut ohlc = String::new();
    for (k, val) in [
        ("O", last.open),
        ("H", last.high),
        ("L", last.low),
        ("C", last.close),
    ] {
        let _ = write!(
            ohlc,
            "<tspan fill=\"{MUTED}\">{k} </tspan><tspan fill=\"{BRIGHT}\">{}  </tspan>",
            fmt_k(val)
        );
    }
    if let Some(p) = v.composite_pct4 {
        let _ = write!(
            ohlc,
            "<tspan fill=\"{}\">{} {} 4W</tspan>",
            move_color(p),
            arrow(p),
            fmt_pct(p)
        );
    }
    let _ = write!(
        b,
        "<text x=\"876\" y=\"35\" font-size=\"12\" text-anchor=\"end\" xml:space=\"preserve\">{ohlc}</text>"
    );
    let _ = write!(
        b,
        "<line x1=\"{X0}\" y1=\"52\" x2=\"44\" y2=\"52\" stroke=\"{CYAN}\" stroke-width=\"2\"/>"
    );
    b += &text(50.0, 56.0, 11.0, MUTED, "", "MA(4)");
    let _ = write!(
        b,
        "<rect x=\"104\" y=\"46\" width=\"8\" height=\"10\" fill=\"{UP}\" fill-opacity=\".45\"/>"
    );
    b += &text(
        118.0,
        56.0,
        11.0,
        MUTED,
        "",
        "VOL = weekly GitHub contributions",
    );
    let _ = write!(
        b,
        "<rect x=\"353\" y=\"46\" width=\"8\" height=\"10\" fill=\"{DOWN}\" fill-opacity=\".55\"/>"
    );
    b += &text(367.0, 56.0, 11.0, MUTED, "", "RET = weekly lines deleted");

    // The stack's legend, top band first, as the bands read down the chart.
    let mut lx = X0;
    for band in v.bands.iter().rev() {
        b += &swatch(band, lx, 74.0);
        b += &text(lx + 14.0, 74.0, 11.0, MUTED, "", &band.label);
        lx += 14.0 + text_w(&band.label, 11.0) + 18.0;
    }

    // Price scale with nice ticks on the right axis.
    let lo = c.iter().map(|k| k.low).fold(f64::INFINITY, f64::min);
    let hi = c.iter().map(|k| k.high).fold(0.0, f64::max);
    let step = nice_step((hi - lo).max(1.0), 4.0);
    let lo = (lo / step).floor() * step;
    let hi = (hi / step).ceil() * step;
    let y = |val: f64| Y1 - (val - lo) / (hi - lo).max(1.0) * (Y1 - Y0);
    let mut tick = lo;
    while tick <= hi + step * 0.01 {
        let ty = y(tick);
        let _ = write!(
            b,
            "<line x1=\"{X0}\" y1=\"{ty:.1}\" x2=\"{X1}\" y2=\"{ty:.1}\" stroke=\"{GRID}\" stroke-dasharray=\"3 4\"/>"
        );
        b += &text(X1 + 10.0, ty + 4.0, 11.0, MUTED, "", &fmt_k(tick));
        tick += step;
    }

    let slot = (X1 - X0) / WEEKS as f64;
    let offset = (WEEKS - c.len()) as f64 * slot;
    let cx = |i: usize| X0 + offset + slot * (i as f64 + 0.5);

    // The stack: each repo's share of the price, oldest at the bottom. A
    // level below the axis is drawn at the axis, like the candles' scale.
    let n = c.len();
    let skip = v.composite.len() - n;
    let edge = slot * 0.31;
    let xr = cx(n - 1) + edge;
    let yc = |val: f64| y(val.clamp(lo, hi));
    let mut floor = vec![0.0_f64; n];
    let (mut fills, mut edges, mut names) = (String::new(), String::new(), String::new());
    for band in &v.bands {
        let levels = &band.levels[skip..];
        // Starts the week before its first line, so a repo rises out of the
        // stack beneath it instead of running along it at no height.
        let Some(first) = levels.iter().position(|l| *l > 0.0) else {
            continue;
        };
        let start = first.saturating_sub(1);
        let top: Vec<f64> = floor.iter().zip(levels).map(|(f, l)| f + l).collect();
        let xl = if start == 0 { cx(0) - edge } else { cx(start) };
        let mut upper = vec![format!("{xl:.1},{:.1}", yc(top[start]))];
        upper.extend((start..n).map(|i| format!("{:.1},{:.1}", cx(i), yc(top[i]))));
        upper.push(format!("{xr:.1},{:.1}", yc(top[n - 1])));
        let mut lower = vec![format!("{xr:.1},{:.1}", yc(floor[n - 1]))];
        lower.extend(
            (start..n)
                .rev()
                .map(|i| format!("{:.1},{:.1}", cx(i), yc(floor[i]))),
        );
        lower.push(format!("{xl:.1},{:.1}", yc(floor[start])));
        let outline = format!("{} {}", upper.join(" "), lower.join(" "));
        let (fill, opacity, stroke) = band_paint(band.kind);
        // The panel-colored stroke is the gap between one band and the next.
        let _ = write!(
            fills,
            "<polygon points=\"{outline}\" fill=\"{fill}\" fill-opacity=\"{opacity}\" stroke=\"{PANEL}\" stroke-width=\"2\" stroke-linejoin=\"round\"/>"
        );
        if band.kind == BandKind::Undated {
            let _ = write!(
                fills,
                "<polygon points=\"{outline}\" fill=\"url(#hatch)\"/>"
            );
        }
        let _ = write!(
            edges,
            "<polyline points=\"{}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"1\" stroke-linejoin=\"round\" opacity=\".7\"/>",
            upper.join(" ")
        );
        // Named inside the band at its right end, where it is tallest, when
        // there is room for the name.
        let (ytop, ybot) = (yc(top[n - 1]), yc(floor[n - 1]));
        let room = xr - xl - 20.0;
        if ybot - ytop >= LABEL_MIN_H && text_w(&band.label, 10.0) + 6.0 <= room {
            names += &text(
                X1 - 14.0,
                (ytop + ybot) / 2.0 + 3.5,
                10.0,
                TEXT,
                "text-anchor=\"end\" letter-spacing=\".5\" opacity=\".85\"",
                &band.label,
            );
        }
        floor = top;
    }
    b += &fills;
    b += &edges;
    b += &names;

    // Volume pane.
    let vols: Vec<u64> = c
        .iter()
        .map(|k| v.volume.get(&k.week).copied().unwrap_or(0))
        .collect();
    let vmax = vols.iter().copied().max().unwrap_or(0).max(1) as f64;
    let _ = write!(
        b,
        "<line x1=\"{X0}\" y1=\"{V1}\" x2=\"{X1}\" y2=\"{V1}\" stroke=\"{GRID}\"/>"
    );
    b += &text(X1 + 10.0, V0 + 10.0, 10.5, MUTED, "", "VOL");
    b += &text(X1 + 10.0, V0 + 24.0, 10.5, MUTED, "", &fmt_int(vmax as u64));
    for (i, (k, vol)) in c.iter().zip(&vols).enumerate() {
        if *vol == 0 {
            continue;
        }
        let h = *vol as f64 / vmax * (V1 - V0);
        let color = if k.up() { UP } else { DOWN };
        let _ = write!(
            b,
            "<rect class=\"fi\" style=\"animation-delay:{:.2}s\" x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{h:.1}\" fill=\"{color}\" fill-opacity=\".45\"/>",
            i as f64 * 0.02,
            cx(i) - slot * 0.31,
            V1 - h,
            slot * 0.62
        );
    }

    // Retired pane: lines deleted, hanging from its own baseline.
    let rets: Vec<u64> = c
        .iter()
        .map(|k| v.retired.get(&k.week).copied().unwrap_or(0))
        .collect();
    let rmax = rets.iter().copied().max().unwrap_or(0).max(1) as f64;
    let _ = write!(
        b,
        "<line x1=\"{X0}\" y1=\"{R0}\" x2=\"{X1}\" y2=\"{R0}\" stroke=\"{GRID}\"/>"
    );
    b += &text(X1 + 10.0, R0 + 14.0, 10.5, MUTED, "", "RET");
    b += &text(X1 + 10.0, R0 + 28.0, 10.5, MUTED, "", &fmt_k(rmax));
    for (i, ret) in rets.iter().enumerate() {
        if *ret == 0 {
            continue;
        }
        let h = (*ret as f64 / rmax * (R1 - R0)).max(1.0);
        let _ = write!(
            b,
            "<rect class=\"fi\" style=\"animation-delay:{:.2}s\" x=\"{:.1}\" y=\"{R0}\" width=\"{:.1}\" height=\"{h:.1}\" fill=\"{DOWN}\" fill-opacity=\".55\"/>",
            i as f64 * 0.02,
            cx(i) - edge,
            slot * 0.62
        );
    }

    // Candles.
    for (i, k) in c.iter().enumerate() {
        b += &candle(k, cx(i), slot * 0.62, &y, i as f64 * 0.02);
    }

    // MA(4).
    let ma = series::moving_average(&v.composite, 4);
    let ma = series::tail(&ma, c.len());
    let pts: Vec<String> = ma
        .iter()
        .enumerate()
        .filter_map(|(i, m)| m.map(|m| format!("{:.1},{:.1}", cx(i), y(m))))
        .collect();
    if pts.len() > 1 {
        let _ = write!(
            b,
            "<polyline class=\"ma\" pathLength=\"1\" points=\"{}\" fill=\"none\" stroke=\"{CYAN}\" stroke-width=\"1.6\" stroke-linejoin=\"round\" opacity=\".9\"/>",
            pts.join(" ")
        );
    }

    // IPO flags. One that would land on another is raised clear of it.
    let mut flags: Vec<(f64, f64, f64)> = Vec::new();
    for (week, ticker) in &v.ipos {
        let Some(i) = c.iter().position(|k| k.week == *week) else {
            continue;
        };
        let x = cx(i);
        let top = y(c[i].high) - 6.0;
        let label = format!("IPO ${ticker}");
        let lw = text_w(&label, 10.0) + 12.0;
        let lx = if x + lw > X1 { x - lw } else { x };
        let mut fy = (top - 30.0).max(Y0 + 4.0);
        let hits = |fy: f64| {
            flags.iter().any(|&(ox, oy, ow)| {
                lx < ox + ow + 4.0 && ox < lx + lw + 4.0 && (fy - oy).abs() < 20.0
            })
        };
        while hits(fy) && fy - 20.0 >= Y0 + 4.0 {
            fy -= 20.0;
        }
        flags.push((lx, fy, lw));
        let _ = write!(
            b,
            "<line x1=\"{x:.1}\" y1=\"{fy:.1}\" x2=\"{x:.1}\" y2=\"{top:.1}\" stroke=\"{AMBER}\" stroke-dasharray=\"2 2\"/>\
             <rect x=\"{lx:.1}\" y=\"{:.1}\" width=\"{lw:.1}\" height=\"16\" rx=\"3\" fill=\"{AMBER}\"/>",
            fy - 16.0
        );
        b += &text(lx + 6.0, fy - 4.5, 10.0, BG, "class=\"b\"", &label);
    }

    // Last-price tag.
    let ly = y(last.close);
    let _ = write!(
        b,
        "<line x1=\"{:.1}\" y1=\"{ly:.1}\" x2=\"{X1}\" y2=\"{ly:.1}\" stroke=\"{AMBER}\" stroke-dasharray=\"2 3\" opacity=\".7\"/>\
         <rect x=\"{X1}\" y=\"{:.1}\" width=\"64\" height=\"18\" rx=\"3\" fill=\"{AMBER}\"/>",
        cx(c.len() - 1),
        ly - 9.0
    );
    b += &text(
        X1 + 32.0,
        ly + 4.0,
        11.0,
        BG,
        "class=\"b\" text-anchor=\"middle\"",
        &fmt_k(last.close),
    );

    // Month labels.
    let mut prev_x = f64::NEG_INFINITY;
    let mut prev_m = "";
    for (i, k) in c.iter().enumerate() {
        let m = month_abbrev(k.week);
        if m != prev_m && cx(i) - prev_x > 40.0 {
            b += &text(cx(i), R1 + 20.0, 11.0, MUTED, "text-anchor=\"middle\"", m);
            prev_x = cx(i);
        }
        prev_m = m;
    }
    b += &text(
        X0,
        H - 16.0,
        10.5,
        MUTED,
        "",
        "price = running total of lines added, every repo, lockfiles excluded · bands = each repo's share · RET = dated repos only",
    );
    finish(b, css)
}

fn finish(body: String, css: &str) -> String {
    let mut svg = open(
        W,
        H,
        "$JJX composite chart: weekly candles of total lines added (all files) across all my repos, stacked by repo, with weekly contributions as volume and weekly lines deleted below",
        css,
    );
    svg += "<defs><pattern id=\"hatch\" width=\"6\" height=\"6\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(45)\"><rect width=\"2\" height=\"6\" fill=\"#ffffff\" opacity=\".09\"/></pattern></defs>";
    svg += &body;
    svg += "</svg>";
    svg
}
