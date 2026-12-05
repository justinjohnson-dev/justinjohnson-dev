//! NYSE regular-session clock, computed in America/New_York.

use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, Utc, Weekday};
use chrono_tz::America::New_York;

/// Full-day closures. Update yearly from nyse.com/markets/hours-calendars.
const HOLIDAYS: &[(i32, u32, u32)] = &[
    (2026, 1, 1),
    (2026, 1, 19),
    (2026, 2, 16),
    (2026, 4, 3),
    (2026, 5, 25),
    (2026, 6, 19),
    (2026, 7, 3),
    (2026, 9, 7),
    (2026, 11, 26),
    (2026, 12, 25),
    (2027, 1, 1),
    (2027, 1, 18),
    (2027, 2, 15),
    (2027, 3, 26),
    (2027, 5, 31),
    (2027, 6, 18),
    (2027, 7, 5),
    (2027, 9, 6),
    (2027, 11, 25),
    (2027, 12, 24),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Market {
    Open,
    Closed { next_open: NaiveDate, holiday: bool },
}

impl Market {
    pub fn is_open(&self) -> bool {
        matches!(self, Market::Open)
    }

    /// e.g. `MARKET OPEN` or `MARKET CLOSED · opens Mon 09:30 ET`.
    pub fn label(&self) -> String {
        match self {
            Market::Open => "MARKET OPEN".into(),
            Market::Closed { next_open, holiday } => {
                let why = if *holiday { " (holiday)" } else { "" };
                format!(
                    "MARKET CLOSED{why} · opens {} 09:30 ET",
                    weekday(next_open.weekday())
                )
            }
        }
    }
}

fn weekday(w: Weekday) -> &'static str {
    ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][w.num_days_from_monday() as usize]
}

pub fn is_holiday(d: NaiveDate) -> bool {
    HOLIDAYS
        .iter()
        .any(|&(y, m, day)| (d.year(), d.month(), d.day()) == (y, m, day))
}

pub fn is_trading_day(d: NaiveDate) -> bool {
    !matches!(d.weekday(), Weekday::Sat | Weekday::Sun) && !is_holiday(d)
}

pub fn status(now: DateTime<Utc>) -> Market {
    let local = now.with_timezone(&New_York);
    let (date, time) = (local.date_naive(), local.time());
    let open = NaiveTime::from_hms_opt(9, 30, 0).unwrap();
    let close = NaiveTime::from_hms_opt(16, 0, 0).unwrap();
    if is_trading_day(date) && time >= open && time < close {
        return Market::Open;
    }
    let mut next = if is_trading_day(date) && time < open {
        date
    } else {
        date.succ_opt().unwrap()
    };
    while !is_trading_day(next) {
        next = next.succ_opt().unwrap();
    }
    Market::Closed {
        next_open: next,
        holiday: is_holiday(date),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
    }

    #[test]
    fn holidays_fall_on_weekdays() {
        for &(y, m, d) in HOLIDAYS {
            let date = NaiveDate::from_ymd_opt(y, m, d).unwrap();
            assert!(
                !matches!(date.weekday(), Weekday::Sat | Weekday::Sun),
                "{date}"
            );
        }
    }

    #[test]
    fn winter_session_edges() {
        // EST (UTC-5): 09:30 ET = 14:30 UTC, 16:00 ET = 21:00 UTC. 2026-12-04 is a Friday.
        assert!(!status(at(2026, 12, 4, 14, 29)).is_open());
        assert!(status(at(2026, 12, 4, 14, 30)).is_open());
        assert!(status(at(2026, 12, 4, 20, 59)).is_open());
        let after = status(at(2026, 12, 4, 21, 1));
        assert_eq!(after.label(), "MARKET CLOSED · opens Mon 09:30 ET");
    }

    #[test]
    fn summer_session_edges() {
        // EDT (UTC-4): 09:30 ET = 13:30 UTC. 2026-07-07 is a Tuesday.
        assert!(!status(at(2026, 7, 7, 13, 29)).is_open());
        assert!(status(at(2026, 7, 7, 13, 31)).is_open());
        assert!(!status(at(2026, 7, 7, 20, 1)).is_open());
    }

    #[test]
    fn weekend_and_holiday() {
        // Thanksgiving 2026-11-26 (Thu): closed all day, reopens Fri.
        let t = status(at(2026, 11, 26, 16, 0));
        assert_eq!(
            t,
            Market::Closed {
                next_open: NaiveDate::from_ymd_opt(2026, 11, 27).unwrap(),
                holiday: true
            }
        );
        // Christmas 2026 is a Friday: from Thursday's close the next open is Monday the 28th.
        let x = status(at(2026, 12, 24, 22, 0));
        assert_eq!(
            x,
            Market::Closed {
                next_open: NaiveDate::from_ymd_opt(2026, 12, 28).unwrap(),
                holiday: false
            }
        );
        // Saturday morning.
        assert!(!status(at(2026, 12, 5, 15, 0)).is_open());
        // Pre-market on a trading day opens the same day.
        let pre = status(at(2026, 12, 7, 12, 0));
        assert_eq!(
            pre,
            Market::Closed {
                next_open: NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(),
                holiday: false
            }
        );
    }
}
