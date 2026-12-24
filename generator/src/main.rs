//! Records the profile's `game.gif` from live GitHub data.
//!
//! Usage: `profile-art <data-dir> <output-dir> <YYYY-MM-DD> [game]`, after
//! `fetch.sh <data-dir>`. The date picks the game, and it snows in December's games.

mod canvas;
mod games;
mod recorder;
mod rng;
mod year;

use games::Kind;
use serde_json::Value;
use std::{env, error::Error, fs, path::Path};
use year::Year;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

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
    let year = Year::new(&parse_weeks(calendar).ok_or("calendar has no weeks")?);

    // Seeding by day makes each day's playthrough a little different.
    fs::write(out.join("game.gif"), recorder::record(kind, &year, month == 12, day as u32)?)?;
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
