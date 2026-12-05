//! Public contribution calendar via GraphQL. This is the only network call the
//! profile repo makes; per-repo numbers arrive as pushed feeds.

use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::json;

use crate::model::Calendar;

const QUERY: &str = "query($login:String!,$from:DateTime,$to:DateTime){user(login:$login){contributionsCollection(from:$from,to:$to){contributionCalendar{totalContributions weeks{contributionDays{date contributionCount}}}}}}";

#[derive(Deserialize)]
struct Resp {
    data: Option<Data>,
}
#[derive(Deserialize)]
struct Data {
    user: Option<User>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct User {
    contributions_collection: Coll,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Coll {
    contribution_calendar: Cal,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Cal {
    total_contributions: u64,
    weeks: Vec<Week>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Week {
    contribution_days: Vec<Day>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Day {
    date: NaiveDate,
    contribution_count: u32,
}

/// The default window: the last year, as on the profile page.
pub fn fetch(login: &str, token: &str) -> Result<Calendar> {
    fetch_window(login, token, None)
}

/// Errors carry only a status code or a fixed phrase: logs from this repo are public.
/// `range` is at most one year (a GitHub limit).
pub fn fetch_window(
    login: &str,
    token: &str,
    range: Option<(DateTime<Utc>, DateTime<Utc>)>,
) -> Result<Calendar> {
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(30)))
        .user_agent("profile-ticker")
        .build()
        .new_agent();
    let mut resp = agent
        .post("https://api.github.com/graphql")
        .header("Authorization", &format!("Bearer {token}"))
        .send_json(json!({
            "query": QUERY,
            "variables": { "login": login, "from": range.map(|r| r.0), "to": range.map(|r| r.1) }
        }))
        .map_err(|_| anyhow!("network error"))?;
    let status = resp.status().as_u16();
    if status != 200 {
        bail!("HTTP {status}");
    }
    let body: Resp = resp
        .body_mut()
        .read_json()
        .map_err(|_| anyhow!("unexpected response shape"))?;
    let cal = body
        .data
        .and_then(|d| d.user)
        .ok_or_else(|| anyhow!("no user in response"))?
        .contributions_collection
        .contribution_calendar;
    let days = cal
        .weeks
        .into_iter()
        .flat_map(|w| w.contribution_days)
        .map(|d| (d.date, d.contribution_count))
        .collect();
    Ok(Calendar {
        fetched_at: Utc::now(),
        total: cal.total_contributions,
        days,
    })
}
