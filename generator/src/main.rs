//! `ticker`: renders the $JJDEV terminal profile README.
//!
//! Inputs, all in the repo: `content.toml` (copy), `data/feeds/*.json`
//! (aggregates pushed by each repo; one without a position counts toward the
//! totals only) and `data/calendar.json` (the public contribution calendar,
//! refreshed by `fetch`). Outputs: SVGs under
//! `assets/` and the `<!--TICK-->`, `<!--ANNUAL-->` and `<!--REPORTS-->`
//! blocks in README.md. `fetch` also freezes last year's annual report.
//! `render` also writes `data/site.json`, the same numbers for the website;
//! `export` writes only that file (to `--out`) and touches nothing else.
//!
//! Usage: ticker [all|fetch|render|export] [--root DIR] [--now RFC3339] [--out FILE]

mod annual;
mod calendar;
mod export;
mod market;
mod model;
mod readme;
mod series;
mod svg;
mod view;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Datelike, NaiveDate, Utc};

fn main() -> Result<()> {
    let mut cmd = "all".to_string();
    let mut root = PathBuf::from(".");
    let mut now = Utc::now();
    let mut out = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--root" => root = PathBuf::from(args.next().context("--root needs a path")?),
            "--now" => {
                now = DateTime::parse_from_rfc3339(&args.next().context("--now needs a time")?)
                    .context("--now must be RFC 3339")?
                    .with_timezone(&Utc)
            }
            "--out" => out = Some(PathBuf::from(args.next().context("--out needs a path")?)),
            "all" | "fetch" | "render" | "export" => cmd = a,
            other => bail!("unknown argument {other}"),
        }
    }
    if out.is_some() && cmd != "export" {
        bail!("--out only applies to export");
    }
    let content = model::load_content(&root)?;
    if cmd == "export" {
        let path = out.unwrap_or_else(|| root.join(export::PATH));
        let feeds = load_feeds(&root, &content);
        let others = load_others(&root, &content);
        let cal = model::load_calendar(&root);
        export::save(
            &path,
            &export::build(&root, &content, &feeds, &others, cal.as_ref(), now),
        )?;
        eprintln!("exported: {}", path.display());
        return Ok(());
    }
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

/// Feeds in `data/feeds` that no position claims.
fn load_others(root: &Path, content: &model::Content) -> Vec<model::Feed> {
    let claimed: Vec<&str> = content.positions.iter().map(|p| p.key.as_str()).collect();
    model::load_other_feeds(root, &claimed)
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
    let others = load_others(root, content);
    let prior = annual::load(root, year - 1);
    let inputs = annual::Inputs {
        content,
        feeds: &feeds,
        others: &others,
        days: &days,
        prior: prior.as_ref(),
    };
    let report = annual::compute(&inputs, year, dec31, true);
    match annual::save(root, &report) {
        Ok(()) => eprintln!("annual: FY{year} finalized"),
        Err(e) => eprintln!("warn: annual: could not save FY{year} ({e})"),
    }
}

/// Renders frozen reports, the December preliminary, and the README blocks.
fn render_annual(
    root: &Path,
    content: &model::Content,
    feeds: &[Option<model::Feed>],
    others: &[model::Feed],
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
                others,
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
                "\n\n<img src=\"assets/annual/{year}.svg\" width=\"100%\" alt=\"{}\">\n\n",
                svg::esc(&svg::annual::alt(&r))
            );
        }
    }
    let mut archive = String::new();
    if !finals.is_empty() {
        archive += "\n\n<details>\n<summary><samp>annual reports</samp></summary>\n<br>\n\n";
        for y in &finals {
            archive += &format!("- [Fiscal year {y}](assets/annual/{y}.svg)\n");
        }
        archive += "\n</details>\n\n";
    }
    for (name, body) in [("ANNUAL", pinned), ("REPORTS", archive)] {
        match readme::replace_block(&doc, name, &body) {
            Some(d) => doc = d,
            None => eprintln!("warn: README.md has no <!--{name}--> block"),
        }
    }
    Ok(doc)
}

fn render(root: &Path, content: &model::Content, now: DateTime<Utc>) -> Result<()> {
    let feeds = load_feeds(root, content);
    let others = load_others(root, content);
    let cal = model::load_calendar(root);
    let v = view::View::build(content, feeds.clone(), others.clone(), cal.as_ref(), now);

    write(root, "assets/hero.svg", &svg::hero::render(&v))?;
    write(root, "assets/board.svg", &svg::board::render(&v))?;
    write(root, "assets/chart.svg", &svg::chart::render(&v))?;
    write(root, "assets/arch/hrns.svg", &svg::arch::harness())?;
    write(root, "assets/arch/opti.svg", &svg::arch::desk())?;
    // Compared with the file already on disk, so the hourly sweep can tell a
    // run that found new figures from one that only moved the clock.
    let site_path = root.join(export::PATH);
    let site = export::build(root, content, &feeds, &others, cal.as_ref(), now);
    let text = export::to_json(&site)?;
    let changed = std::fs::read_to_string(&site_path)
        .ok()
        .is_none_or(|old| export::figures_changed(&old, &text));
    export::save(&site_path, &site)?;

    let readme_path = root.join("README.md");
    let doc = std::fs::read_to_string(&readme_path).context("reading README.md")?;
    let stamp = now.format("%Y-%m-%d %H:%M UTC").to_string();
    let doc = readme::replace_block(&doc, "TICK", &stamp)
        .context("README.md is missing <!--TICK--><!--/TICK-->")?;
    let doc = render_annual(root, content, &feeds, &others, cal.as_ref(), now, doc)?;
    std::fs::write(&readme_path, doc)?;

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
        writeln!(f, "changed={changed}")?;
    }
    eprintln!(
        "rendered: {label} · figures {}",
        if changed { "changed" } else { "unchanged" }
    );
    Ok(())
}

fn write(root: &Path, rel: &str, body: &str) -> Result<()> {
    let path = root.join(rel);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, body).with_context(|| format!("writing {rel}"))
}
