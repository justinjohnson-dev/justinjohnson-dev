//! `ticker`: renders the $JJDEV terminal profile README.
//!
//! Inputs, all in the repo: `content.toml` (copy), `data/feeds/*.json`
//! (aggregates pushed by each private repo) and `data/calendar.json` (the
//! public contribution calendar, refreshed by `fetch`). Outputs: SVGs under
//! `assets/` and the `<!--TICK-->` block in README.md.
//!
//! Usage: ticker [all|fetch|render] [--root DIR] [--now RFC3339]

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
use chrono::{DateTime, Utc};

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
        fetch(&root, &content.profile.login);
    }
    if cmd != "fetch" {
        render(&root, &content, now)?;
    }
    Ok(())
}

/// Never fails the run: on any error the committed calendar stays in place.
fn fetch(root: &Path, login: &str) {
    let token = ["GITHUB_TOKEN", "GH_TOKEN"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find(|t| !t.trim().is_empty());
    let Some(token) = token else {
        eprintln!("warn: calendar: no token, keeping last snapshot");
        return;
    };
    match calendar::fetch(login, &token) {
        Ok(cal) => match model::save_calendar(root, &cal) {
            Ok(()) => eprintln!("calendar: {} contributions", cal.total),
            Err(e) => eprintln!("warn: calendar: could not save ({e})"),
        },
        Err(e) => eprintln!("warn: calendar: {e}, keeping last snapshot"),
    }
}

fn render(root: &Path, content: &model::Content, now: DateTime<Utc>) -> Result<()> {
    let feeds: Vec<_> = content
        .positions
        .iter()
        .map(|p| {
            let f = model::load_feed(root, &p.key);
            if f.is_none() {
                eprintln!("warn: no feed for ${}", p.ticker);
            }
            f
        })
        .collect();
    let cal = model::load_calendar(root);
    let v = view::View::build(content, feeds, cal.as_ref(), now);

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
