//! Inputs: hand-written copy (`content.toml`), per-repo feeds pushed by the
//! private repos (`data/feeds/<key>.json`) and the public contribution
//! calendar (`data/calendar.json`).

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

#[derive(Debug, Deserialize)]
pub struct Profile {
    pub login: String,
    pub name: String,
    pub role: String,
    pub location: String,
}

/// One line of the illustrative agent trace typed out in the hero.
#[derive(Debug, Deserialize)]
pub struct TraceLine {
    pub tag: String,
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct Position {
    /// File stem for the feed and the card: `data/feeds/<key>.json`, `assets/positions/<key>.svg`.
    pub key: String,
    pub ticker: String,
    pub name: String,
    pub status: String,
    pub tone: Tone,
    /// One sentence; the SVG title. The README carries it as real text.
    pub tagline: String,
    /// Headline tiles on the card: `[figure, label]`, at most four.
    pub stats: Vec<(String, String)>,
    pub stack: Vec<String>,
    /// Private positions show no dates, no time series and no change figures.
    #[serde(default)]
    pub private: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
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

/// Missing or unreadable feeds yield `None` so a card can still render from copy alone.
pub fn load_feed(root: &Path, key: &str) -> Option<Feed> {
    let path = root.join("data/feeds").join(format!("{key}.json"));
    let text = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str(&text) {
        Ok(feed) => Some(feed),
        Err(e) => {
            eprintln!("warn: feed {key} unreadable ({e})");
            None
        }
    }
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
