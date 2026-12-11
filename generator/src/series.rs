//! Turns weekly additions/deletions into "price" candles where price is the
//! running line count of a codebase.

use std::collections::BTreeMap;

use chrono::{Datelike, NaiveDate};

pub const WEEK: i64 = 7 * 86_400;
/// 1970-01-04 was the first Sunday after the epoch; weeks start on Sunday 00:00 UTC.
const SUNDAY_OFFSET: i64 = 3 * 86_400;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Candle {
    pub week: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

impl Candle {
    pub fn up(&self) -> bool {
        self.close >= self.open
    }
}

pub fn week_start(unix: i64) -> i64 {
    (unix - SUNDAY_OFFSET).div_euclid(WEEK) * WEEK + SUNDAY_OFFSET
}

pub fn date_week_start(d: NaiveDate) -> i64 {
    let unix = d.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp();
    week_start(unix)
}

/// Sums several sparse weekly series into one dense series running from the
/// earliest week to `until` (inclusive), with empty weeks as zeros.
pub fn merge_weeks(series: &[&[[i64; 3]]], until: i64) -> Vec<[i64; 3]> {
    let mut by_week: BTreeMap<i64, (i64, i64)> = BTreeMap::new();
    for s in series {
        for &[w, a, d] in *s {
            let e = by_week.entry(week_start(w)).or_default();
            e.0 += a.max(0);
            e.1 += d.abs();
        }
    }
    let Some(&first) = by_week.keys().next() else {
        return Vec::new();
    };
    let last = week_start(until).max(*by_week.keys().next_back().unwrap());
    let mut out = Vec::new();
    let mut w = first;
    while w <= last {
        let (a, d) = by_week.get(&w).copied().unwrap_or_default();
        out.push([w, a, d]);
        w += WEEK;
    }
    out
}

/// Open is last week's close; high adds every added line, low removes every
/// deleted line, close nets them.
pub fn candles(dense: &[[i64; 3]]) -> Vec<Candle> {
    let mut level = 0.0_f64;
    dense
        .iter()
        .map(|&[week, adds, dels]| {
            let (adds, dels) = (adds as f64, dels as f64);
            let open = level;
            let close = (open + adds - dels).max(0.0);
            level = close;
            Candle {
                week,
                open,
                high: open + adds,
                low: (open - dels).max(0.0),
                close,
            }
        })
        .collect()
}

/// Candles for a running total of lines added. Deletions are left out, so no
/// week closes lower than it opened. `base` is lines that carry no date: they
/// are in the level from the first week on, and never show as a move.
pub fn added_candles(dense: &[[i64; 3]], base: f64) -> Vec<Candle> {
    let mut level = base;
    dense
        .iter()
        .map(|&[week, adds, _]| {
            let open = level;
            level += adds.max(0) as f64;
            Candle {
                week,
                open,
                high: level,
                low: open,
                close: level,
            }
        })
        .collect()
}

/// One series' running total of lines added, on the weeks of a dense grid
/// (`merge_weeks` output that includes the series).
pub fn running_added(weeks: &[[i64; 3]], grid: &[[i64; 3]]) -> Vec<f64> {
    let mut by_week: BTreeMap<i64, i64> = BTreeMap::new();
    for &[w, a, _] in weeks {
        *by_week.entry(week_start(w)).or_default() += a.max(0);
    }
    let mut level = 0i64;
    grid.iter()
        .map(|g| {
            level += by_week.get(&g[0]).copied().unwrap_or(0);
            level as f64
        })
        .collect()
}

/// Activity (lines added + deleted) over the last `n` weeks, as a multiple of
/// the project's average `n` weeks before that: 1.0 is a normal stretch, 2.0
/// twice as busy, 0.5 half. `None` without `n` weeks of earlier history or
/// with no earlier activity.
pub fn momentum(dense: &[[i64; 3]], n: usize) -> Option<f64> {
    if n == 0 || dense.len() < 2 * n {
        return None;
    }
    let churn = |w: &[[i64; 3]]| {
        w.iter()
            .map(|r| (r[1].max(0) + r[2].abs()) as f64)
            .sum::<f64>()
    };
    let (before, recent) = dense.split_at(dense.len() - n);
    let avg = churn(before) / before.len() as f64 * n as f64;
    (avg > 0.0).then(|| churn(recent) / avg)
}

pub fn tail<T: Clone>(v: &[T], n: usize) -> Vec<T> {
    v[v.len().saturating_sub(n)..].to_vec()
}

/// Percent change of the close over the last `weeks` weeks.
pub fn pct_change(c: &[Candle], weeks: usize) -> Option<f64> {
    if c.len() <= weeks {
        return None;
    }
    let now = c.last()?.close;
    let base = c[c.len() - 1 - weeks].close;
    (base > 0.0).then(|| (now - base) / base * 100.0)
}

pub fn moving_average(c: &[Candle], n: usize) -> Vec<Option<f64>> {
    (0..c.len())
        .map(|i| {
            (i + 1 >= n).then(|| c[i + 1 - n..=i].iter().map(|k| k.close).sum::<f64>() / n as f64)
        })
        .collect()
}

/// Weekly totals of daily contributions, keyed by week start.
pub fn weekly_contributions(days: &[(NaiveDate, u32)]) -> BTreeMap<i64, u64> {
    let mut out = BTreeMap::new();
    for &(d, n) in days {
        *out.entry(date_week_start(d)).or_insert(0) += u64::from(n);
    }
    out
}

/// First week with any activity, used for the IPO flags.
pub fn first_active_week(weeks: &[[i64; 3]]) -> Option<i64> {
    weeks
        .iter()
        .filter(|w| w[1] != 0 || w[2] != 0)
        .map(|w| week_start(w[0]))
        .min()
}

pub fn month_abbrev(unix: i64) -> &'static str {
    const M: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let d = chrono::DateTime::from_timestamp(unix, 0)
        .unwrap()
        .date_naive();
    M[d.month0() as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn week_start_is_sunday() {
        // 2026-06-07 is a Sunday; code_frequency reported 1780790400 for it.
        assert_eq!(week_start(1_780_790_400), 1_780_790_400);
        assert_eq!(week_start(1_780_790_400 + 3 * 86_400 + 5), 1_780_790_400);
        let d = NaiveDate::from_ymd_opt(2026, 6, 10).unwrap();
        assert_eq!(date_week_start(d), 1_780_790_400);
    }

    #[test]
    fn candles_track_running_line_count() {
        let dense = [[0, 100, 0], [WEEK, 50, 30], [2 * WEEK, 0, 40]];
        let c = candles(&dense);
        assert_eq!(
            (c[0].open, c[0].high, c[0].low, c[0].close),
            (0.0, 100.0, 0.0, 100.0)
        );
        assert_eq!(
            (c[1].open, c[1].high, c[1].low, c[1].close),
            (100.0, 150.0, 70.0, 120.0)
        );
        assert_eq!((c[2].open, c[2].close), (120.0, 80.0));
        assert!(c[1].up() && !c[2].up());
        for k in &c {
            assert!(k.low <= k.open.min(k.close) && k.high >= k.open.max(k.close));
        }
    }

    #[test]
    fn added_candles_never_fall_and_start_at_the_base() {
        let dense = [[0, 100, 0], [WEEK, 50, 30], [2 * WEEK, 0, 40]];
        let c = added_candles(&dense, 1000.0);
        assert_eq!(
            (c[0].open, c[0].high, c[0].low, c[0].close),
            (1000.0, 1100.0, 1000.0, 1100.0)
        );
        assert_eq!((c[1].open, c[1].close), (1100.0, 1150.0));
        // A week of deletions alone is flat, not down.
        assert_eq!((c[2].open, c[2].low, c[2].close), (1150.0, 1150.0, 1150.0));
        assert!(c.iter().all(Candle::up));
    }

    #[test]
    fn running_added_follows_the_grid() {
        let a: &[[i64; 3]] = &[[2 * WEEK + SUNDAY_OFFSET, 5, -9], [SUNDAY_OFFSET, 10, 0]];
        let b: &[[i64; 3]] = &[[WEEK + SUNDAY_OFFSET, 7, 0]];
        let grid = merge_weeks(&[a, b], 3 * WEEK + SUNDAY_OFFSET);
        assert_eq!(running_added(a, &grid), vec![10.0, 10.0, 15.0, 15.0]);
        assert_eq!(running_added(b, &grid), vec![0.0, 7.0, 7.0, 7.0]);
    }

    #[test]
    fn merge_fills_gaps_and_sums() {
        let a: &[[i64; 3]] = &[[week_start(1_780_790_400), 10, -2]];
        let b: &[[i64; 3]] = &[[1_780_790_400 + 2 * WEEK, 5, -1], [1_780_790_400, 1, 0]];
        let m = merge_weeks(&[a, b], 1_780_790_400 + 3 * WEEK);
        assert_eq!(m.len(), 4);
        assert_eq!(m[0], [1_780_790_400, 11, 2]);
        assert_eq!(m[1][1..], [0, 0]);
        assert_eq!(m[2][1..], [5, 1]);
    }

    #[test]
    fn pct_and_ma() {
        let c = candles(&[[0, 100, 0], [WEEK, 0, 0], [2 * WEEK, 10, 0]]);
        assert_eq!(pct_change(&c, 2), Some(10.0));
        assert_eq!(pct_change(&c, 3), None);
        let ma = moving_average(&c, 2);
        assert_eq!(ma, vec![None, Some(100.0), Some(105.0)]);
    }

    #[test]
    fn momentum_vs_own_average() {
        let w = |i: i64, a: i64, d: i64| [i * WEEK, a, d];
        // 4 weeks at 100 a week, then 4 at 50 + 50: steady.
        let mut s: Vec<_> = (0..4).map(|i| w(i, 100, 0)).collect();
        s.extend((4..8).map(|i| w(i, 50, -50)));
        assert_eq!(momentum(&s, 4), Some(1.0));
        // Busy recent stretch: twice the average.
        s.extend((8..12).map(|i| w(i, 200, 0)));
        assert_eq!(momentum(&s, 4), Some(200.0 * 4.0 / (100.0 * 4.0)));
        // Too little history, or nothing before the window.
        assert_eq!(momentum(&s[..6], 4), None);
        let quiet: Vec<_> = (0..8)
            .map(|i| w(i, if i < 4 { 0 } else { 10 }, 0))
            .collect();
        assert_eq!(momentum(&quiet, 4), None);
    }
}
