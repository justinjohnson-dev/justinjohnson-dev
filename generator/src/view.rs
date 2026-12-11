//! Everything the renderers need, derived once from content + feeds + calendar.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};

use crate::market::Market;
use crate::model::{Calendar, Content, Feed, Position, Tone};
use crate::series::{self, Candle};

pub struct PosView<'a> {
    pub p: &'a Position,
    pub feed: Option<Feed>,
    /// Dense weekly candles over the whole history; empty for private positions.
    pub candles: Vec<Candle>,
    pub last: Option<f64>,
    pub pct4: Option<f64>,
    /// Last 4 weeks of activity over the project's own average 4 weeks;
    /// `None` for private positions.
    pub momentum: Option<f64>,
    /// Languages by bytes, descending.
    pub langs: Vec<(String, u64)>,
}

impl PosView<'_> {
    pub fn bytes(&self) -> u64 {
        self.langs.iter().map(|l| l.1).sum()
    }

    /// e.g. "450+" for rounded private counts.
    pub fn count(&self, n: u64) -> String {
        let rounded = self.feed.as_ref().is_some_and(|f| f.rounded);
        format!(
            "{}{}",
            crate::svg::fmt_int(n),
            if rounded { "+" } else { "" }
        )
    }
}

/// Whose lines a band of the $JJX stack holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BandKind {
    /// A public position, in its board tone.
    Position(Tone),
    /// A public position whose tone an earlier position already wears in
    /// the stack: it takes a spare color, so no two bands look alike.
    Repeat,
    /// Every feed with a weekly series and no position, together.
    Other,
    /// Lines with no date, from the repos that withhold their series.
    Undated,
}

/// One repo's share of $JJX.
pub struct Band {
    pub label: String,
    pub kind: BandKind,
    /// Running lines added, one per composite week.
    pub levels: Vec<f64>,
}

pub struct View<'a> {
    pub content: &'a Content,
    pub positions: Vec<PosView<'a>>,
    /// Feeds no position claims: in the totals and $JJX, never on the board.
    pub others: Vec<Feed>,
    /// $JJX: the running total of lines added across every feed, with or
    /// without a position. A feed that publishes no weekly series counts by
    /// its yearly totals, as a flat base under the dated weeks.
    pub composite: Vec<Candle>,
    pub composite_pct4: Option<f64>,
    /// $JJX split by repo, bottom to top: the undated base if there is one,
    /// then the oldest repo first. The levels add up to each week's close.
    pub bands: Vec<Band>,
    /// Lines deleted per week across the feeds with a weekly series; quiet
    /// weeks are left out. Undated deletions have no week to stand in.
    pub retired: BTreeMap<i64, u64>,
    /// (week, ticker) of each public position's first active week.
    pub ipos: Vec<(i64, String)>,
    pub volume: BTreeMap<i64, u64>,
    pub contrib_total: Option<u64>,
    pub market: Market,
    pub now: DateTime<Utc>,
}

impl<'a> View<'a> {
    pub fn build(
        content: &'a Content,
        feeds: Vec<Option<Feed>>,
        others: Vec<Feed>,
        cal: Option<&Calendar>,
        now: DateTime<Utc>,
    ) -> Self {
        let until = now.timestamp();
        let mut positions = Vec::new();
        // What $JJX adds up: weekly series where a repo publishes one, and
        // lines with no date from the repos that withhold theirs.
        let mut dated: Vec<(String, BandKind, Vec<[i64; 3]>)> = Vec::new();
        let mut undated = 0i64;
        let mut tones: Vec<Tone> = Vec::new();
        let mut ipos = Vec::new();
        for (p, feed) in content.positions.iter().zip(feeds) {
            let mut langs: Vec<(String, u64)> = feed
                .as_ref()
                .map(|f| f.languages.iter().map(|(k, v)| (k.clone(), *v)).collect())
                .unwrap_or_default();
            langs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            let (candles, momentum) = match (&feed, p.private) {
                (Some(f), false) if !f.weeks.is_empty() => {
                    let kind = if tones.contains(&p.tone) {
                        BandKind::Repeat
                    } else {
                        tones.push(p.tone);
                        BandKind::Position(p.tone)
                    };
                    dated.push((format!("${}", p.ticker), kind, f.weeks.clone()));
                    if let Some(w) = series::first_active_week(&f.weeks) {
                        ipos.push((w, p.ticker.clone()));
                    }
                    let dense = series::merge_weeks(&[&f.weeks], until);
                    (series::candles(&dense), series::momentum(&dense, 4))
                }
                // A private position never lends its weeks, even if its feed
                // sent some: only the yearly totals count.
                (Some(f), _) => {
                    undated += f.undated_added();
                    (Vec::new(), None)
                }
                _ => (Vec::new(), None),
            };
            let last = candles.last().map(|c| c.close);
            let pct4 = series::pct_change(&candles, 4);
            positions.push(PosView {
                p,
                feed,
                candles,
                last,
                pct4,
                momentum,
                langs,
            });
        }
        let mut other_weeks = Vec::new();
        for f in &others {
            if f.weeks.is_empty() {
                undated += f.undated_added();
            } else {
                other_weeks.extend_from_slice(&f.weeks);
            }
        }
        if !other_weeks.is_empty() {
            dated.push(("OTHER".into(), BandKind::Other, other_weeks));
        }
        // Oldest at the bottom: a new repo lands on top of the stack, under
        // its own IPO flag.
        dated.sort_by_key(|d| series::first_active_week(&d.2).unwrap_or(i64::MAX));
        let refs: Vec<&[[i64; 3]]> = dated.iter().map(|d| d.2.as_slice()).collect();
        let dense = series::merge_weeks(&refs, until);
        let composite = series::added_candles(&dense, undated as f64);
        let composite_pct4 = series::pct_change(&composite, 4);
        let mut bands = Vec::new();
        if undated > 0 && !dense.is_empty() {
            bands.push(Band {
                label: "DATES WITHHELD".into(),
                kind: BandKind::Undated,
                levels: vec![undated as f64; dense.len()],
            });
        }
        for (label, kind, weeks) in &dated {
            bands.push(Band {
                label: label.clone(),
                kind: *kind,
                levels: series::running_added(weeks, &dense),
            });
        }
        let retired = dense
            .iter()
            .filter(|w| w[2] > 0)
            .map(|w| (w[0], w[2] as u64))
            .collect();
        View {
            content,
            positions,
            others,
            composite,
            composite_pct4,
            bands,
            retired,
            ipos,
            volume: cal
                .map(|c| series::weekly_contributions(&c.days))
                .unwrap_or_default(),
            contrib_total: cal.map(|c| c.total),
            market: crate::market::status(now),
            now,
        }
    }

    /// Sum of merged PRs across every feed, with "+" if any count was rounded.
    pub fn prs_total(&self) -> Option<String> {
        let feeds: Vec<&Feed> = self
            .positions
            .iter()
            .filter_map(|p| p.feed.as_ref())
            .chain(&self.others)
            .collect();
        if feeds.is_empty() {
            return None;
        }
        let n: u64 = feeds.iter().map(|f| f.prs_merged).sum();
        let plus = if feeds.iter().any(|f| f.rounded) {
            "+"
        } else {
            ""
        };
        Some(format!("{}{plus}", crate::svg::fmt_int(n)))
    }
}
