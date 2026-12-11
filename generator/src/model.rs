//! Inputs: hand-written copy (`content.toml`), per-repo feeds pushed by each
//! repo (`data/feeds/<key>.json`) and the public contribution calendar
//! (`data/calendar.json`). A feed whose key no position claims has no row of
//! its own and counts toward the totals only.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Content {
    pub profile: Profile,
    pub trace: Vec<TraceLine>,
    pub positions: Vec<Position>,
    #[serde(default)]
    pub annual: Option<AnnualCopy>,
}

/// Copy for the annual report.
#[derive(Debug, Deserialize)]
pub struct AnnualCopy {
    /// First fiscal year to report on; earlier years are never generated.
    pub first_year: i32,
    pub letter: String,
    pub signature: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Profile {
    pub login: String,
    pub name: String,
    pub role: String,
}

/// One line of the illustrative agent trace typed out in the hero.
#[derive(Debug, Deserialize, Serialize)]
pub struct TraceLine {
    pub tag: String,
    pub text: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Position {
    /// File stem for the feed: `data/feeds/<key>.json`.
    pub key: String,
    pub ticker: String,
    pub name: String,
    pub status: String,
    pub tone: Tone,
    pub tagline: String,
    pub stats: Vec<String>,
    pub stack: Vec<String>,
    /// Private positions show no dates, no time series and no change figures.
    #[serde(default)]
    pub private: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    Amber,
    Green,
    Cyan,
}

/// What a private repo publishes about itself. Aggregates only.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Feed {
    pub ticker: String,
    #[serde(default)]
    pub created: Option<NaiveDate>,
    #[serde(default)]
    pub pushed: Option<DateTime<Utc>>,
    pub commits: u64,
    pub prs_merged: u64,
    /// True when counts were rounded down before publishing.
    #[serde(default)]
    pub rounded: bool,
    pub languages: BTreeMap<String, u64>,
    /// `[week_start_unix, additions, deletions]`, sparse and in any order.
    #[serde(default)]
    pub weeks: Vec<[i64; 3]>,
    /// `{year: [additions, deletions]}`: yearly line totals, published by a
    /// repo that withholds its weekly series so its lines still count.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub lines_by_year: BTreeMap<i32, [i64; 2]>,
}

impl Feed {
    /// Lines added that the feed gives no week for: its yearly totals, all years.
    pub fn undated_added(&self) -> i64 {
        self.lines_by_year.values().map(|v| v[0].max(0)).sum()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Calendar {
    pub fetched_at: DateTime<Utc>,
    pub total: u64,
    pub days: Vec<(NaiveDate, u32)>,
}

pub fn load_content(root: &Path) -> Result<Content> {
    let path = root.join("content.toml");
    let text = std::fs::read_to_string(&path).context("reading content.toml")?;
    toml::from_str(&text).context("parsing content.toml")
}

/// Missing or unreadable feeds yield `None` so a row can still render from copy alone.
pub fn load_feed(root: &Path, key: &str) -> Option<Feed> {
    read_feed(&root.join("data/feeds").join(format!("{key}.json")), key)
}

fn read_feed(path: &Path, key: &str) -> Option<Feed> {
    let text = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str(&text) {
        Ok(feed) => Some(feed),
        Err(e) => {
            eprintln!("warn: feed {key} unreadable ({e})");
            None
        }
    }
}

/// Every feed in `data/feeds` that no position claims, in file-name order.
/// These repos have no row of their own: they count toward the totals only.
pub fn load_other_feeds(root: &Path, claimed: &[&str]) -> Vec<Feed> {
    let Ok(dir) = std::fs::read_dir(root.join("data/feeds")) else {
        return Vec::new();
    };
    let mut paths: Vec<_> = dir
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    paths
        .iter()
        .filter_map(|p| {
            let key = p.file_stem()?.to_str()?;
            if claimed.contains(&key) {
                return None;
            }
            read_feed(p, key)
        })
        .collect()
}

pub fn load_calendar(root: &Path) -> Option<Calendar> {
    let text = std::fs::read_to_string(root.join("data/calendar.json")).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_calendar(root: &Path, cal: &Calendar) -> Result<()> {
    let mut out = String::from("{\n");
    out += &format!(
        "  \"fetched_at\": {},\n",
        serde_json::to_string(&cal.fetched_at)?
    );
    out += &format!("  \"total\": {},\n  \"days\": [\n", cal.total);
    for (i, (d, n)) in cal.days.iter().enumerate() {
        let sep = if i + 1 == cal.days.len() { "" } else { "," };
        out += &format!("    [\"{d}\", {n}]{sep}\n");
    }
    out += "  ]\n}\n";
    std::fs::create_dir_all(root.join("data"))?;
    std::fs::write(root.join("data/calendar.json"), out)?;
    Ok(())
}
