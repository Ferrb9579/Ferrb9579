//! Draws the profile's `terminal.svg` and `life.gif` from live GitHub data.
//!
//! Usage: `profile-art <data-dir> <output-dir> <month>`, after `fetch.sh <data-dir>`.
//! Month 12 draws the Christmas version of both.

mod christmas;
mod life;
mod terminal;

use serde_json::Value;
use std::{env, error::Error, fs, path::Path};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// A public Rust repository and the day it was last pushed to.
pub struct Repo {
    pub name: String,
    pub pushed_at: String,
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [data, out, month] = args.as_slice() else {
        return Err("usage: profile-art <data-dir> <output-dir> <month>".into());
    };
    let (data, out) = (Path::new(data), Path::new(out));
    let christmas = month.parse::<u8>()? == 12;
    fs::create_dir_all(out)?;

    let calendar = read_json(&data.join("calendar.json"))?;
    let calendar = &calendar["data"]["user"]["contributionsCollection"]["contributionCalendar"];
    let total = calendar["totalContributions"]
        .as_u64()
        .ok_or("calendar has no total")?;
    let weeks = parse_weeks(calendar).ok_or("calendar has no weeks")?;

    let mut repos = parse_repos(&read_json(&data.join("user-repos.json"))?);
    repos.extend(parse_repos(&read_json(&data.join("org-repos.json"))?));
    // ISO 8601 timestamps sort chronologically as text.
    repos.sort_by(|a, b| b.pushed_at.cmp(&a.pushed_at));
    repos.truncate(3);

    let header = if christmas {
        christmas::render(&repos, total)
    } else {
        terminal::render(&repos, total)
    };
    fs::write(out.join("terminal.svg"), header)?;
    fs::write(out.join("life.gif"), life::render(&weeks, christmas)?)?;
    Ok(())
}

fn read_json(path: &Path) -> Result<Value> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(serde_json::from_str(&text)?)
}

fn parse_weeks(calendar: &Value) -> Option<Vec<Vec<u64>>> {
    let weeks: Vec<Vec<u64>> = calendar["weeks"]
        .as_array()?
        .iter()
        .map(|week| {
            let days = week["contributionDays"].as_array()?;
            days.iter()
                .map(|d| d["contributionCount"].as_u64())
                .collect()
        })
        .collect::<Option<_>>()?;
    (!weeks.is_empty()).then_some(weeks)
}

/// Keeps public Rust repositories that are not forks.
fn parse_repos(list: &Value) -> Vec<Repo> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["private"] == false && r["fork"] == false && r["language"] == "Rust")
        .filter_map(|r| {
            Some(Repo {
                name: r["name"].as_str()?.to_owned(),
                pushed_at: r["pushed_at"].as_str()?.to_owned(),
            })
        })
        .collect()
}
