//! Terminal window: wordmark, a typed agent trace, a watchlist and a scrolling
//! ticker tape. Default (non-animated) state shows everything, so renderers
//! without CSS animation still get the full picture.

use std::fmt::Write as _;

use super::*;
use crate::view::View;

const W: f64 = 900.0;
const H: f64 = 330.0;
const TRACE_X: f64 = 28.0;
const TRACE_Y: f64 = 160.0;
const TRACE_SIZE: f64 = 13.0;
const TAPE_SIZE: f64 = 13.0;

fn tag_color(tag: &str) -> &'static str {
    match tag {
        "$" => UP,
        "scan" => CYAN,
        "agent" => AMBER,
        "risk" => UP,
        _ => "#d2a8ff",
    }
}

pub fn render(v: &View) -> String {
    let prof = &v.content.profile;
    let mut css = String::from(
        ".cv{animation-fill-mode:both}.cur{opacity:0}\
         @keyframes on{from,to{opacity:1}}\
         @keyframes blink{0%{opacity:1}50%{opacity:0}100%{opacity:0}}\
         .blink{opacity:0}",
    );
    let mut body = String::new();

    // Window chrome.
    let _ = write!(
        body,
        "<rect width=\"{W}\" height=\"{H}\" fill=\"{BG}\"/>\
         <rect width=\"{W}\" height=\"36\" fill=\"{PANEL}\"/>\
         <line x1=\"0\" y1=\"36\" x2=\"{W}\" y2=\"36\" stroke=\"{BORDER}\"/>\
         <circle cx=\"20\" cy=\"18\" r=\"6\" fill=\"#ff5f56\"/><circle cx=\"40\" cy=\"18\" r=\"6\" fill=\"#ffbd2e\"/><circle cx=\"60\" cy=\"18\" r=\"6\" fill=\"#27c93f\"/>"
    );
    body += &text(
        84.0,
        23.0,
        12.5,
        MUTED,
        "",
        &format!(
            "{}@desk: ~/positions",
            prof.login.split('-').next().unwrap_or("jj")
        ),
    );
    let (market_color, dot) = if v.market.is_open() {
        (UP, "●")
    } else {
        (MUTED, "○")
    };
    body += &pill(
        884.0,
        18.0,
        &format!("{dot} {}", v.market.label()),
        market_color,
        11.0,
    )
    .0;

    // Wordmark.
    body += &text(
        TRACE_X,
        90.0,
        44.0,
        AMBER,
        "class=\"b\" letter-spacing=\"4\" filter=\"url(#glow)\"",
        &prof.name,
    );
    body += &text(
        TRACE_X,
        118.0,
        14.0,
        TEXT,
        "",
        &format!("{} · {}", prof.role, prof.location),
    );
    let _ = write!(
        body,
        "<line x1=\"{TRACE_X}\" y1=\"134\" x2=\"576\" y2=\"134\" stroke=\"{BORDER}\" stroke-dasharray=\"2 4\"/>"
    );

    // Typed trace. Each cover slides right one character per step.
    let cw = CW * TRACE_SIZE;
    let mut t = 0.7_f64;
    let mut trace = String::new();
    let mut last_end = (TRACE_X, TRACE_Y);
    for (i, line) in v.content.trace.iter().enumerate() {
        let y = TRACE_Y + i as f64 * 22.0;
        let head = if line.tag == "$" {
            "$".to_string()
        } else {
            format!("[{}]", line.tag)
        };
        let pad = if line.tag == "$" {
            1
        } else {
            8usize.saturating_sub(head.chars().count()).max(1)
        };
        let full = format!("{head}{}{}", " ".repeat(pad), line.text);
        let n = full.chars().count();
        let len = n as f64 * cw;
        let dur = n as f64 * 0.028 + 0.1;
        let _ = write!(
            trace,
            "<text x=\"{TRACE_X}\" y=\"{y}\" font-size=\"{TRACE_SIZE}\" textLength=\"{len:.1}\" lengthAdjust=\"spacing\" xml:space=\"preserve\"><tspan fill=\"{}\" class=\"b\">{}</tspan><tspan fill=\"{TEXT}\">{}{}</tspan></text>",
            tag_color(&line.tag),
            esc(&head),
            " ".repeat(pad),
            esc(&line.text)
        );
        let _ = write!(
            css,
            "@keyframes t{i}{{from{{transform:translate(0px,0px)}}to{{transform:translate({len:.1}px,0px)}}}}\
             .cv{i}{{animation:t{i} {dur:.2}s steps({n}) {t:.2}s both}}\
             .cu{i}{{animation:on {dur:.2}s linear {t:.2}s}}"
        );
        let _ = write!(
            trace,
            "<g class=\"cv cv{i}\" transform=\"translate({:.1} 0)\"><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"20\" fill=\"{BG}\"/><rect class=\"cur cu{i}\" x=\"{TRACE_X}\" y=\"{:.1}\" width=\"{:.1}\" height=\"16\" fill=\"{AMBER}\"/></g>",
            len + 40.0,
            TRACE_X,
            y - 15.0,
            len + 24.0,
            y - 12.5,
            cw
        );
        last_end = (TRACE_X + len + 4.0, y);
        t += dur + 0.35;
    }
    let _ = write!(
        css,
        ".blink{{animation:blink 1.1s step-end {t:.2}s infinite}}"
    );
    let _ = write!(
        body,
        "<g clip-path=\"url(#tr)\">{trace}</g><rect class=\"blink\" x=\"{:.1}\" y=\"{:.1}\" width=\"{cw:.1}\" height=\"16\" fill=\"{AMBER}\"/>",
        last_end.0,
        last_end.1 - 12.5
    );

    // Watchlist.
    body += &watchlist(v);

    // Ticker tape.
    let (tape, tape_css) = tape(v);
    body += &tape;
    css += &tape_css;
    css += "@media (prefers-reduced-motion:reduce){.cv{display:none}.tp{animation:none}.blink{animation:none;opacity:1}}";

    let trace_h = v.content.trace.len() as f64 * 22.0 + 4.0;
    let mut svg = open(
        W,
        H,
        &format!("{} — {} terminal", prof.name, prof.role),
        &css,
    );
    let _ = write!(
        svg,
        "<defs>\
         <clipPath id=\"win\"><rect width=\"{W}\" height=\"{H}\" rx=\"12\"/></clipPath>\
         <clipPath id=\"tr\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{trace_h}\"/></clipPath>\
         <filter id=\"glow\" x=\"-5%\" y=\"-40%\" width=\"110%\" height=\"180%\"><feGaussianBlur stdDeviation=\"3\" result=\"b\"/><feMerge><feMergeNode in=\"b\"/><feMergeNode in=\"SourceGraphic\"/></feMerge></filter>\
         <pattern id=\"scan\" width=\"4\" height=\"3\" patternUnits=\"userSpaceOnUse\"><rect width=\"4\" height=\"1\" fill=\"#fff\" opacity=\".03\"/></pattern>\
         </defs><g clip-path=\"url(#win)\">{body}<rect width=\"{W}\" height=\"{H}\" fill=\"url(#scan)\"/></g>\
         <rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"12\" fill=\"none\" stroke=\"{BORDER}\"/></svg>",
        TRACE_X - 4.0,
        TRACE_Y - 17.0,
        576.0 - TRACE_X + 4.0,
        W - 1.0,
        H - 1.0
    );
    svg
}

fn watchlist(v: &View) -> String {
    let (x0, x1, y0) = (604.0, 876.0, 50.0);
    let rows = v.positions.len() as f64 + 1.0;
    let h = 52.0 + rows * 32.0 + 30.0;
    let mut s = String::new();
    let _ = write!(
        s,
        "<rect x=\"{x0}\" y=\"{y0}\" width=\"{}\" height=\"{h}\" rx=\"8\" fill=\"{PANEL}\" stroke=\"{BORDER}\"/>",
        x1 - x0
    );
    s += &text(
        x0 + 14.0,
        y0 + 22.0,
        11.0,
        AMBER,
        "class=\"b\" letter-spacing=\"1\"",
        "WATCHLIST",
    );
    s += &text(
        x1 - 14.0,
        y0 + 22.0,
        11.0,
        MUTED,
        "text-anchor=\"end\"",
        "last · 4W",
    );
    let _ = write!(
        s,
        "<line x1=\"{x0}\" y1=\"{}\" x2=\"{x1}\" y2=\"{}\" stroke=\"{BORDER}\"/>",
        y0 + 32.0,
        y0 + 32.0
    );
    let mut y = y0 + 58.0;
    let row = |s: &mut String,
               y: f64,
               ticker: &str,
               last: Option<f64>,
               pct: Option<f64>,
               private: bool| {
        *s += &text(
            x0 + 14.0,
            y,
            15.0,
            AMBER,
            "class=\"b\"",
            &format!("${ticker}"),
        );
        if private {
            let _ = write!(
                s,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"58\" height=\"11\" rx=\"2\" fill=\"{BORDER}\"/>",
                x1 - 160.0,
                y - 10.0
            );
            *s += &text(x1 - 14.0, y, 11.0, MUTED, "text-anchor=\"end\"", "private");
            return;
        }
        let last = last.map(fmt_k).unwrap_or_else(|| "—".into());
        *s += &text(x1 - 92.0, y, 14.0, BRIGHT, "text-anchor=\"end\"", &last);
        match pct {
            Some(p) => {
                *s += &text(
                    x1 - 14.0,
                    y,
                    12.5,
                    move_color(p),
                    "text-anchor=\"end\"",
                    &format!("{} {}", arrow(p), fmt_pct(p)),
                )
            }
            None => *s += &text(x1 - 14.0, y, 12.5, MUTED, "text-anchor=\"end\"", "—"),
        }
    };
    for p in &v.positions {
        row(&mut s, y, &p.p.ticker, p.last, p.pct4, p.p.private);
        y += 32.0;
    }
    let _ = write!(
        s,
        "<line x1=\"{}\" y1=\"{:.1}\" x2=\"{}\" y2=\"{:.1}\" stroke=\"{BORDER}\" stroke-dasharray=\"2 3\"/>",
        x0 + 14.0,
        y - 20.0,
        x1 - 14.0,
        y - 20.0
    );
    row(
        &mut s,
        y + 2.0,
        "JJX",
        v.composite.last().map(|c| c.close),
        v.composite_pct4,
        false,
    );
    s += &text(
        x0 + 14.0,
        y0 + h - 12.0,
        10.5,
        MUTED,
        "",
        "price = lines, all files",
    );
    s
}

/// Infinite marquee: two identical runs, each forced to an exact width with
/// `textLength`, translated left by one run width.
fn tape(v: &View) -> (String, String) {
    let mut segs: Vec<(String, &'static str)> = Vec::new();
    let sep = |segs: &mut Vec<(String, &'static str)>| segs.push(("   ·   ".into(), BORDER));
    for p in &v.positions {
        segs.push((format!("${} ", p.p.ticker), AMBER));
        if p.p.private {
            segs.push(("PRIVATE".into(), MUTED));
        } else {
            segs.push((p.last.map(fmt_k).unwrap_or_else(|| "—".into()), BRIGHT));
            if let Some(pc) = p.pct4 {
                segs.push((format!(" {} {}", arrow(pc), fmt_pct(pc)), move_color(pc)));
            }
        }
        sep(&mut segs);
    }
    if let Some(c) = v.composite.last() {
        segs.push(("$JJX ".into(), AMBER));
        segs.push((fmt_k(c.close), BRIGHT));
        if let Some(pc) = v.composite_pct4 {
            segs.push((format!(" {} {}", arrow(pc), fmt_pct(pc)), move_color(pc)));
        }
        sep(&mut segs);
    }
    if let Some(n) = v.contrib_total {
        segs.push(("CONTRIB ".into(), AMBER));
        segs.push((format!("{}/1Y", fmt_int(n)), BRIGHT));
        sep(&mut segs);
    }
    if let Some(prs) = v.prs_total() {
        segs.push(("PRs MERGED ".into(), AMBER));
        segs.push((prs, BRIGHT));
        sep(&mut segs);
    }
    segs.push((
        v.market
            .label()
            .split(" · ")
            .next()
            .unwrap_or("")
            .to_string(),
        if v.market.is_open() { UP } else { MUTED },
    ));
    sep(&mut segs);
    segs.push(("TICK ".into(), AMBER));
    segs.push((v.now.format("%Y-%m-%d %H:%M UTC").to_string(), TEXT));
    sep(&mut segs);

    let chars: usize = segs.iter().map(|s| s.0.chars().count()).sum();
    let unit = chars as f64 * CW * TAPE_SIZE;
    let reps = (W / unit).ceil().max(1.0) as usize;
    let run = unit * reps as f64;
    let mut spans = String::new();
    for _ in 0..reps {
        for (t, c) in &segs {
            let _ = write!(spans, "<tspan fill=\"{c}\">{}</tspan>", esc(t));
        }
    }
    let y = H - 16.0;
    let mut s = String::new();
    let _ = write!(
        s,
        "<rect x=\"0\" y=\"{}\" width=\"{W}\" height=\"44\" fill=\"{PANEL}\"/><line x1=\"0\" y1=\"{}\" x2=\"{W}\" y2=\"{}\" stroke=\"{BORDER}\"/>\
         <g class=\"tp\">",
        H - 44.0,
        H - 44.0,
        H - 44.0
    );
    for x in [0.0, run] {
        let _ = write!(
            s,
            "<text x=\"{x:.1}\" y=\"{y}\" font-size=\"{TAPE_SIZE}\" textLength=\"{run:.1}\" lengthAdjust=\"spacing\" xml:space=\"preserve\">{spans}</text>"
        );
    }
    s += "</g>";
    let secs = run / 38.0;
    let css = format!(
        "@keyframes tape{{to{{transform:translate(-{run:.1}px,0px)}}}}.tp{{animation:tape {secs:.1}s linear infinite}}"
    );
    (s, css)
}
