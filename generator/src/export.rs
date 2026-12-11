//! `data/site.json`: the numbers behind this README, for the jdjbuilds website.
//!
//! Computed by the same code as the SVGs, so the site and the README never
//! disagree. The disclosure rules are the README's: a private position carries
//! its copy, rounded counts and language bytes, but no dates, no time series
//! and no change figures.

use std::path::Path;

use anyhow::{Context, Result};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use serde::Serialize;

use crate::annual::{self, Report};
use crate::market::{self, Session};
use crate::model::{Calendar, Content, Feed, Position, Profile, TraceLine};
use crate::series::Candle;
use crate::view::View;

/// Bump on any breaking change to the shape below; the site refuses other versions.
pub const SCHEMA: u32 = 1;
/// Where `render` writes the file, relative to the repo root.
pub const PATH: &str = "data/site.json";
/// Upcoming sessions to publish: about three weeks of runway if the ticks stop.
const SESSIONS: usize = 15;

/// `[week_start, open, high, low, close]`, in lines.
type CandleOut = (i64, f64, f64, f64, f64);

fn candle(c: &Candle) -> CandleOut {
    (c.week, c.open, c.high, c.low, c.close)
}

#[derive(Debug, Serialize)]
pub struct Site<'a> {
    pub schema: u32,
    pub generated_at: DateTime<Utc>,
    pub profile: &'a Profile,
    pub trace: &'a [TraceLine],
    pub market: Clock,
    pub totals: Totals,
    pub composite: Composite,
    pub positions: Vec<PositionOut<'a>>,
    pub annual: Option<Annual<'a>>,
}

#[derive(Debug, Serialize)]
pub struct Clock {
    /// Status when the file was written. Clients should derive the live
    /// status from `sessions` instead.
    pub open: bool,
    pub label: String,
    /// The session in progress, if any, then the next ones.
    pub sessions: Vec<Session>,
    /// Full-day closures, for labeling a closed weekday.
    pub holidays: Vec<NaiveDate>,
}

#[derive(Debug, Serialize)]
pub struct Totals {
    /// Contributions over the public calendar's window (the last year).
    pub contributions: Option<u64>,
    /// Across every feed, with or without a position.
    pub commits: u64,
    pub prs_merged: u64,
    /// True when any feed rounded its counts down: show them with a "+".
    pub rounded: bool,
}

#[derive(Debug, Serialize)]
pub struct Composite {
    /// Running total of lines added across every feed, weekly. Feeds without
    /// a weekly series count by their yearly totals, as a flat base.
    pub candles: Vec<CandleOut>,
    pub last: Option<f64>,
    pub pct4: Option<f64>,
    /// `[week_start, ticker]`: each public position's first active week.
    pub ipos: Vec<(i64, String)>,
    /// `[week_start, contributions]` from the public calendar.
    pub volume: Vec<(i64, u64)>,
    /// The candles split by repo, bottom to top. A band's levels add up, with
    /// the others', to each candle's close.
    pub bands: Vec<BandOut>,
    /// `[week_start, lines_deleted]` across the feeds with a weekly series;
    /// quiet weeks are left out.
    pub retired: Vec<(i64, u64)>,
}

#[derive(Debug, Serialize)]
pub struct BandOut {
    /// "$TICKER", "OTHER" (feeds with no position) or "DATES WITHHELD" (lines
    /// with no date: a flat base).
    pub label: String,
    /// Running lines added, one per candle.
    pub levels: Vec<f64>,
}

#[derive(Debug, Serialize)]
pub struct PositionOut<'a> {
    /// The card copy from content.toml: key, ticker, name, status, tone,
    /// tagline, stats, stack, private.
    #[serde(flatten)]
    pub copy: &'a Position,
    /// `None` until the repo pushes a feed.
    pub commits: Option<u64>,
    pub prs_merged: Option<u64>,
    pub rounded: bool,
    /// Bytes by language, descending.
    pub languages: Vec<(String, u64)>,
    // Public positions only: null or empty for private ones.
    pub created: Option<NaiveDate>,
    pub pushed: Option<DateTime<Utc>>,
    pub candles: Vec<CandleOut>,
    pub last: Option<f64>,
    pub pct4: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Annual<'a> {
    pub first_year: i32,
    pub letter: &'a str,
    pub signature: &'a str,
    /// The current year to date; `None` before `first_year`.
    pub preliminary: Option<Report>,
    /// Frozen reports, newest first.
    pub finals: Vec<Report>,
}

pub fn build<'a>(
    root: &Path,
    content: &'a Content,
    feeds: &[Option<Feed>],
    others: &[Feed],
    cal: Option<&Calendar>,
    now: DateTime<Utc>,
) -> Site<'a> {
    let v = View::build(content, feeds.to_vec(), others.to_vec(), cal, now);
    let positions = v
        .positions
        .iter()
        .map(|pv| {
            let public = !pv.p.private;
            let feed = pv.feed.as_ref();
            PositionOut {
                copy: pv.p,
                commits: feed.map(|f| f.commits),
                prs_merged: feed.map(|f| f.prs_merged),
                rounded: feed.is_some_and(|f| f.rounded),
                languages: pv.langs.clone(),
                created: feed.and_then(|f| f.created).filter(|_| public),
                pushed: feed.and_then(|f| f.pushed).filter(|_| public),
                candles: if public {
                    pv.candles.iter().map(candle).collect()
                } else {
                    Vec::new()
                },
                last: pv.last.filter(|_| public),
                pct4: pv.pct4.filter(|_| public),
            }
        })
        .collect();

    let pushed: Vec<&Feed> = feeds.iter().flatten().chain(others).collect();
    let totals = Totals {
        contributions: v.contrib_total,
        commits: pushed.iter().map(|f| f.commits).sum(),
        prs_merged: pushed.iter().map(|f| f.prs_merged).sum(),
        rounded: pushed.iter().any(|f| f.rounded),
    };

    let annual = content.annual.as_ref().map(|copy| {
        let today = now.date_naive();
        let preliminary = (today.year() >= copy.first_year).then(|| {
            let days = cal.map(|c| c.days.as_slice()).unwrap_or_default();
            let prior = annual::load(root, today.year() - 1);
            let inputs = annual::Inputs {
                content,
                feeds,
                others,
                days,
                prior: prior.as_ref(),
            };
            annual::compute(&inputs, today.year(), today, false)
        });
        let finals = annual::finals(root, copy.first_year, today.year())
            .into_iter()
            .filter_map(|y| annual::load(root, y))
            .collect();
        Annual {
            first_year: copy.first_year,
            letter: &copy.letter,
            signature: &copy.signature,
            preliminary,
            finals,
        }
    });

    Site {
        schema: SCHEMA,
        generated_at: now,
        profile: &content.profile,
        trace: &content.trace,
        market: Clock {
            open: v.market.is_open(),
            label: v.market.label(),
            sessions: market::sessions(now, SESSIONS),
            holidays: market::holidays(),
        },
        totals,
        composite: Composite {
            candles: v.composite.iter().map(candle).collect(),
            last: v.composite.last().map(|c| c.close),
            pct4: v.composite_pct4,
            ipos: v.ipos.clone(),
            volume: v.volume.iter().map(|(w, n)| (*w, *n)).collect(),
            bands: v
                .bands
                .iter()
                .map(|b| BandOut {
                    label: b.label.clone(),
                    levels: b.levels.clone(),
                })
                .collect(),
            retired: v.retired.iter().map(|(w, n)| (*w, *n)).collect(),
        },
        positions,
        annual,
    }
}

/// The file's text: pretty JSON with a trailing newline.
pub fn to_json(site: &Site) -> Result<String> {
    Ok(serde_json::to_string_pretty(site)? + "\n")
}

pub fn save(path: &Path, site: &Site) -> Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, to_json(site)?).with_context(|| format!("writing {}", path.display()))
}

/// Drops what moves on every run even when no figure has: the timestamp, the
/// market clock and the report's "through" date.
fn without_clock(mut v: serde_json::Value) -> serde_json::Value {
    if let Some(top) = v.as_object_mut() {
        top.remove("generated_at");
        top.remove("market");
    }
    if let Some(report) = v
        .pointer_mut("/annual/preliminary")
        .and_then(|p| p.as_object_mut())
    {
        report.remove("through");
    }
    v
}

/// Whether two versions of the file differ in anything but the clock. An
/// unreadable version counts as a change, so a bad file is always replaced.
pub fn figures_changed(old: &str, new: &str) -> bool {
    let figures = |text: &str| {
        serde_json::from_str::<serde_json::Value>(text)
            .ok()
            .map(without_clock)
    };
    match (figures(old), figures(new)) {
        (Some(a), Some(b)) => a != b,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    /// 2026-01-04, a Sunday.
    const JAN4: i64 = 1_767_484_800;

    fn content() -> Content {
        toml::from_str(
            r#"
            [profile]
            login = "x"
            name = "X"
            role = "r"
            [[trace]]
            tag = "$"
            text = "go"
            [[positions]]
            key = "pub"
            ticker = "PUB"
            name = "p"
            status = "s"
            tone = "amber"
            tagline = "t"
            stats = ["3 crates"]
            stack = ["Rust"]
            [[positions]]
            key = "prv"
            ticker = "PRV"
            name = "q"
            status = "s"
            tone = "cyan"
            tagline = "t"
            stats = []
            stack = []
            private = true
            [annual]
            first_year = 2026
            letter = "Dear shareholders"
            signature = "X"
            "#,
        )
        .unwrap()
    }

    /// A feed that discloses everything, to prove the export holds back.
    fn feed(ticker: &str) -> Feed {
        Feed {
            ticker: ticker.into(),
            created: NaiveDate::from_ymd_opt(2026, 1, 4),
            pushed: Some(Utc.with_ymd_and_hms(2026, 12, 4, 6, 0, 0).unwrap()),
            commits: 120,
            prs_merged: 30,
            rounded: false,
            languages: [("Rust".to_string(), 1000)].into(),
            weeks: (0..10).map(|i| [JAN4 + i * 7 * 86_400, 100, -10]).collect(),
            lines_by_year: [(2026, [5000, 500])].into(),
        }
    }

    fn fixture(now: DateTime<Utc>) -> (Content, Vec<Option<Feed>>, DateTime<Utc>) {
        let feeds = vec![
            Some(feed("PUB")),
            Some(Feed {
                rounded: true,
                ..feed("PRV")
            }),
        ];
        (content(), feeds, now)
    }

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 5, 6, 0, 0).unwrap()
    }

    #[test]
    fn private_positions_disclose_no_dates_or_series() {
        let (c, feeds, now) = fixture(now());
        let site = build(Path::new("no-such-root"), &c, &feeds, &[], None, now);
        let (p, q) = (&site.positions[0], &site.positions[1]);
        assert!(p.created.is_some() && p.pushed.is_some() && !p.candles.is_empty());
        assert!(p.last.is_some() && p.pct4.is_some());
        assert!(q.created.is_none() && q.pushed.is_none() && q.candles.is_empty());
        assert!(q.last.is_none() && q.pct4.is_none());
        // Counts and languages are disclosed, as on the README card.
        assert_eq!((q.commits, q.rounded), (Some(120), true));
        assert_eq!(q.languages, vec![("Rust".to_string(), 1000)]);
        // Only the public position gets an IPO flag. The composite counts
        // both: PUB by its 10 weeks of 100 added, PRV by its yearly total
        // alone, which sits under every candle and dates nothing.
        assert_eq!(site.composite.ipos, vec![(JAN4, "PUB".to_string())]);
        assert_eq!(site.composite.last, Some(1000.0 + 5000.0));
        assert_eq!(site.composite.candles[0].1, 5000.0, "opens at the base");
        assert_eq!(site.composite.candles.len(), p.candles.len());
        // The private position is a flat band and nothing else: its weekly
        // deletions, which this feed did send, stay out of the retired pane.
        let bands = &site.composite.bands;
        let labels: Vec<&str> = bands.iter().map(|b| b.label.as_str()).collect();
        assert_eq!(labels, ["DATES WITHHELD", "$PUB"]);
        assert!(bands[0].levels.iter().all(|l| *l == 5000.0));
        assert_eq!(site.composite.retired.len(), 10);
        assert!(site.composite.retired.iter().all(|r| r.1 == 10));

        let json = serde_json::to_value(&site).unwrap();
        let prv = &json["positions"][1];
        assert_eq!(prv["ticker"], "PRV", "copy is flattened into the position");
        assert_eq!(prv["tone"], "cyan");
        for k in ["created", "pushed", "last", "pct4"] {
            assert!(prv[k].is_null(), "private position leaked {k}");
        }
        assert_eq!(prv["candles"], serde_json::json!([]));
    }

    #[test]
    fn publishes_clock_totals_and_annual() {
        let (c, feeds, now) = fixture(now());
        let site = build(Path::new("no-such-root"), &c, &feeds, &[], None, now);
        assert_eq!(site.schema, SCHEMA);
        assert_eq!(site.market.sessions.len(), SESSIONS);
        assert!(site.market.sessions[0].close > now);
        assert!(!site.market.holidays.is_empty());
        assert_eq!(site.totals.prs_merged, 60);
        assert_eq!(site.totals.commits, 240);
        assert!(site.totals.rounded);
        assert_eq!(site.totals.contributions, None, "no calendar, no total");
        let annual = site.annual.as_ref().unwrap();
        assert_eq!(annual.preliminary.as_ref().map(|r| r.year), Some(2026));
        assert!(annual.finals.is_empty());
        assert_eq!(annual.letter, "Dear shareholders");
    }

    #[test]
    fn feeds_without_a_position_count_in_the_totals_only() {
        let (c, feeds, now) = fixture(now());
        let others = [Feed {
            commits: 7,
            prs_merged: 3,
            ..feed("ZZZ")
        }];
        let site = build(Path::new("no-such-root"), &c, &feeds, &others, None, now);
        assert_eq!(site.totals.commits, 247);
        assert_eq!(site.totals.prs_merged, 63);
        // No row, no candles: only the two positions are listed.
        assert_eq!(site.positions.len(), 2);
        assert_eq!(site.composite.ipos, vec![(JAN4, "PUB".to_string())]);
        // Its 2026 lines join the year's total. PUB and ZZZ publish 10 weeks
        // of 100; private PRV counts by its yearly total alone, 5,000.
        let report = site.annual.as_ref().unwrap().preliminary.as_ref().unwrap();
        assert_eq!(report.lines_added, 1000 + 5000 + 1000);
        // The composite adds up the same lines.
        assert_eq!(site.composite.last, Some(report.lines_added as f64));
        // It has a band of its own kind, and the bands add up to every close.
        let bands = &site.composite.bands;
        let labels: Vec<&str> = bands.iter().map(|b| b.label.as_str()).collect();
        assert_eq!(labels, ["DATES WITHHELD", "$PUB", "OTHER"]);
        for (i, candle) in site.composite.candles.iter().enumerate() {
            let sum: f64 = bands.iter().map(|b| b.levels[i]).sum();
            assert_eq!(sum, candle.4);
        }
        // Both dated feeds retire 10 lines a week.
        assert!(site.composite.retired.iter().all(|r| r.1 == 20));
        assert_eq!(report.segments.last().unwrap().key, annual::OTHER_KEY);
    }

    #[test]
    fn a_later_run_with_the_same_figures_is_not_a_change() {
        let (c, feeds, first) = fixture(now());
        let text = |now, feeds: &[Option<Feed>]| {
            to_json(&build(Path::new("no-such-root"), &c, feeds, &[], None, now)).unwrap()
        };
        let before = text(first, &feeds);
        // An hour on: a new timestamp, the same figures.
        let later = first + chrono::Duration::hours(1);
        assert_ne!(before, text(later, &feeds));
        assert!(!figures_changed(&before, &text(later, &feeds)));

        // One more commit is a change.
        let mut busier = feeds.clone();
        busier[0].as_mut().unwrap().commits += 1;
        assert!(figures_changed(&before, &text(first, &busier)));
        // A file that cannot be read is always replaced.
        assert!(figures_changed("not json", &before));
    }

    #[test]
    fn no_preliminary_before_the_first_year() {
        let (c, feeds, _) = fixture(now());
        let early = Utc.with_ymd_and_hms(2025, 12, 5, 6, 0, 0).unwrap();
        let site = build(Path::new("no-such-root"), &c, &feeds, &[], None, early);
        assert!(site.annual.unwrap().preliminary.is_none());
    }

    #[test]
    fn saves_pretty_json_with_a_trailing_newline() {
        let (c, feeds, now) = fixture(now());
        let site = build(Path::new("no-such-root"), &c, &feeds, &[], None, now);
        let dir = std::env::temp_dir().join(format!("ticker-export-{}", std::process::id()));
        let path = dir.join("nested").join("site.json");
        save(&path, &site).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.ends_with("}\n"));
        let back: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(back["profile"]["login"], "x");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
