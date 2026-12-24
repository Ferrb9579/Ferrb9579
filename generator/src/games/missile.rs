//! A year of commits rains down, day by day, on six cities.

use super::{Game, Sparks};
use crate::{
    canvas::{Canvas, DIM, GOLD, HEIGHT, HOT, LEVEL, MID, RED, WHITE, WIDTH},
    rng::Rng,
    year::Year,
};
use std::collections::VecDeque;

const GROUND: f32 = HEIGHT as f32 - 8.0;
const BATTERIES: [f32; 3] = [18.0, WIDTH as f32 / 2.0, WIDTH as f32 - 18.0];
const CITIES: [f32; 6] = [64.0, 110.0, 156.0, 268.0, 314.0, 360.0];
const CITY: [&str; 6] =
    ["......#......", "..#...##..#..", "..##..##..#..", "#.##.####.##.", "#############", "#############"];
const INTERCEPTOR: f32 = 7.0;
const BLAST: i32 = 14;
const BLAST_TIME: i32 = 28;

struct Bomb {
    from: (f32, f32),
    at: (f32, f32),
    speed: (f32, f32),
    level: u8,
    targeted: bool,
}

struct Shot {
    from: (f32, f32),
    at: (f32, f32),
    to: (f32, f32),
}

pub struct Missile {
    queue: VecDeque<(f32, u8)>,
    total: usize,
    stopped: usize,
    bombs: Vec<Bomb>,
    shots: Vec<Shot>,
    /// Where each explosion is and how long it has burned.
    blasts: Vec<((f32, f32), i32)>,
    /// Time until each city is rebuilt.
    ruined: [u32; 6],
    tick: u32,
    sparks: Sparks,
}

impl Missile {
    pub fn new(year: &Year, _: &mut Rng) -> Self {
        let queue: VecDeque<(f32, u8)> =
            year.active().map(|(week, _, level)| (week as f32 * 8.0 + 4.0, level)).collect();
        Self {
            total: queue.len(),
            queue,
            stopped: 0,
            bombs: Vec::new(),
            shots: Vec::new(),
            blasts: Vec::new(),
            ruined: [0; 6],
            tick: 0,
            sparks: Sparks::default(),
        }
    }

    fn launch(&mut self, rng: &mut Rng) {
        if let Some((x, level)) = self.queue.pop_front() {
            let target = CITIES[rng.below(CITIES.len())];
            let time = (GROUND + 4.0) / (0.7 + 0.12 * f32::from(level));
            self.bombs.push(Bomb {
                from: (x, 0.0),
                at: (x, 0.0),
                speed: ((target - x) / time, GROUND / time),
                level,
                targeted: false,
            });
        }
    }

    fn intercept(&mut self) {
        let bombs = self.bombs.iter_mut().filter(|bomb| !bomb.targeted && bomb.at.1 > 34.0);
        let Some(bomb) = bombs.max_by(|a, b| a.at.1.total_cmp(&b.at.1)) else { return };
        let near = |a: &f32, b: &f32| (a - bomb.at.0).abs().total_cmp(&(b - bomb.at.0).abs());
        let from = (BATTERIES.into_iter().min_by(near).unwrap_or(BATTERIES[1]), GROUND - 6.0);
        // Aim where the bomb will be when the shot arrives.
        let mut to = bomb.at;
        for _ in 0..4 {
            let time = (to.0 - from.0).hypot(to.1 - from.1) / INTERCEPTOR;
            to = (bomb.at.0 + bomb.speed.0 * time, bomb.at.1 + bomb.speed.1 * time);
        }
        bomb.targeted = true;
        self.shots.push(Shot { from, at: from, to });
    }
}

fn blast_radius(age: i32) -> i32 {
    // Grows, then shrinks.
    BLAST - (age - BLAST_TIME / 2).abs() * BLAST / (BLAST_TIME / 2)
}

impl Game for Missile {
    fn step(&mut self, rng: &mut Rng) {
        self.tick += 1;
        self.sparks.step();
        self.ruined = self.ruined.map(|time| time.saturating_sub(1));
        if self.tick.is_multiple_of(6) {
            self.launch(rng);
        }
        if self.tick.is_multiple_of(5) {
            self.intercept();
        }

        let blasts = &mut self.blasts;
        self.shots.retain_mut(|shot| {
            let (dx, dy) = (shot.to.0 - shot.at.0, shot.to.1 - shot.at.1);
            let left = dx.hypot(dy);
            if left <= INTERCEPTOR {
                blasts.push((shot.to, 0));
                return false;
            }
            shot.at.0 += dx / left * INTERCEPTOR;
            shot.at.1 += dy / left * INTERCEPTOR;
            true
        });
        blasts.retain_mut(|blast| {
            blast.1 += 1;
            blast.1 < BLAST_TIME
        });

        let mut chain = Vec::new();
        self.bombs.retain_mut(|bomb| {
            bomb.at.0 += bomb.speed.0;
            bomb.at.1 += bomb.speed.1;
            let caught = blasts
                .iter()
                .any(|&((x, y), age)| (x - bomb.at.0).hypot(y - bomb.at.1) <= blast_radius(age) as f32 + 1.0);
            if caught {
                self.stopped += 1;
                self.sparks.burst(rng, bomb.at, LEVEL + bomb.level, 5);
            } else if bomb.at.1 >= GROUND - 4.0 {
                chain.push((bomb.at, 0));
                for (city, ruined) in CITIES.iter().zip(&mut self.ruined) {
                    if (city - bomb.at.0).abs() < 16.0 {
                        *ruined = 150;
                    }
                }
                return false;
            }
            !caught
        });
        blasts.extend(chain);
    }

    fn draw(&self, canvas: &mut Canvas) {
        for bomb in &self.bombs {
            canvas.line(bomb.from, bomb.at, if bomb.level > 2 { MID } else { DIM });
            canvas.rect(bomb.at.0 as i32 - 1, bomb.at.1 as i32 - 1, 3, 3, LEVEL + bomb.level.max(2));
        }
        for shot in &self.shots {
            canvas.line(shot.from, shot.at, HOT);
            canvas.rect(shot.at.0 as i32 - 1, shot.at.1 as i32 - 1, 2, 2, WHITE);
        }
        for &((x, y), age) in &self.blasts {
            let radius = blast_radius(age);
            canvas.disc(x as i32, y as i32, radius, if age / 3 % 2 == 0 { RED } else { GOLD });
            canvas.disc(x as i32, y as i32, radius * 3 / 5, WHITE);
        }
        canvas.rect(0, GROUND as i32, WIDTH, 8, LEVEL + 2);
        for x in BATTERIES {
            for i in 0..5 {
                canvas.rect(x as i32 - 4 - i * 2, GROUND as i32 - 5 + i, 8 + i * 4, 1, HOT);
            }
        }
        for (x, ruined) in CITIES.into_iter().zip(self.ruined) {
            let (rows, color) = if ruined > 0 { (&CITY[4..], MID) } else { (&CITY[..], HOT) };
            canvas.sprite(rows, x as i32 - 13, GROUND as i32 - rows.len() as i32 * 2, 2, |_| color);
        }
        self.sparks.draw(canvas);
    }

    fn score(&self) -> String {
        format!("STOPPED {}/{}", self.stopped, self.total)
    }

    fn done(&self) -> bool {
        self.queue.is_empty() && self.bombs.is_empty()
    }
}
