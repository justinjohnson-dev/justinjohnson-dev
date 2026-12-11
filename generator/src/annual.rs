//! Annual report: a year's numbers, computed from the feeds and the public
//! contribution calendar. Preliminary (year to date) in December, frozen to
//! `data/annual/<year>.json` on the first run of the next year, then rendered
//! from that file forever.
//!
//! Private positions contribute rounded counts, language bytes and, when
//! their feed publishes them, yearly line totals: no dates, no weekly
//! figures, and never a "best week". Feeds that no position claims are folded
//! into one `OTHER` segment, so the totals cover every repo that reports.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::Result;
use chrono::{Datelike, Duration, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::model::{Content, Feed};
use crate::series::{date_week_start, week_start};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub year: i32,
    #[serde(rename = "final")]
    pub is_final: bool,
    pub through: NaiveDate,
    pub contributions: u64,
    pub longest_streak: u32,
    pub active_weeks: u32,
    pub weeks_elapsed: u32,
    pub lines_added: i64,
    pub lines_deleted: i64,
    pub prs_merged: u64,
    pub prs_rounded: bool,
    pub segments: Vec<Segment>,
    pub best_week: Option<Highlight>,
    pub largest_restructuring: Option<Highlight>,
    /// Year-end bytes by language across every position, descending.
    pub languages: Vec<(String, u64)>,
    /// `(week_start, running net lines)` for public positions.
    pub cumulative: Vec<(i64, i64)>,
}

/// Key of the segment that combines every feed without a position.
pub const OTHER_KEY: &str = "other";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Segment {
    pub key: String,
    pub ticker: String,
    pub private: bool,
    /// First commit, public positions only.
    pub listed: Option<NaiveDate>,
    pub lines_added: Option<i64>,
    pub lines_deleted: Option<i64>,
    pub commits: u64,
    pub prs_merged: u64,
    pub rounded: bool,
    pub primary_language: Option<String>,
    /// Lifetime totals when the report was cut: next year's baseline.
    pub total_commits: u64,
    pub total_prs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Highlight {
    pub ticker: String,
    pub week: i64,
    pub lines: i64,
}

/// Sundays that start a week inside `year`, up to `through`.
pub fn year_weeks(year: i32, through: NaiveDate) -> Vec<i64> {
    let jan1 = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
    let sunday = date_week_start(jan1);
    let first = if sunday < unix(jan1) {
        sunday + 7 * 86_400
    } else {
        sunday
    };
    let end = unix(through.min(NaiveDate::from_ymd_opt(year, 12, 31).unwrap()));
    (0..)
        .map(|i| first + i * 7 * 86_400)
        .take_while(|w| *w <= end)
        .collect()
}

fn unix(d: NaiveDate) -> i64 {
    d.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp()
}

pub fn longest_streak(days: &[(NaiveDate, u32)]) -> u32 {
    let (mut best, mut run) = (0, 0);
    let mut prev: Option<NaiveDate> = None;
    for &(d, n) in days {
        // A gap in the data breaks the run just like a zero day does.
        let contiguous = prev.is_some_and(|p| d - p == Duration::days(1));
        run = match (n > 0, contiguous) {
            (false, _) => 0,
            (true, true) => run + 1,
            (true, false) => 1,
        };
        best = best.max(run);
        prev = Some(d);
    }
    best
}

pub struct Inputs<'a> {
    pub content: &'a Content,
    pub feeds: &'a [Option<Feed>],
    /// Feeds no position claims: counted in the totals, never charted.
    pub others: &'a [Feed],
    pub days: &'a [(NaiveDate, u32)],
    pub prior: Option<&'a Report>,
}

/// A feed's lines in the year: summed from its weekly series when it
/// publishes one, else its yearly totals. `None` when it discloses neither.
fn year_lines(f: &Feed, year: i32, weeks: &[i64]) -> Option<(i64, i64)> {
    if f.weeks.is_empty() {
        return f
            .lines_by_year
            .get(&year)
            .map(|&[a, d]| (a.max(0), d.abs()));
    }
    let (mut adds, mut dels) = (0, 0);
    for &[w, a, d] in &f.weeks {
        if weeks.contains(&week_start(w)) {
            adds += a.max(0);
            dels += d.abs();
        }
    }
    Some((adds, dels))
}

pub fn compute(inp: &Inputs, year: i32, through: NaiveDate, is_final: bool) -> Report {
    let mut days: Vec<(NaiveDate, u32)> = inp
        .days
        .iter()
        .copied()
        .filter(|(d, _)| d.year() == year && *d <= through)
        .collect();
    days.sort();
    let contributions = days.iter().map(|d| u64::from(d.1)).sum();
    let all_weeks: BTreeSet<i64> = days.iter().map(|d| date_week_start(d.0)).collect();
    let active: BTreeSet<i64> = days
        .iter()
        .filter(|d| d.1 > 0)
        .map(|d| date_week_start(d.0))
        .collect();

    let weeks = year_weeks(year, through);
    let first_week = weeks.first().copied().unwrap_or(i64::MAX);
    let mut segments = Vec::new();
    let mut languages: BTreeMap<String, u64> = BTreeMap::new();
    let mut pre_level = 0i64;
    let mut net_by_week: BTreeMap<i64, i64> = BTreeMap::new();
    let mut best_week: Option<Highlight> = None;
    let mut restructuring: Option<Highlight> = None;

    for (p, feed) in inp.content.positions.iter().zip(inp.feeds) {
        let Some(f) = feed else { continue };
        for (lang, bytes) in &f.languages {
            *languages.entry(lang.clone()).or_default() += bytes;
        }
        let base = inp
            .prior
            .and_then(|r| r.segments.iter().find(|s| s.key == p.key));
        let primary = f
            .languages
            .iter()
            .max_by_key(|(_, b)| **b)
            .map(|(l, _)| l.clone());
        let mut seg = Segment {
            key: p.key.clone(),
            ticker: p.ticker.clone(),
            private: p.private,
            listed: None,
            lines_added: None,
            lines_deleted: None,
            commits: f
                .commits
                .saturating_sub(base.map_or(0, |b| b.total_commits)),
            prs_merged: f.prs_merged.saturating_sub(base.map_or(0, |b| b.total_prs)),
            rounded: f.rounded,
            primary_language: primary,
            total_commits: f.commits,
            total_prs: f.prs_merged,
        };
        // A public position whose feed has not sent its weeks yet counts by
        // its yearly totals, like a private one, so no lines go missing.
        if !p.private && !f.weeks.is_empty() {
            seg.listed = f.created;
            let mut by_week: BTreeMap<i64, (i64, i64)> = BTreeMap::new();
            for &[w, a, d] in &f.weeks {
                let e = by_week.entry(week_start(w)).or_default();
                e.0 += a.max(0);
                e.1 += d.abs();
            }
            let (mut adds, mut dels) = (0, 0);
            for (&w, &(a, d)) in &by_week {
                if w < first_week {
                    pre_level += a - d;
                } else if weeks.contains(&w) {
                    adds += a;
                    dels += d;
                    *net_by_week.entry(w).or_default() += a - d;
                    let better = |h: &Option<Highlight>, v: i64| {
                        v > 0 && h.as_ref().is_none_or(|h| v > h.lines)
                    };
                    if better(&best_week, a) {
                        best_week = Some(Highlight {
                            ticker: p.ticker.clone(),
                            week: w,
                            lines: a,
                        });
                    }
                    if better(&restructuring, d) {
                        restructuring = Some(Highlight {
                            ticker: p.ticker.clone(),
                            week: w,
                            lines: d,
                        });
                    }
                }
            }
            seg.lines_added = Some(adds);
            seg.lines_deleted = Some(dels);
        } else if let Some(&[a, d]) = f.lines_by_year.get(&year) {
            // Yearly totals only: nothing here can date or chart the work.
            seg.lines_added = Some(a.max(0));
            seg.lines_deleted = Some(d.abs());
        }
        segments.push(seg);
    }

    if !inp.others.is_empty() {
        let base = inp
            .prior
            .and_then(|r| r.segments.iter().find(|s| s.key == OTHER_KEY));
        let mut seg = Segment {
            key: OTHER_KEY.into(),
            ticker: "OTHER".into(),
            // Not a private position: it has no listing to withhold.
            private: false,
            listed: None,
            lines_added: None,
            lines_deleted: None,
            commits: 0,
            prs_merged: 0,
            rounded: false,
            primary_language: None,
            total_commits: 0,
            total_prs: 0,
        };
        let mut bytes: BTreeMap<&str, u64> = BTreeMap::new();
        for f in inp.others {
            for (lang, b) in &f.languages {
                *languages.entry(lang.clone()).or_default() += b;
                *bytes.entry(lang).or_default() += b;
            }
            if let Some((a, d)) = year_lines(f, year, &weeks) {
                seg.lines_added = Some(seg.lines_added.unwrap_or(0) + a);
                seg.lines_deleted = Some(seg.lines_deleted.unwrap_or(0) + d);
            }
            seg.total_commits += f.commits;
            seg.total_prs += f.prs_merged;
            seg.rounded |= f.rounded;
        }
        seg.commits = seg
            .total_commits
            .saturating_sub(base.map_or(0, |b| b.total_commits));
        seg.prs_merged = seg
            .total_prs
            .saturating_sub(base.map_or(0, |b| b.total_prs));
        seg.primary_language = bytes
            .iter()
            .max_by_key(|(_, b)| **b)
            .map(|(l, _)| (*l).to_string());
        segments.push(seg);
    }

    let mut level = pre_level;
    let cumulative = weeks
        .iter()
        .map(|w| {
            level += net_by_week.get(w).copied().unwrap_or(0);
            (*w, level)
        })
        .collect();
    let mut languages: Vec<(String, u64)> = languages.into_iter().collect();
    languages.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    Report {
        year,
        is_final,
        through,
        contributions,
        longest_streak: longest_streak(&days),
        active_weeks: active.len() as u32,
        weeks_elapsed: all_weeks.len() as u32,
        lines_added: segments.iter().filter_map(|s| s.lines_added).sum(),
        lines_deleted: segments.iter().filter_map(|s| s.lines_deleted).sum(),
        prs_merged: segments.iter().map(|s| s.prs_merged).sum(),
        prs_rounded: segments.iter().any(|s| s.rounded),
        segments,
        best_week,
        largest_restructuring: restructuring,
        languages,
        cumulative,
    }
}

pub fn path(root: &Path, year: i32) -> PathBuf {
    root.join(format!("data/annual/{year}.json"))
}

pub fn load(root: &Path, year: i32) -> Option<Report> {
    serde_json::from_str(&std::fs::read_to_string(path(root, year)).ok()?).ok()
}

pub fn save(root: &Path, r: &Report) -> Result<()> {
    std::fs::create_dir_all(root.join("data/annual"))?;
    std::fs::write(path(root, r.year), serde_json::to_string_pretty(r)? + "\n")?;
    Ok(())
}

/// Years with a frozen, final report on disk, newest first.
pub fn finals(root: &Path, first_year: i32, upto: i32) -> Vec<i32> {
    (first_year..=upto)
        .rev()
        .filter(|y| path(root, *y).exists())
        .collect()
}

/// Which report sits at the top of the README: the preliminary for the
/// current year in December, last year's final in January, none otherwise.
pub fn pinned(today: NaiveDate, first_year: i32, finals: &[i32]) -> Option<(i32, bool)> {
    match today.month() {
        12 if today.year() >= first_year => Some((today.year(), false)),
        1 if finals.contains(&(today.year() - 1)) => Some((today.year() - 1, true)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Content;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn content() -> Content {
        toml::from_str(
            r#"
            trace = []
            [profile]
            login = "x"
            name = "X"
            role = "r"
            [[positions]]
            key = "pub"
            ticker = "PUB"
            name = "p"
            status = "s"
            tone = "amber"
            tagline = "t"
            stats = []
            stack = []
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
            "#,
        )
        .unwrap()
    }

    #[test]
    fn streak_counts_consecutive_nonzero_days() {
        let days = [
            (d(2026, 1, 1), 1),
            (d(2026, 1, 2), 3),
            (d(2026, 1, 3), 0),
            (d(2026, 1, 4), 2),
            (d(2026, 1, 5), 1),
            (d(2026, 1, 6), 1),
        ];
        assert_eq!(longest_streak(&days), 3);
        // A missing day breaks the run even without a zero entry.
        assert_eq!(longest_streak(&[(d(2026, 1, 1), 1), (d(2026, 1, 3), 1)]), 1);
    }

    #[test]
    fn year_weeks_are_sundays_in_year() {
        let w = year_weeks(2026, d(2026, 12, 31));
        assert_eq!(w.len(), 52);
        assert_eq!(
            chrono::DateTime::from_timestamp(w[0], 0)
                .unwrap()
                .date_naive(),
            d(2026, 1, 4)
        );
        assert_eq!(year_weeks(2026, d(2026, 1, 10)).len(), 1);
    }

    #[test]
    fn computes_segments_with_privacy_and_baseline() {
        let c = content();
        let w = |y, m, day| unix(d(y, m, day));
        let public = Feed {
            ticker: "PUB".into(),
            created: Some(d(2025, 11, 2)),
            commits: 120,
            prs_merged: 30,
            languages: [("Rust".to_string(), 900u64)].into(),
            weeks: vec![
                [w(2025, 11, 2), 1000, 0],
                [w(2026, 3, 1), 500, 100],
                [w(2026, 6, 7), 50, 400],
            ],
            ..Default::default()
        };
        let private = Feed {
            ticker: "PRV".into(),
            commits: 450,
            prs_merged: 20,
            rounded: true,
            languages: [("TypeScript".to_string(), 100u64)].into(),
            ..Default::default()
        };
        let prior = Report {
            year: 2025,
            is_final: true,
            through: d(2025, 12, 31),
            contributions: 0,
            longest_streak: 0,
            active_weeks: 0,
            weeks_elapsed: 0,
            lines_added: 0,
            lines_deleted: 0,
            prs_merged: 0,
            prs_rounded: false,
            segments: vec![Segment {
                key: "pub".into(),
                ticker: "PUB".into(),
                private: false,
                listed: None,
                lines_added: None,
                lines_deleted: None,
                commits: 0,
                prs_merged: 0,
                rounded: false,
                primary_language: None,
                total_commits: 100,
                total_prs: 25,
            }],
            best_week: None,
            largest_restructuring: None,
            languages: vec![],
            cumulative: vec![],
        };
        let days = [(d(2025, 12, 31), 9), (d(2026, 3, 2), 2), (d(2026, 3, 3), 1)];
        let feeds = [Some(public), Some(private)];
        let r = compute(
            &Inputs {
                content: &c,
                feeds: &feeds,
                others: &[],
                days: &days,
                prior: Some(&prior),
            },
            2026,
            d(2026, 12, 31),
            true,
        );

        assert_eq!(r.contributions, 3);
        assert_eq!(r.longest_streak, 2);
        assert_eq!((r.lines_added, r.lines_deleted), (550, 500));
        let p = &r.segments[0];
        assert_eq!((p.commits, p.prs_merged), (20, 5));
        let q = &r.segments[1];
        assert!(q.private && q.lines_added.is_none() && q.listed.is_none() && q.rounded);
        assert_eq!(q.prs_merged, 20);
        assert_eq!(r.prs_merged, 25);
        assert!(r.prs_rounded);
        assert_eq!(
            r.best_week,
            Some(Highlight {
                ticker: "PUB".into(),
                week: w(2026, 3, 1),
                lines: 500
            })
        );
        assert_eq!(r.largest_restructuring.as_ref().unwrap().lines, 400);
        // Running level starts from pre-year lines and ends at the lifetime net.
        assert_eq!(r.cumulative.first().unwrap().1, 1000);
        assert_eq!(r.cumulative.last().unwrap().1, 1050);
        assert_eq!(r.languages[0].0, "Rust");
    }

    #[test]
    fn private_positions_count_yearly_lines_without_dating_them() {
        let c = content();
        let private = Feed {
            ticker: "PRV".into(),
            commits: 450,
            prs_merged: 20,
            rounded: true,
            lines_by_year: [(2025, [9000, 1000]), (2026, [4000, 1000])].into(),
            ..Default::default()
        };
        let feeds = [None, Some(private)];
        let r = compute(
            &Inputs {
                content: &c,
                feeds: &feeds,
                others: &[],
                days: &[],
                prior: None,
            },
            2026,
            d(2026, 12, 31),
            true,
        );
        // Only the report year's totals count.
        let q = &r.segments[0];
        assert_eq!((q.lines_added, q.lines_deleted), (Some(4000), Some(1000)));
        assert_eq!((r.lines_added, r.lines_deleted), (4000, 1000));
        // Still nothing that dates or charts the work.
        assert!(q.private && q.listed.is_none());
        assert!(r.best_week.is_none() && r.largest_restructuring.is_none());
        assert!(r.cumulative.iter().all(|w| w.1 == 0));
    }

    #[test]
    fn feeds_without_a_position_fold_into_other() {
        let c = content();
        let w = |y, m, day| unix(d(y, m, day));
        let public = Feed {
            ticker: "PUB".into(),
            commits: 10,
            prs_merged: 2,
            weeks: vec![[w(2026, 3, 1), 500, 100]],
            ..Default::default()
        };
        // One other repo publishes weeks, one publishes yearly totals only.
        let charted = Feed {
            ticker: "AAA".into(),
            commits: 30,
            prs_merged: 4,
            languages: [("Go".to_string(), 700u64)].into(),
            weeks: vec![[w(2025, 11, 2), 9000, 0], [w(2026, 5, 3), 300, 50]],
            ..Default::default()
        };
        let totals_only = Feed {
            ticker: "BBB".into(),
            commits: 100,
            prs_merged: 10,
            rounded: true,
            languages: [("Go".to_string(), 100u64), ("Rust".to_string(), 600u64)].into(),
            lines_by_year: [(2026, [2000, 1000])].into(),
            ..Default::default()
        };
        let feeds = [Some(public), None];
        let others = [charted, totals_only];
        let compute_with = |year: i32, prior: Option<&Report>| {
            compute(
                &Inputs {
                    content: &c,
                    feeds: &feeds,
                    others: &others,
                    days: &[],
                    prior,
                },
                year,
                d(year, 12, 31),
                true,
            )
        };

        let r = compute_with(2026, None);
        assert_eq!(r.segments.len(), 2);
        let o = &r.segments[1];
        assert_eq!((o.key.as_str(), o.ticker.as_str()), (OTHER_KEY, "OTHER"));
        // 2026 lines only: 300 + 2,000 added, 50 + 1,000 retired.
        assert_eq!((o.lines_added, o.lines_deleted), (Some(2300), Some(1050)));
        assert_eq!((o.commits, o.prs_merged, o.rounded), (130, 14, true));
        assert_eq!(o.primary_language.as_deref(), Some("Go"));
        assert!(!o.private && o.listed.is_none());
        // The totals cover the position and the other repos together.
        assert_eq!((r.lines_added, r.lines_deleted), (2800, 1150));
        assert_eq!(r.prs_merged, 16);
        assert!(r.prs_rounded);
        assert_eq!(r.languages[0], ("Go".to_string(), 800));
        // Other repos are never charted or named in the highlights.
        assert_eq!(r.best_week.as_ref().unwrap().ticker, "PUB");
        assert_eq!(r.cumulative.last().unwrap().1, 400);

        // Next year, last year's totals are the baseline.
        let next = compute_with(2027, Some(&r));
        let o = &next.segments[1];
        assert_eq!((o.commits, o.prs_merged), (0, 0));
        assert_eq!((o.total_commits, o.total_prs), (130, 14));
        // No 2027 lines yet from the repo that publishes weeks; the other has no 2027 total.
        assert_eq!((o.lines_added, o.lines_deleted), (Some(0), Some(0)));
    }

    #[test]
    fn no_other_segment_without_other_feeds() {
        let c = content();
        let r = compute(
            &Inputs {
                content: &c,
                feeds: &[None, None],
                others: &[],
                days: &[],
                prior: None,
            },
            2026,
            d(2026, 12, 31),
            true,
        );
        assert!(r.segments.is_empty());
    }

    #[test]
    fn pins_by_month() {
        assert_eq!(pinned(d(2026, 12, 5), 2026, &[]), Some((2026, false)));
        assert_eq!(pinned(d(2027, 1, 2), 2026, &[2026]), Some((2026, true)));
        assert_eq!(pinned(d(2027, 1, 2), 2026, &[]), None);
        assert_eq!(pinned(d(2027, 3, 1), 2026, &[2026]), None);
        assert_eq!(pinned(d(2025, 12, 5), 2026, &[]), None);
    }
}
