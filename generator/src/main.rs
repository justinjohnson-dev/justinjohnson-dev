//! `ticker`: renders the $JJDEV terminal profile README.
//!
//! Inputs, all in the repo: `content.toml` (copy), `data/feeds/*.json`
//! (aggregates pushed by each private repo) and `data/calendar.json` (the
//! public contribution calendar, refreshed by `fetch`). Outputs: SVGs under
//! `assets/`, the `<!--TICK-->` block in README.md and the `<!--ANNUAL-->` and
//! `<!--REPORTS-->` blocks in docs/reports.md. `fetch` also freezes last
//! year's annual report.
//!
//! Usage: ticker [all|fetch|render] [--root DIR] [--now RFC3339]

mod annual;
mod calendar;
mod market;
mod model;
mod readme;
mod series;
mod svg;
mod treemap;
mod view;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Datelike, NaiveDate, Utc};

const REPORTS_PAGE: &str = "docs/reports.md";

fn main() -> Result<()> {
    let mut cmd = "all".to_string();
    let mut root = PathBuf::from(".");
    let mut now = Utc::now();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--root" => root = PathBuf::from(args.next().context("--root needs a path")?),
            "--now" => {
                now = DateTime::parse_from_rfc3339(&args.next().context("--now needs a time")?)
                    .context("--now must be RFC 3339")?
                    .with_timezone(&Utc)
            }
            "all" | "fetch" | "render" => cmd = a,
            other => bail!("unknown argument {other}"),
        }
    }
    let content = model::load_content(&root)?;
    if cmd != "render" {
        let token = token();
        fetch(&root, &content.profile.login, token.as_deref());
        finalize_annual(&root, &content, now, token.as_deref());
    }
    if cmd != "fetch" {
        render(&root, &content, now)?;
    }
    Ok(())
}

fn token() -> Option<String> {
    ["GITHUB_TOKEN", "GH_TOKEN"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find(|t| !t.trim().is_empty())
}

/// Never fails the run: on any error the committed calendar stays in place.
fn fetch(root: &Path, login: &str, token: Option<&str>) {
    let Some(token) = token else {
        eprintln!("warn: calendar: no token, keeping last snapshot");
        return;
    };
    match calendar::fetch(login, token) {
        Ok(cal) => match model::save_calendar(root, &cal) {
            Ok(()) => eprintln!("calendar: {} contributions", cal.total),
            Err(e) => eprintln!("warn: calendar: could not save ({e})"),
        },
        Err(e) => eprintln!("warn: calendar: {e}, keeping last snapshot"),
    }
}

fn load_feeds(root: &Path, content: &model::Content) -> Vec<Option<model::Feed>> {
    content
        .positions
        .iter()
        .map(|p| {
            let f = model::load_feed(root, &p.key);
            if f.is_none() {
                eprintln!("warn: no feed for ${}", p.ticker);
            }
            f
        })
        .collect()
}

/// On the first run of a new year, freeze last year's report. Needs a
/// calendar covering the whole year: a ranged fetch, or the local snapshot if
/// it already spans Jan 1 to Dec 31. Otherwise it waits for the next run.
/// Run it early in January: lifetime totals are read at freeze time.
fn finalize_annual(root: &Path, content: &model::Content, now: DateTime<Utc>, token: Option<&str>) {
    let Some(copy) = &content.annual else { return };
    let year = now.year() - 1;
    if year < copy.first_year || annual::path(root, year).exists() {
        return;
    }
    let jan1 = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
    let dec31 = NaiveDate::from_ymd_opt(year, 12, 31).unwrap();
    let range = (
        jan1.and_hms_opt(0, 0, 0).unwrap().and_utc(),
        dec31.and_hms_opt(23, 59, 59).unwrap().and_utc(),
    );
    let fetched =
        token.and_then(
            |t| match calendar::fetch_window(&content.profile.login, t, Some(range)) {
                Ok(c) => Some(c.days),
                Err(e) => {
                    eprintln!("warn: annual: calendar for {year}: {e}");
                    None
                }
            },
        );
    let days = fetched.or_else(|| {
        model::load_calendar(root)
            .filter(|c| c.days.iter().any(|d| d.0 == jan1) && c.days.iter().any(|d| d.0 == dec31))
            .map(|c| c.days)
    });
    let Some(days) = days else {
        eprintln!("warn: annual: no complete calendar for {year} yet; will retry next run");
        return;
    };
    let feeds = load_feeds(root, content);
    let prior = annual::load(root, year - 1);
    let inputs = annual::Inputs {
        content,
        feeds: &feeds,
        days: &days,
        prior: prior.as_ref(),
    };
    let report = annual::compute(&inputs, year, dec31, true);
    match annual::save(root, &report) {
        Ok(()) => eprintln!("annual: FY{year} finalized"),
        Err(e) => eprintln!("warn: annual: could not save FY{year} ({e})"),
    }
}

/// Renders frozen reports, the December preliminary, and the blocks on the
/// reports page (`REPORTS_PAGE`, one directory below the repo root).
fn render_annual(
    root: &Path,
    content: &model::Content,
    feeds: &[Option<model::Feed>],
    cal: Option<&model::Calendar>,
    now: DateTime<Utc>,
    mut doc: String,
) -> Result<String> {
    let Some(copy) = &content.annual else {
        return Ok(doc);
    };
    let today = now.date_naive();
    let finals = annual::finals(root, copy.first_year, today.year());
    for y in &finals {
        if let Some(r) = annual::load(root, *y) {
            write(
                root,
                &format!("assets/annual/{y}.svg"),
                &svg::annual::render(&r, copy),
            )?;
        }
    }
    let mut pinned = String::new();
    if let Some((year, is_final)) = annual::pinned(today, copy.first_year, &finals) {
        let report = if is_final {
            annual::load(root, year)
        } else {
            let days = cal.map(|c| c.days.as_slice()).unwrap_or_default();
            let prior = annual::load(root, year - 1);
            let inputs = annual::Inputs {
                content,
                feeds,
                days,
                prior: prior.as_ref(),
            };
            let r = annual::compute(&inputs, year, today, false);
            write(
                root,
                &format!("assets/annual/{year}.svg"),
                &svg::annual::render(&r, copy),
            )?;
            Some(r)
        };
        if let Some(r) = report {
            pinned = format!(
                "\n\n<img src=\"../assets/annual/{year}.svg\" width=\"100%\" alt=\"{}\">\n\n",
                svg::esc(&svg::annual::alt(&r))
            );
        }
    }
    let mut archive = String::new();
    if !finals.is_empty() {
        archive += "\n\n<details>\n<summary><samp>annual reports</samp></summary>\n<br>\n\n";
        for y in &finals {
            archive += &format!("- [Fiscal year {y}](../assets/annual/{y}.svg)\n");
        }
        archive += "\n</details>\n\n";
    }
    for (name, body) in [("ANNUAL", pinned), ("REPORTS", archive)] {
        match readme::replace_block(&doc, name, &body) {
            Some(d) => doc = d,
            None => eprintln!("warn: {REPORTS_PAGE} has no <!--{name}--> block"),
        }
    }
    Ok(doc)
}

fn render(root: &Path, content: &model::Content, now: DateTime<Utc>) -> Result<()> {
    let feeds = load_feeds(root, content);
    let cal = model::load_calendar(root);
    let v = view::View::build(content, feeds.clone(), cal.as_ref(), now);

    write(root, "assets/hero.svg", &svg::hero::render(&v))?;
    for pv in &v.positions {
        write(
            root,
            &format!("assets/positions/{}.svg", pv.p.key),
            &svg::card::render(pv),
        )?;
    }
    write(root, "assets/chart.svg", &svg::chart::render(&v))?;
    write(root, "assets/heatmap.svg", &svg::heatmap::render(&v))?;
    write(root, "assets/arch/hrns.svg", &svg::arch::harness())?;
    write(root, "assets/arch/opti.svg", &svg::arch::desk())?;

    let readme_path = root.join("README.md");
    let doc = std::fs::read_to_string(&readme_path).context("reading README.md")?;
    let stamp = now.format("%Y-%m-%d %H:%M UTC").to_string();
    let doc = readme::replace_block(&doc, "TICK", &stamp)
        .context("README.md is missing <!--TICK--><!--/TICK-->")?;
    std::fs::write(&readme_path, doc)?;

    let reports_path = root.join(REPORTS_PAGE);
    match std::fs::read_to_string(&reports_path) {
        Ok(page) => {
            let page = render_annual(root, content, &feeds, cal.as_ref(), now, page)?;
            std::fs::write(&reports_path, page)?;
        }
        Err(e) => eprintln!("warn: {REPORTS_PAGE}: {e}; annual report not linked"),
    }

    let label = format!(
        "{} · {}",
        if v.market.is_open() {
            "market open"
        } else {
            "market closed"
        },
        now.format("%Y-%m-%d %H:%M UTC")
    );
    if let Ok(out) = std::env::var("GITHUB_OUTPUT") {
        use std::io::Write as _;
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(out)?;
        writeln!(f, "label={label}")?;
    }
    eprintln!("rendered: {label}");
    Ok(())
}

fn write(root: &Path, rel: &str, body: &str) -> Result<()> {
    let path = root.join(rel);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, body).with_context(|| format!("writing {rel}"))
}
