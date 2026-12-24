//! A platformer: every week is a platform, days off are pits, commits are snowflakes.

use super::{Game, Sparks};
use crate::{
    canvas::{BG, CELL, Canvas, DIM, GOLD, HEIGHT, LEVEL, MID, RED, SNOW, WHITE, WIDTH},
    rng::Rng,
    year::{DAYS, WEEKS, Year},
};

const WEEK: f32 = 64.0;
const SPEED: f32 = 2.0;
const GRAVITY: f32 = 0.36;
/// Where the snowman stays on screen.
const X: f32 = 110.0;
const PIT: f32 = 44.0;
const END: f32 = WEEKS as f32 * WEEK;

const BODY: [&str; 13] = [
    "...HHHHH...",
    "...HHHHH...",
    "..RRRRRRR..",
    ".HHHHHHHHH.",
    "...WWWWW...",
    "...WWKWKO..",
    "...WWWWW...",
    "..RRRRRRR..",
    "..WWWWWWW..",
    ".WWWWWKWWW.",
    ".WWWWWWWWW.",
    ".WWWWWKWWW.",
    "..WWWWWWW..",
];
const FEET: [[&str; 2]; 3] =
    [["..KK...KK..", "..KK......."], ["...KK.KK...", ".......KK.."], [".KK.....KK.", "..........."]];
const FLAME: [[&str; 8]; 2] = [
    ["....R....", "...RR....", "..RRRR.R.", ".RRGRRRR.", ".RGGGRRR.", "RRGKGKGRR", "RGGGGGGGR", ".RGGGGGR."],
    [".....R...", "..R.RR...", "..RRRRR..", ".RRRGRRR.", "RRRGGGRR.", "RRGKGKGRR", "RGGGGGGGR", ".RGGGGGR."],
];

struct Flake {
    x: f32,
    y: f32,
    level: u8,
}

pub struct Snowman {
    /// Top of each week's platform, or none where the whole week was off.
    ground: [Option<f32>; WEEKS],
    levels: [[u8; DAYS]; WEEKS],
    flakes: Vec<Flake>,
    total: usize,
    flames: Vec<(f32, f32)>,
    balls: Vec<(f32, f32, f32)>,
    /// Distance run; the snowman's feet are at `X + scroll`.
    scroll: f32,
    feet: f32,
    rise: f32,
    grounded: bool,
    squash: u32,
    tick: u32,
    sparks: Sparks,
}

impl Snowman {
    pub fn new(year: &Year, _: &mut Rng) -> Self {
        let heights = year.heights();
        let ground = std::array::from_fn(|week| {
            // The run starts and ends on solid snow.
            let solid = heights[week] > 0.0 || week < 3 || week == WEEKS - 1;
            // Ranked, so one enormous week does not flatten all the others.
            let quieter = heights.iter().filter(|&&other| other < heights[week]).count();
            let steps = quieter * 6 / WEEKS;
            solid.then_some(HEIGHT as f32 - 34.0 - steps as f32 * 13.0)
        });
        let mut game = Self {
            ground,
            levels: year.levels,
            flakes: Vec::new(),
            total: 0,
            flames: Vec::new(),
            balls: Vec::new(),
            scroll: 0.0,
            feet: 0.0,
            rise: 0.0,
            grounded: true,
            squash: 0,
            tick: 0,
            sparks: Sparks::default(),
        };
        game.feet = ground[0].unwrap_or(HEIGHT as f32);
        for (week, day, level) in year.active() {
            let x = week as f32 * WEEK + 8.0 + day as f32 * 8.0;
            let arc = 9.0 - (day as f32 - 3.0).powi(2);
            game.flakes.push(Flake { x, y: ground[week].unwrap_or(0.0) - 17.0 - arc * 1.6, level });
        }
        game.total = game.flakes.len();
        for week in (4..WEEKS - 1).filter(|week| week % 3 == 1) {
            if let Some(top) = ground[week] {
                game.flames.push((week as f32 * WEEK + WEEK / 2.0, top));
            }
        }
        game
    }

    /// Height of the snow at a point of the world, if there is any.
    fn top(&self, x: f32) -> Option<f32> {
        let week = (x / WEEK).max(0.0) as usize;
        let into = x - week as f32 * WEEK;
        let edge = (WEEK - PIT) / 2.0;
        match self.ground.get(week) {
            Some(Some(top)) => Some(*top),
            // Ledges on both sides of a pit, level with the week next to them.
            Some(None) if into < edge => self.ground[week - 1].or(Some(HEIGHT as f32 - 34.0)),
            Some(None) if into > WEEK - edge => {
                self.ground.get(week + 1).copied().flatten().or(Some(HEIGHT as f32 - 34.0))
            }
            Some(None) => None,
            None => self.ground[WEEKS - 1],
        }
    }

    fn jump(&mut self, height: f32) {
        self.rise = -(2.0 * GRAVITY * height).sqrt();
        self.grounded = false;
    }

    fn think(&mut self) {
        let x = X + self.scroll;
        let ahead = (1..=9).map(|i| self.top(x + i as f32 * 3.0));
        let mut climb: f32 = 0.0;
        let mut pit = false;
        for top in ahead {
            match top {
                Some(top) => climb = climb.max(self.feet - top),
                None => pit = true,
            }
        }
        if pit && self.top(x + 5.0).is_none() {
            // Clear the pit and whatever stands on the other side.
            let beyond = self.top(x + PIT + 10.0).map_or(0.0, |top| (self.feet - top).max(0.0));
            self.jump(beyond.max(16.0) + 16.0);
        } else if climb > 2.0 && !pit {
            self.jump(climb + 12.0);
        }
    }
}

impl Game for Snowman {
    fn step(&mut self, rng: &mut Rng) {
        self.tick += 1;
        self.sparks.step();
        self.squash = self.squash.saturating_sub(1);
        if self.done() {
            return;
        }
        self.scroll += SPEED;
        for spark in &mut self.sparks.0 {
            spark.at.0 -= SPEED;
        }
        let x = X + self.scroll;

        if self.grounded {
            self.think();
        }
        self.rise += GRAVITY;
        self.feet += self.rise;
        match self.top(x) {
            Some(top) if self.feet >= top => {
                if !self.grounded && self.rise > 2.0 {
                    self.squash = 4;
                    self.sparks.burst(rng, (X, top), WHITE, 6);
                }
                (self.feet, self.rise, self.grounded) = (top, 0.0, true);
            }
            _ => self.grounded = false,
        }

        let feet = self.feet;
        let sparks = &mut self.sparks;
        self.flakes.retain(|flake| {
            let caught = (flake.x - x).abs() < 11.0 && (flake.y - feet + 14.0).abs() < 22.0;
            if caught {
                sparks.burst(rng, (flake.x - x + X, flake.y), LEVEL + flake.level, 3);
            }
            !caught
        });

        // One snowball for each flame that comes within reach.
        let target = self.flames.iter().find(|flame| (30.0..95.0).contains(&(flame.0 - x)));
        if let Some(&(_, top)) = target
            && self.balls.is_empty()
        {
            let start = feet - 16.0;
            self.balls.push((x + 10.0, start, (top - 7.0 - start) / 18.0));
        }
        let flames = &mut self.flames;
        self.balls.retain_mut(|ball| {
            ball.0 += SPEED + 3.4;
            ball.1 += ball.2;
            let hit = flames.iter().position(|flame| (flame.0 - ball.0).abs() < 7.0);
            if let Some(hit) = hit {
                let (at, top) = flames.remove(hit);
                sparks.burst(rng, (at - x + X, top - 8.0), SNOW, 12);
            }
            hit.is_none() && ball.0 - x < 240.0
        });
    }

    fn draw(&self, canvas: &mut Canvas) {
        // Hills far away, moving slower the farther they are.
        for (speed, base, size, color) in [(0.15, 120.0, 34.0, CELL), (0.35, 142.0, 24.0, DIM)] {
            for x in 0..WIDTH {
                let at = (x as f32 + self.scroll * speed) / size;
                let y = base - ((at * 0.7).sin() + (at * 0.31).sin() * 1.4) * size * 0.45;
                canvas.rect(x, y as i32, 1, HEIGHT, color);
            }
        }

        let first = (self.scroll / WEEK) as usize;
        for week in first..first + 8 {
            let left = (week as f32 * WEEK - self.scroll) as i32;
            for column in 0..8 {
                let x = left + column * 8;
                let Some(top) = self.top(week as f32 * WEEK + column as f32 * 8.0 + 4.0) else { continue };
                let top = top as i32;
                canvas.rect(x, top, 8, HEIGHT, LEVEL + 1);
                for row in 0..2 {
                    // The week's own days are the bricks.
                    let level = self.levels.get(week).map_or(1, |days| days[(row + column) as usize % DAYS]);
                    canvas.rect(x, top + 5 + row * 8, 7, 7, if level > 0 { LEVEL + level } else { MID });
                }
                canvas.rect(x, top, 8, 4, WHITE);
                if column % 3 == 1 {
                    canvas.rect(x + 2, top + 4, 4, 2, WHITE);
                }
            }
        }

        for flake in &self.flakes {
            let (x, y) = ((flake.x - self.scroll) as i32, flake.y as i32 + (self.tick / 10 % 2) as i32);
            let color = if flake.level > 2 { WHITE } else { SNOW };
            canvas.rect(x - 2, y, 5, 1, color);
            canvas.rect(x, y - 2, 1, 5, color);
            canvas.rect(x - 1, y - 1, 3, 3, color);
        }
        let paint = |c| match c {
            'H' | 'K' => BG,
            'R' => RED,
            'O' | 'G' => GOLD,
            _ => WHITE,
        };
        for &(x, top) in &self.flames {
            let frame = &FLAME[(self.tick / 5 % 2) as usize];
            canvas.sprite(frame, (x - self.scroll) as i32 - 9, top as i32 - 16, 2, paint);
        }
        for ball in &self.balls {
            canvas.disc((ball.0 - self.scroll) as i32, ball.1 as i32, 2, WHITE);
        }

        // The finish: a flag on the last platform.
        let pole = (END - WEEK / 2.0 - self.scroll) as i32;
        if let Some(top) = self.ground[WEEKS - 1] {
            canvas.rect(pole, top as i32 - 44, 2, 44, WHITE);
            for i in 0..6 {
                canvas.rect(pole + 2, top as i32 - 44 + i, 22 - (i - 3).abs() * 2, 2, RED);
            }
        }

        let frame = if self.grounded { &FEET[(self.tick / 4 % 2) as usize] } else { &FEET[2] };
        let bob = if self.grounded { (self.tick / 4 % 2) as i32 } else { 0 };
        let feet = self.feet as i32;
        let sink = if self.squash > 0 { 3 } else { 0 };
        canvas.sprite(frame, X as i32 - 11, feet - 4, 2, |_| DIM);
        // An outline keeps the hat visible against the sky.
        canvas.rect(X as i32 - 7, feet - 31 + sink - bob, 14, 7, SNOW);
        canvas.sprite(&BODY, X as i32 - 11, feet - 30 + sink - bob, 2, paint);
        self.sparks.draw(canvas);
    }

    fn score(&self) -> String {
        format!("SNOWFLAKES {}/{}", self.total - self.flakes.len(), self.total)
    }

    fn done(&self) -> bool {
        X + self.scroll >= END - WEEK / 2.0
    }
}
