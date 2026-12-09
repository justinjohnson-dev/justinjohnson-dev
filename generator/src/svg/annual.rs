//! "FORM 10-LOC": the annual report as a printed document. Deliberately the
//! opposite of the terminal: paper, ink, serif, accounting conventions.

use std::fmt::Write as _;

use chrono::{DateTime, Datelike};

use super::{esc, fmt_int, fmt_k, lang_color, wrap};
use crate::annual::Report;
use crate::model::AnnualCopy;

const W: f64 = 900.0;
const L: f64 = 48.0;
const R: f64 = 852.0;
const PAPER: &str = "#f4efe4";
const INK: &str = "#1c1a17";
const FADED: &str = "#6b6458";
const RULE: &str = "#cfc6b2";
const LOSS: &str = "#a8322d";
const GAIN: &str = "#1f6f3c";
const SERIF: &str = "Charter,'Bitstream Charter','Iowan Old Style',Palatino,'Palatino Linotype',Georgia,'Times New Roman',serif";

/// Accounting style: losses in parentheses.
pub fn acct(n: i64) -> String {
    if n < 0 {
        format!("({})", fmt_int(n.unsigned_abs()))
    } else {
        fmt_int(n as u64)
    }
}

fn serif(x: f64, y: f64, size: f64, fill: &str, attrs: &str, body: &str) -> String {
    format!(
        "<text class=\"s\" x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"{size}\" fill=\"{fill}\" {attrs}>{}</text>",
        esc(body)
    )
}

fn mono(x: f64, y: f64, size: f64, fill: &str, attrs: &str, body: &str) -> String {
    format!(
        "<text x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"{size}\" fill=\"{fill}\" {attrs}>{}</text>",
        esc(body)
    )
}

fn rule(y: f64, width: f64, color: &str) -> String {
    format!(
        "<line x1=\"{L}\" y1=\"{y:.1}\" x2=\"{R}\" y2=\"{y:.1}\" stroke=\"{color}\" stroke-width=\"{width}\"/>"
    )
}

fn heading(y: f64, title: &str) -> String {
    let mut s = serif(
        L,
        y,
        11.5,
        INK,
        "font-weight=\"700\" letter-spacing=\"2.5\"",
        title,
    );
    s += &rule(y + 8.0, 0.8, INK);
    s
}

fn week_of(unix: i64) -> String {
    DateTime::from_timestamp(unix, 0)
        .map(|d| d.format("%b %-d").to_string())
        .unwrap_or_default()
}

fn plus(rounded: bool) -> &'static str {
    if rounded { "+" } else { "" }
}

pub fn alt(r: &Report) -> String {
    format!(
        "Annual report, fiscal year {}{}: {} contributions, {} lines shipped, {} lines retired, {}{} pull requests merged.",
        r.year,
        if r.is_final {
            ""
        } else {
            " (preliminary, year to date)"
        },
        fmt_int(r.contributions),
        fmt_int(r.lines_added as u64),
        acct(-r.lines_deleted),
        fmt_int(r.prs_merged),
        plus(r.prs_rounded)
    )
}

pub fn render(r: &Report, copy: &AnnualCopy) -> String {
    let mut b = String::new();

    // Masthead.
    b += &mono(L, 52.0, 13.0, INK, "class=\"b\"", "$JJDEV");
    b += &serif(
        W / 2.0,
        52.0,
        13.0,
        INK,
        "text-anchor=\"middle\" letter-spacing=\"6\"",
        "ANNUAL REPORT",
    );
    b += &mono(R, 52.0, 13.0, INK, "text-anchor=\"end\"", "FORM 10-LOC");
    b += &rule(64.0, 2.0, INK);
    b += &rule(68.5, 0.7, INK);
    b += &serif(
        L,
        122.0,
        44.0,
        INK,
        "font-weight=\"700\"",
        &format!("Fiscal Year {}", r.year),
    );
    let sub = if r.is_final {
        format!("For the fiscal year ended December 31, {}", r.year)
    } else {
        format!(
            "For the year to date through {}",
            r.through.format("%B %-d, %Y")
        )
    };
    b += &serif(L, 150.0, 15.0, FADED, "font-style=\"italic\"", &sub);
    b += &stamp(r);

    // Letter.
    let mut y = 196.0;
    b += &heading(y, "LETTER TO SHAREHOLDERS");
    y += 34.0;
    for line in wrap(&copy.letter, 116) {
        b += &serif(L, y, 15.0, INK, "font-style=\"italic\"", &line);
        y += 22.0;
    }
    b += &serif(
        R,
        y + 2.0,
        13.0,
        FADED,
        "text-anchor=\"end\"",
        &format!("— {}", copy.signature),
    );
    y += 44.0;

    // Financial highlights + cumulative chart.
    b += &heading(y, "FINANCIAL HIGHLIGHTS");
    y += 34.0;
    let rows: [(&str, String, &str); 7] = [
        ("Contributions", fmt_int(r.contributions), INK),
        ("Lines shipped", fmt_int(r.lines_added.max(0) as u64), INK),
        ("Lines retired", acct(-r.lines_deleted), LOSS),
        (
            "Net lines",
            acct(r.lines_added - r.lines_deleted),
            if r.lines_added >= r.lines_deleted {
                GAIN
            } else {
                LOSS
            },
        ),
        (
            "Pull requests merged",
            format!("{}{}", fmt_int(r.prs_merged), plus(r.prs_rounded)),
            INK,
        ),
        ("Longest streak", format!("{} days", r.longest_streak), INK),
        (
            "Active weeks",
            format!("{} of {}", r.active_weeks, r.weeks_elapsed),
            INK,
        ),
    ];
    let top = y;
    for (label, value, color) in &rows {
        b += &serif(L, y, 14.5, INK, "", label);
        b += &mono(420.0, y, 14.0, color, "text-anchor=\"end\"", value);
        let _ = write!(
            b,
            "<line x1=\"{L}\" y1=\"{:.1}\" x2=\"420\" y2=\"{:.1}\" stroke=\"{RULE}\" stroke-dasharray=\"1 3\"/>",
            y + 9.0,
            y + 9.0
        );
        y += 27.0;
    }
    b += &cumulative(r, 470.0, top - 14.0, R, y - 18.0);
    y += 22.0;

    // Segment results.
    b += &heading(y, "SEGMENT RESULTS");
    y += 30.0;
    let cols: [(&str, f64, &str); 7] = [
        ("Segment", L, "start"),
        ("Listed", 150.0, "start"),
        ("Lines shipped", 380.0, "end"),
        ("Lines retired", 500.0, "end"),
        ("Net lines", 605.0, "end"),
        ("PRs merged", 705.0, "end"),
        ("Primary language", 730.0, "start"),
    ];
    for (h, x, anchor) in cols {
        b += &serif(
            x,
            y,
            11.5,
            FADED,
            &format!("text-anchor=\"{anchor}\" font-weight=\"700\""),
            h,
        );
    }
    b += &rule(y + 8.0, 0.8, INK);
    y += 28.0;
    for s in &r.segments {
        let nd = "n/d¹";
        let listed = if s.private {
            nd.to_string()
        } else {
            s.listed
                .map(|d| {
                    if d.year() == r.year {
                        d.format("%b").to_string()
                    } else {
                        format!("pre-{}", r.year)
                    }
                })
                .unwrap_or_else(|| "—".into())
        };
        let (a, d) = (s.lines_added, s.lines_deleted);
        let cells: [(String, f64, &str, &str); 7] = [
            (format!("${}", s.ticker), L, "start", INK),
            (listed, 150.0, "start", FADED),
            (a.map(acct).unwrap_or_else(|| nd.into()), 380.0, "end", INK),
            (
                d.map(|d| acct(-d)).unwrap_or_else(|| nd.into()),
                500.0,
                "end",
                if d.is_some() { LOSS } else { INK },
            ),
            (
                a.zip(d)
                    .map(|(a, d)| acct(a - d))
                    .unwrap_or_else(|| nd.into()),
                605.0,
                "end",
                INK,
            ),
            (
                format!("{}{}", fmt_int(s.prs_merged), plus(s.rounded)),
                705.0,
                "end",
                INK,
            ),
            (
                s.primary_language.clone().unwrap_or_else(|| "—".into()),
                730.0,
                "start",
                FADED,
            ),
        ];
        for (i, (text, x, anchor, color)) in cells.iter().enumerate() {
            let weight = if i == 0 { " class=\"b\"" } else { "" };
            b += &mono(
                *x,
                y,
                13.0,
                color,
                &format!("text-anchor=\"{anchor}\"{weight}"),
                text,
            );
        }
        y += 24.0;
    }
    // Totals with a single rule above and the accountant's double rule below.
    let _ = write!(
        b,
        "<line x1=\"300\" y1=\"{:.1}\" x2=\"705\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-width=\".8\"/>",
        y - 15.0,
        y - 15.0
    );
    b += &serif(
        L,
        y + 2.0,
        13.0,
        INK,
        "font-weight=\"700\"",
        "Total, all segments",
    );
    b += &mono(
        380.0,
        y + 2.0,
        13.0,
        INK,
        "text-anchor=\"end\" class=\"b\"",
        &acct(r.lines_added),
    );
    b += &mono(
        500.0,
        y + 2.0,
        13.0,
        LOSS,
        "text-anchor=\"end\" class=\"b\"",
        &acct(-r.lines_deleted),
    );
    b += &mono(
        605.0,
        y + 2.0,
        13.0,
        INK,
        "text-anchor=\"end\" class=\"b\"",
        &acct(r.lines_added - r.lines_deleted),
    );
    b += &mono(
        705.0,
        y + 2.0,
        13.0,
        INK,
        "text-anchor=\"end\" class=\"b\"",
        &format!("{}{}", fmt_int(r.prs_merged), plus(r.prs_rounded)),
    );
    for dy in [9.0, 12.0] {
        let _ = write!(
            b,
            "<line x1=\"300\" y1=\"{:.1}\" x2=\"705\" y2=\"{:.1}\" stroke=\"{INK}\" stroke-width=\".8\"/>",
            y + dy,
            y + dy
        );
    }
    y += 50.0;

    // Notable events: public segments only.
    b += &heading(y, "NOTABLE EVENTS");
    y += 30.0;
    let mut events = Vec::new();
    if let Some(h) = &r.best_week {
        events.push(format!(
            "Strongest week: {} lines shipped in ${}, week of {}.",
            fmt_int(h.lines as u64),
            h.ticker,
            week_of(h.week)
        ));
    }
    if let Some(h) = &r.largest_restructuring {
        events.push(format!(
            "Largest restructuring charge: {} lines retired in ${}, week of {}.",
            acct(-h.lines),
            h.ticker,
            week_of(h.week)
        ));
    }
    let mut listings: Vec<(Option<chrono::NaiveDate>, String)> = r
        .segments
        .iter()
        .filter(|s| s.private || s.listed.is_some_and(|d| d.year() == r.year))
        .map(|s| {
            (
                s.listed,
                if s.private {
                    format!("${} (undisclosed)", s.ticker)
                } else {
                    format!("${} ({})", s.ticker, s.listed.unwrap().format("%B"))
                },
            )
        })
        .collect();
    listings.sort_by_key(|(d, _)| d.map_or(i64::MAX, |d| d.num_days_from_ce() as i64));
    if !listings.is_empty() {
        events.push(format!(
            "New listings: {}.",
            listings
                .into_iter()
                .map(|l| l.1)
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    for e in &events {
        b += &serif(L, y, 14.5, INK, "", "■");
        b += &serif(L + 18.0, y, 14.5, INK, "", e);
        y += 24.0;
    }
    y += 22.0;

    // Revenue by language.
    b += &heading(y, "REVENUE BY LANGUAGE (BYTES OF SOURCE)");
    y += 24.0;
    let total: u64 = r.languages.iter().map(|l| l.1).sum();
    if total > 0 {
        let _ = write!(
            b,
            "<clipPath id=\"lb\"><rect x=\"{L}\" y=\"{y}\" width=\"{}\" height=\"12\" rx=\"2\"/></clipPath><g clip-path=\"url(#lb)\">",
            R - L
        );
        let mut x = L;
        for (name, bytes) in &r.languages {
            let w = *bytes as f64 / total as f64 * (R - L);
            let _ = write!(
                b,
                "<rect x=\"{x:.2}\" y=\"{y}\" width=\"{:.2}\" height=\"12\" fill=\"{}\"/>",
                w + 0.5,
                lang_color(name)
            );
            x += w;
        }
        b += "</g>";
        let mut lx = L;
        for (name, bytes) in r.languages.iter().take(6) {
            let share = *bytes as f64 / total as f64 * 100.0;
            if share < 0.5 {
                break;
            }
            let label = format!("{name} {share:.1}%");
            let _ = write!(
                b,
                "<rect x=\"{lx:.1}\" y=\"{:.1}\" width=\"9\" height=\"9\" fill=\"{}\"/>",
                y + 22.0,
                lang_color(name)
            );
            b += &mono(lx + 14.0, y + 30.5, 11.5, FADED, "", &label);
            lx += 14.0 + super::text_w(&label, 11.5) + 22.0;
        }
        y += 52.0;
    }

    // Footnotes.
    b += &rule(y, 0.8, INK);
    y += 20.0;
    let notes = [
        "¹ Private segment: counts and yearly line totals, rounded down; no dates or weekly figures are disclosed.",
        "Lines count every file except lockfiles. $OTHER combines every repo without a row of its own.",
        "Forward-looking statements: none of this is financial advice. Past commits do not guarantee future commits.",
    ];
    for n in notes {
        b += &serif(L, y, 11.0, FADED, "", n);
        y += 16.0;
    }
    let h = y + 34.0;

    let css = format!(
        "@keyframes stamp{{from{{opacity:0;transform:scale(1.7)}}}}\
         .stamp{{transform-box:fill-box;transform-origin:center;animation:stamp .45s cubic-bezier(.2,1.5,.4,1) .7s both}}\
         @keyframes draw{{from{{stroke-dashoffset:1}}to{{stroke-dashoffset:0}}}}\
         .cum{{stroke-dasharray:1;animation:draw 2s ease-out .3s both}}\
         @media (prefers-reduced-motion:reduce){{.stamp,.cum{{animation:none}}}}\
         .s{{font-family:{SERIF}}}"
    );
    let mut svg = super::open(W, h, &alt(r), &css);
    let _ = write!(
        svg,
        "<rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"6\" fill=\"{PAPER}\" stroke=\"#d9d0bd\"/>\
         <rect x=\"18\" y=\"18\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"{INK}\" stroke-width=\"1.2\"/>\
         <rect x=\"22\" y=\"22\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"{INK}\" stroke-width=\".5\"/>",
        W - 1.0,
        h - 1.0,
        W - 36.0,
        h - 36.0,
        W - 44.0,
        h - 44.0
    );
    svg += &b;
    svg += "</svg>";
    svg
}

fn stamp(r: &Report) -> String {
    let (color, big, small) = if r.is_final {
        (
            GAIN,
            "AUDITED BY CI".to_string(),
            format!("FINAL · FY{}", r.year),
        )
    } else {
        (
            LOSS,
            "PRELIMINARY".to_string(),
            "UNAUDITED · YEAR TO DATE".to_string(),
        )
    };
    let (cx, cy) = (742.0, 122.0);
    format!(
        "<g transform=\"rotate(-8 {cx} {cy})\" opacity=\".86\"><g class=\"stamp\">\
         <rect x=\"{:.1}\" y=\"{:.1}\" width=\"200\" height=\"58\" rx=\"6\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2.6\"/>\
         <rect x=\"{:.1}\" y=\"{:.1}\" width=\"192\" height=\"50\" rx=\"4\" fill=\"none\" stroke=\"{color}\" stroke-width=\"1\"/>\
         {}{}</g></g>",
        cx - 100.0,
        cy - 29.0,
        cx - 96.0,
        cy - 25.0,
        mono(
            cx,
            cy + 3.0,
            18.0,
            color,
            "text-anchor=\"middle\" class=\"b\" letter-spacing=\"2\"",
            &big
        ),
        mono(
            cx,
            cy + 19.0,
            9.5,
            color,
            "text-anchor=\"middle\" letter-spacing=\"1.5\"",
            &small
        ),
    )
}

/// Running net lines across the year, with month initials along the base.
fn cumulative(r: &Report, x0: f64, y0: f64, x1: f64, y1: f64) -> String {
    let mut s = serif(
        x0,
        y0,
        12.0,
        FADED,
        "font-style=\"italic\"",
        &format!("Cumulative net lines, public segments, FY{}", r.year),
    );
    let (py0, py1) = (y0 + 18.0, y1 - 18.0);
    let _ = write!(
        s,
        "<line x1=\"{x0}\" y1=\"{py1:.1}\" x2=\"{x1}\" y2=\"{py1:.1}\" stroke=\"{INK}\" stroke-width=\".8\"/>"
    );
    for (i, m) in ["J", "F", "M", "A", "M", "J", "J", "A", "S", "O", "N", "D"]
        .iter()
        .enumerate()
    {
        let x = x0 + (i as f64 + 0.5) / 12.0 * (x1 - x0);
        s += &mono(x, y1, 10.0, FADED, "text-anchor=\"middle\"", m);
    }
    if r.cumulative.is_empty() {
        return s;
    }
    let max = r.cumulative.iter().map(|c| c.1).max().unwrap_or(0).max(1) as f64;
    let min = r.cumulative.iter().map(|c| c.1).min().unwrap_or(0).min(0) as f64;
    // x by fraction of the calendar year so a year-to-date line stops where today is.
    let year_start = chrono::NaiveDate::from_ymd_opt(r.year, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc()
        .timestamp() as f64;
    let year_len = 365.25 * 86_400.0;
    let px = |t: i64| {
        x0 + ((t as f64 + 3.5 * 86_400.0 - year_start) / year_len).clamp(0.0, 1.0) * (x1 - x0)
    };
    let py = |v: i64| py1 - (v as f64 - min) / (max - min).max(1.0) * (py1 - py0);
    let pts: Vec<String> = r
        .cumulative
        .iter()
        .map(|(t, v)| format!("{:.1},{:.1}", px(*t), py(*v)))
        .collect();
    let (fx, lx) = (px(r.cumulative[0].0), px(r.cumulative.last().unwrap().0));
    let _ = write!(
        s,
        "<polygon points=\"{fx:.1},{py1:.1} {} {lx:.1},{py1:.1}\" fill=\"{GAIN}\" fill-opacity=\".12\"/>\
         <polyline class=\"cum\" pathLength=\"1\" points=\"{}\" fill=\"none\" stroke=\"{GAIN}\" stroke-width=\"2\" stroke-linejoin=\"round\"/>",
        pts.join(" "),
        pts.join(" ")
    );
    let last = r.cumulative.last().unwrap().1;
    s += &mono(
        lx.min(x1 - 4.0),
        py(last) - 8.0,
        11.0,
        GAIN,
        "text-anchor=\"end\" class=\"b\"",
        &fmt_k(last as f64),
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounting_parentheses() {
        assert_eq!(acct(-64_806), "(64,806)");
        assert_eq!(acct(348_812), "348,812");
        assert_eq!(acct(0), "0");
    }
}
