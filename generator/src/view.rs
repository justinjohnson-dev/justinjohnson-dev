//! Everything the renderers need, derived once from content + feeds + calendar.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};

use crate::market::Market;
use crate::model::{Calendar, Content, Feed, Position};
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

pub struct View<'a> {
    pub content: &'a Content,
    pub positions: Vec<PosView<'a>>,
    /// Feeds no position claims: in the totals, never on the board.
    pub others: Vec<Feed>,
    pub composite: Vec<Candle>,
    pub composite_pct4: Option<f64>,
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
        let mut public_series: Vec<Vec<[i64; 3]>> = Vec::new();
        let mut ipos = Vec::new();
        for (p, feed) in content.positions.iter().zip(feeds) {
            let mut langs: Vec<(String, u64)> = feed
                .as_ref()
                .map(|f| f.languages.iter().map(|(k, v)| (k.clone(), *v)).collect())
                .unwrap_or_default();
            langs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            let (candles, momentum) = match (&feed, p.private) {
                (Some(f), false) if !f.weeks.is_empty() => {
                    public_series.push(f.weeks.clone());
                    if let Some(w) = series::first_active_week(&f.weeks) {
                        ipos.push((w, p.ticker.clone()));
                    }
                    let dense = series::merge_weeks(&[&f.weeks], until);
                    (series::candles(&dense), series::momentum(&dense, 4))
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
        let refs: Vec<&[[i64; 3]]> = public_series.iter().map(|v| v.as_slice()).collect();
        let composite = series::candles(&series::merge_weeks(&refs, until));
        let composite_pct4 = series::pct_change(&composite, 4);
        View {
            content,
            positions,
            others,
            composite,
            composite_pct4,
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
