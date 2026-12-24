//! The contribution calendar, shaped for the games.

pub const WEEKS: usize = 53;
pub const DAYS: usize = 7;

pub struct Year {
    /// Contributions per week and weekday, oldest first.
    pub counts: [[u64; DAYS]; WEEKS],
    /// 0 for a day off, then 1 to 4 by quartile of the active days.
    pub levels: [[u8; DAYS]; WEEKS],
}

impl Year {
    /// Keeps the latest 53 weeks. Missing weeks and days count as days off.
    pub fn new(weeks: &[Vec<u64>]) -> Self {
        let mut counts = [[0; DAYS]; WEEKS];
        for (to, from) in counts.iter_mut().rev().zip(weeks.iter().rev()) {
            for (day, &count) in to.iter_mut().zip(from) {
                *day = count;
            }
        }
        let mut active: Vec<u64> = counts.iter().flatten().copied().filter(|&n| n > 0).collect();
        active.sort_unstable();
        let cuts = [1, 2, 3].map(|q| active.get(active.len() * q / 4).copied().unwrap_or(1));
        let levels = counts.map(|week| {
            week.map(|n| match n {
                0 => 0,
                _ => 1 + cuts.iter().filter(|&&cut| n >= cut).count() as u8,
            })
        });
        Self { counts, levels }
    }

    /// Week, weekday and level of every active day, oldest first.
    pub fn active(&self) -> impl Iterator<Item = (usize, usize, u8)> + '_ {
        self.levels.iter().enumerate().flat_map(|(week, days)| {
            days.iter()
                .enumerate()
                .filter(|(_, level)| **level > 0)
                .map(move |(day, &level)| (week, day, level))
        })
    }

    /// Each week's total from 0 to 1, on a log scale so one huge week can't flatten the rest.
    pub fn heights(&self) -> [f32; WEEKS] {
        let totals = self.counts.map(|week| (1.0 + week.iter().sum::<u64>() as f32).ln());
        let most = totals.iter().copied().fold(1.0, f32::max);
        totals.map(|total| total / most)
    }
}
