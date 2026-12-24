//! Draws the profile's `terminal.svg` and `game.gif` from live GitHub data.
//!
//! Usage: `profile-art <data-dir> <output-dir> <YYYY-MM-DD> [game]`, after
//! `fetch.sh <data-dir>`. The date picks the game, and December brings snow.

mod canvas;
mod games;
mod recorder;
mod rng;
mod terminal;
mod winter;
mod year;

use games::Kind;
use serde_json::Value;
use std::{env, error::Error, fs, path::Path};
use year::Year;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// A public Rust repository and the day it was last pushed to.
pub struct Repo {
    pub name: String,
    pub pushed_at: String,
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let (data, out, date, game) = match args.as_slice() {
        [data, out, date] => (data, out, date, ""),
        [data, out, date, game] => (data, out, date, game.as_str()),
        _ => return Err("usage: profile-art <data-dir> <output-dir> <YYYY-MM-DD> [game]".into()),
    };
    let (month, day) = parse_date(date).ok_or("the date must look like 2026-12-24")?;
    let kind = match game {
        "" => games::on_day(day),
        name => Kind::named(name).ok_or_else(|| format!("no game is called {name}"))?,
    };
    let (data, out) = (Path::new(data), Path::new(out));
    fs::create_dir_all(out)?;

    let calendar = read_json(&data.join("calendar.json"))?;
    let calendar = &calendar["data"]["user"]["contributionsCollection"]["contributionCalendar"];
    let total = calendar["totalContributions"].as_u64().ok_or("calendar has no total")?;
    let year = Year::new(&parse_weeks(calendar).ok_or("calendar has no weeks")?);

    let mut repos = parse_repos(&read_json(&data.join("user-repos.json"))?);
    repos.extend(parse_repos(&read_json(&data.join("org-repos.json"))?));
    // ISO 8601 timestamps sort chronologically as text.
    repos.sort_by(|a, b| b.pushed_at.cmp(&a.pushed_at));
    repos.truncate(3);

    let snowing = month == 12;
    let header = if snowing { winter::render(&repos, total) } else { terminal::render(&repos, total) };
    fs::write(out.join("terminal.svg"), header)?;
    // Seeding by day makes each day's playthrough a little different.
    fs::write(out.join("game.gif"), recorder::record(kind, &year, snowing, day as u32)?)?;
    println!("drew {}", kind.title());
    Ok(())
}

/// The month, and the number of days since 1970.
fn parse_date(date: &str) -> Option<(i64, i64)> {
    let mut parts = date.split('-').map(|part| part.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // Counting years from March puts the leap day last.
    let (years, months) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    let leap_days = years.div_euclid(4) - years.div_euclid(100) + years.div_euclid(400);
    Some((month, years * 365 + leap_days + (153 * months + 2) / 5 + day - 719_469))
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
            days.iter().map(|d| d["contributionCount"].as_u64()).collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_days_since_1970() {
        assert_eq!(parse_date("1970-01-01"), Some((1, 0)));
        assert_eq!(parse_date("2000-03-01"), Some((3, 11_017)));
        assert_eq!(parse_date("2026-12-24"), Some((12, 20_811)));
        assert_eq!(parse_date("2026-13-01"), None);
        assert_eq!(parse_date("12"), None);
    }
}
