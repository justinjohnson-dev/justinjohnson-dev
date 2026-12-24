//! Static "how it works" diagrams. Copy here is public: keep it to
//! architecture, never parameters, thresholds, results or account details.

use std::fmt::Write as _;

use super::*;

struct Node<'a> {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    title: &'a str,
    lines: &'a [&'a str],
    color: &'a str,
}

fn node(n: &Node) -> String {
    let mut s = format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"8\" fill=\"{PANEL2}\" stroke=\"{}\" stroke-opacity=\".6\"/>",
        n.x, n.y, n.w, n.h, n.color
    );
    s += &text(
        n.x + 12.0,
        n.y + 22.0,
        13.0,
        n.color,
        "class=\"b\"",
        n.title,
    );
    for (i, l) in n.lines.iter().enumerate() {
        debug_assert!(text_w(l, 11.5) <= n.w - 20.0, "{l} overflows {}", n.title);
        s += &text(
            n.x + 12.0,
            n.y + 42.0 + i as f64 * 17.0,
            11.5,
            TEXT,
            "xml:space=\"preserve\"",
            l,
        );
    }
    s
}

fn marker_defs() -> String {
    let mut s = String::from("<defs>");
    for (id, c) in [("ma", AMBER), ("mg", UP), ("mc", CYAN), ("mm", MUTED)] {
        let _ = write!(
            s,
            "<marker id=\"{id}\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"7\" markerHeight=\"7\" orient=\"auto-start-reverse\"><path d=\"M0,0L10,5L0,10z\" fill=\"{c}\"/></marker>"
        );
    }
    s + "</defs>"
}

fn arrow_line(
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    marker: &str,
    color: &str,
    dashed: bool,
) -> String {
    let dash = if dashed {
        " stroke-dasharray=\"4 3\""
    } else {
        ""
    };
    format!(
        "<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke=\"{color}\" stroke-width=\"1.6\"{dash} marker-end=\"url(#{marker})\"/>"
    )
}

fn frame(w: f64, h: f64, title: &str, body: String) -> String {
    let mut svg = open(w, h, title, "");
    svg += &marker_defs();
    let _ = write!(
        svg,
        "<rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"{PANEL}\" stroke=\"{BORDER}\"/>",
        w - 1.0,
        h - 1.0
    );
    svg += &body;
    svg += "</svg>";
    svg
}

/// $HRNS: the LLM proposes, a deterministic engine disposes.
pub fn harness() -> String {
    let mut b = String::new();
    let _ = write!(
        b,
        "<text x=\"24\" y=\"30\" font-size=\"11\" xml:space=\"preserve\"><tspan fill=\"{AMBER}\" class=\"b\">LLM LOOP</tspan><tspan fill=\"{MUTED}\">  smart · creative · non-deterministic</tspan></text>"
    );
    b += &node(&Node {
        x: 24.0,
        y: 44.0,
        w: 190.0,
        h: 136.0,
        title: "scan funnel",
        lines: &[
            "daily price/volume",
            "  ~11k US tickers",
            "evening options flow",
            "  ~750 chains",
            "cheap math · no LLM",
        ],
        color: CYAN,
    });
    b += &node(&Node {
        x: 284.0,
        y: 44.0,
        w: 260.0,
        h: 136.0,
        title: "agent-core",
        lines: &[
            "LLM research loop",
            "15 tools: news · chains ·",
            "  price history · memory",
            "pgvector memory + skills",
            "subagents · position monitor",
        ],
        color: AMBER,
    });
    b += &node(&Node {
        x: 644.0,
        y: 44.0,
        w: 232.0,
        h: 136.0,
        title: "learning loop",
        lines: &[
            "outcomes score memories",
            "patterns → stored lessons",
            "nightly \"dreaming\" drafts",
            "  new skills",
            "a human approves each one",
        ],
        color: AMBER,
    });
    b += &arrow_line(214.0, 112.0, 282.0, 112.0, "mc", CYAN, false);
    b += &text(
        249.0,
        104.0,
        10.0,
        MUTED,
        "text-anchor=\"middle\"",
        "candidates",
    );
    b += &arrow_line(644.0, 112.0, 546.0, 112.0, "ma", AMBER, false);
    b += &text(
        594.0,
        104.0,
        10.0,
        MUTED,
        "text-anchor=\"middle\"",
        "lessons",
    );
    b += &text(
        594.0,
        128.0,
        10.0,
        MUTED,
        "text-anchor=\"middle\"",
        "+ skills",
    );

    // The one bridge between the loops.
    b += &arrow_line(414.0, 180.0, 414.0, 252.0, "ma", AMBER, false);
    b += &text(426.0, 204.0, 11.0, AMBER, "class=\"b\"", "propose_order()");
    b += &text(426.0, 219.0, 10.0, MUTED, "", "thesis + exit plan required");
    b += &text(426.0, 233.0, 10.0, MUTED, "", "the only tool that can act");

    let _ = write!(
        b,
        "<text x=\"24\" y=\"240\" font-size=\"11\" xml:space=\"preserve\"><tspan fill=\"{UP}\" class=\"b\">EXECUTION LOOP</tspan><tspan fill=\"{MUTED}\">  dumb · deterministic · no LLM, ever</tspan></text>"
    );
    b += &node(&Node {
        x: 24.0,
        y: 254.0,
        w: 190.0,
        h: 136.0,
        title: "eval",
        lines: &[
            "shadow mode by default",
            "scored vs baselines",
            "decision replay",
        ],
        color: MUTED,
    });
    b += &node(&Node {
        x: 284.0,
        y: 254.0,
        w: 260.0,
        h: 136.0,
        title: "trading-core",
        lines: &[
            "10 risk gates",
            "kill switch",
            "optional human approval",
            "order state machine",
            "crash recovery · order reaper",
        ],
        color: UP,
    });
    b += &node(&Node {
        x: 644.0,
        y: 254.0,
        w: 232.0,
        h: 136.0,
        title: "broker-api",
        lines: &[
            "broker-neutral trait",
            "agent sees a read-only view",
            "sim broker (shadow default)",
            "live broker, behind gates",
        ],
        color: UP,
    });
    b += &arrow_line(544.0, 322.0, 642.0, 322.0, "mg", UP, false);
    b += &text(
        594.0,
        314.0,
        10.0,
        MUTED,
        "text-anchor=\"middle\"",
        "approved",
    );
    b += &arrow_line(284.0, 322.0, 216.0, 322.0, "mm", MUTED, true);
    b += &text(250.0, 314.0, 10.0, MUTED, "text-anchor=\"middle\"", "fills");
    b += &arrow_line(760.0, 254.0, 760.0, 182.0, "mg", UP, false);
    b += &text(770.0, 222.0, 10.0, MUTED, "", "outcomes");

    b += &text(
        24.0,
        422.0,
        11.5,
        TEXT,
        "",
        "\"a cheap funnel in front of expensive attention\"",
    );
    b += &text(
        24.0,
        442.0,
        10.5,
        MUTED,
        "",
        "13 crates · ~42.4k lines of Rust · Tokio · axum · sqlx · Postgres + pgvector · Claude / OpenAI",
    );
    frame(
        900.0,
        460.0,
        "$HRNS architecture: a scan funnel feeds an LLM research loop whose only action, propose_order, passes through a deterministic risk engine before any broker",
        b,
    )
}

/// $OPTI: the nightly loop.
pub fn desk() -> String {
    let mut b = String::new();
    let _ = write!(
        b,
        "<text x=\"37\" y=\"28\" font-size=\"11\" xml:space=\"preserve\"><tspan fill=\"{AMBER}\" class=\"b\">NIGHTLY LOOP</tspan><tspan fill=\"{MUTED}\">  every weekday after the 16:00 ET close</tspan></text>"
    );
    let row1 = 44.0;
    let row2 = 184.0;
    let xs = [37.0, 325.0, 613.0];
    let w = 250.0;
    let h = 90.0;
    let top: [(&str, &[&str], &str); 3] = [
        (
            "market close",
            &["final prices", "US stocks + 25 CME futures"],
            CYAN,
        ),
        (
            "scanners",
            &[
                "8 strategies, written rules",
                "math versioned, locked by tests",
            ],
            AMBER,
        ),
        (
            "signals",
            &["my dashboard + Discord", "trade + levels that matter"],
            AMBER,
        ),
    ];
    for (x, (title, lines, color)) in xs.iter().zip(top) {
        b += &node(&Node {
            x: *x,
            y: row1,
            w,
            h,
            title,
            lines,
            color,
        });
    }
    // Row 2 reads right to left.
    let bottom: [(&str, &[&str], &str); 3] = [
        (
            "journal",
            &["strategy vs. my own trades", "live record beside backtests"],
            UP,
        ),
        (
            "trackers",
            &[
                "every position, every night",
                "exits · targets · rolls",
                "earnings dates",
            ],
            UP,
        ),
        (
            "I decide",
            &["take it or pass, note why", "fill at the next open"],
            UP,
        ),
    ];
    for (x, (title, lines, color)) in xs.iter().zip(bottom) {
        b += &node(&Node {
            x: *x,
            y: row2,
            w,
            h,
            title,
            lines,
            color,
        });
    }
    let mid1 = row1 + h / 2.0;
    let mid2 = row2 + h / 2.0;
    b += &arrow_line(287.0, mid1, 323.0, mid1, "ma", AMBER, false);
    b += &arrow_line(575.0, mid1, 611.0, mid1, "ma", AMBER, false);
    b += &arrow_line(738.0, row1 + h, 738.0, row2 - 2.0, "ma", AMBER, false);
    b += &arrow_line(613.0, mid2, 577.0, mid2, "mg", UP, false);
    b += &arrow_line(325.0, mid2, 289.0, mid2, "mg", UP, false);

    let _ = write!(
        b,
        "<rect x=\"37\" y=\"292\" width=\"826\" height=\"28\" rx=\"14\" fill=\"none\" stroke=\"{CYAN}\" stroke-opacity=\".6\" stroke-dasharray=\"4 3\"/>"
    );
    b += &text(
        450.0,
        310.0,
        11.5,
        CYAN,
        "text-anchor=\"middle\"",
        "Claude explains and summarizes. It never picks the trade, and every number comes from code.",
    );
    frame(
        900.0,
        336.0,
        "$OPTI nightly loop: market close, scanners, signals, my decision, nightly trackers, journal. Claude explains; it never picks trades.",
        b,
    )
}
