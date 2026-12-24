//! Rust's crab flies through a gap for every week. Busy weeks sit higher.

use super::Game;
use crate::{
    canvas::{BG, Canvas, DIM, HEIGHT, LEVEL, MID, RED, WHITE, WIDTH},
    rng::Rng,
    year::{DAYS, WEEKS, Year},
};

const SPACING: f32 = 70.0;
const PIPE: f32 = 31.0;
const GAP: f32 = 64.0;
const SPEED: f32 = 2.2;
const X: f32 = 90.0;

const CRAB: [&str; 9] = [
    "RR.........RR",
    "R.R.......R.R",
    "RRR.WW.WW.RRR",
    ".RR.WK.WK.RR.",
    "..RRRRRRRRR..",
    ".RRRRRRRRRRR.",
    ".RRRKKKKKRRR.",
    "..RRRRRRRRR..",
    "..R.R...R.R..",
];

pub struct Flappy {
    /// Middle of each week's gap.
    gaps: [f32; WEEKS],
    levels: [[u8; DAYS]; WEEKS],
    scroll: f32,
    y: f32,
    fall: f32,
    flap: u32,
}

impl Flappy {
    pub fn new(year: &Year, _: &mut Rng) -> Self {
        let mut middle = HEIGHT as f32 / 2.0;
        let gaps = year.heights().map(|height| {
            let wanted = HEIGHT as f32 - 46.0 - height * (HEIGHT as f32 - 92.0);
            // Neighboring gaps stay close enough to reach.
            middle += (wanted - middle).clamp(-42.0, 42.0);
            middle
        });
        Self { gaps, levels: year.levels, scroll: 0.0, y: HEIGHT as f32 / 2.0, fall: 0.0, flap: 0 }
    }

    /// Left edge of a week's pipes on screen.
    fn pipe(&self, week: usize) -> f32 {
        (week as f32 + 3.0) * SPACING - self.scroll
    }

    fn passed(&self) -> usize {
        (0..WEEKS).filter(|&week| self.pipe(week) + PIPE < X - 13.0).count()
    }
}

impl Game for Flappy {
    fn step(&mut self, _: &mut Rng) {
        self.scroll += SPEED;
        self.flap = self.flap.saturating_sub(1);
        self.fall = (self.fall + 0.32).min(4.2);
        self.y += self.fall;

        let target = self.gaps.get(self.passed()).copied().unwrap_or(HEIGHT as f32 / 2.0);
        if self.y > target + 7.0 && self.fall > -0.9 {
            self.fall = -3.1;
            self.flap = 6;
        }
        for (week, gap) in self.gaps.iter().enumerate() {
            let left = self.pipe(week);
            if left < X + 12.0 && left + PIPE > X - 12.0 {
                self.y = self.y.clamp(gap - GAP / 2.0 + 9.0, gap + GAP / 2.0 - 9.0);
            }
        }
    }

    fn draw(&self, canvas: &mut Canvas) {
        for i in 0..24 {
            // A skyline far behind the pipes.
            let x = (i * 40) as f32 - self.scroll * 0.3 % 40.0;
            canvas.rect(x as i32, HEIGHT - 22 - i * 13 % 17, 30, 40, DIM);
        }
        for (week, gap) in self.gaps.iter().enumerate() {
            let left = self.pipe(week) as i32;
            if !(-40..WIDTH).contains(&left) {
                continue;
            }
            let (top, bottom) = ((gap - GAP / 2.0) as i32, (gap + GAP / 2.0) as i32);
            let (x, width) = (left, PIPE as i32);
            canvas.rect(x, 0, width, top, LEVEL + 1);
            canvas.rect(x, bottom, width, HEIGHT, LEVEL + 1);
            for column in 0..4 {
                for row in 0..2 {
                    let level = self.levels[week][(row as usize + column as usize * 2) % DAYS];
                    let color = if level > 0 { LEVEL + level } else { MID };
                    let x = left + column * 8;
                    canvas.rect(x, top - 14 - row * 8, 7, 7, color);
                    canvas.rect(x, bottom + 7 + row * 8, 7, 7, color);
                }
            }
            canvas.rect(left - 3, top - 6, PIPE as i32 + 6, 6, RED);
            canvas.rect(left - 3, bottom, PIPE as i32 + 6, 6, RED);
        }
        let (x, y) = (X as i32 - 13, self.y as i32 - 9);
        let claws = if self.flap > 0 { 3 } else { 0 };
        let paint = |c| match c {
            'W' => WHITE,
            'K' => BG,
            _ => RED,
        };
        // The claws are the wings.
        canvas.sprite(&CRAB[..2], x, y + claws, 2, paint);
        canvas.sprite(&CRAB[2..], x, y + 4, 2, paint);
    }

    fn score(&self) -> String {
        format!("WEEKS {}/{WEEKS}", self.passed())
    }

    fn done(&self) -> bool {
        self.passed() == WEEKS
    }
}
