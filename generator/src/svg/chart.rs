//! $JJX: composite "price" (total lines, all files, across the public positions) as
//! weekly candles, MA(4), contribution volume and IPO flags.

use std::fmt::Write as _;

use super::board::candle;
use super::*;
use crate::series::{self, month_abbrev};
use crate::view::View;

const W: f64 = 900.0;
const H: f64 = 420.0;
const X0: f64 = 24.0;
const X1: f64 = 808.0;
const Y0: f64 = 76.0;
const Y1: f64 = 280.0;
const V0: f64 = 298.0;
const V1: f64 = 352.0;
const WEEKS: usize = 52;

pub fn render(v: &View) -> String {
    let public: Vec<String> = v
        .positions
        .iter()
        .filter(|p| !p.p.private)
        .map(|p| format!("${}", p.p.ticker))
        .collect();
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
        &format!("COMPOSITE · {} · 1W candles", public.join(" + ")),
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
        return finish(b, css, &public);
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

    // IPO flags.
    for (week, ticker) in &v.ipos {
        let Some(i) = c.iter().position(|k| k.week == *week) else {
            continue;
        };
        let x = cx(i);
        let top = y(c[i].high) - 6.0;
        let fy = (top - 30.0).max(Y0 + 4.0);
        let label = format!("IPO ${ticker}");
        let lw = text_w(&label, 10.0) + 12.0;
        let lx = if x + lw > X1 { x - lw } else { x };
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
            b += &text(cx(i), 372.0, 11.0, MUTED, "text-anchor=\"middle\"", m);
            prev_x = cx(i);
        }
        prev_m = m;
    }
    b += &text(
        X0,
        402.0,
        10.5,
        MUTED,
        "",
        "price = running count of lines added − deleted (lockfiles excluded) · a red candle is a week that deleted more than it added",
    );
    finish(b, css, &public)
}

fn finish(body: String, css: &str, public: &[String]) -> String {
    let mut svg = open(
        W,
        H,
        &format!(
            "$JJX composite chart: weekly candles of total lines (all files) across {}, with weekly contributions as volume",
            public.join(" and ")
        ),
        css,
    );
    svg += &body;
    svg += "</svg>";
    svg
}
