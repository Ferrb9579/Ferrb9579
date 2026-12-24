//! Each weekday is a lane, and the busiest days are the traffic.

use super::{Game, Sparks};
use crate::{
    canvas::{BG, CELL, Canvas, DIM, GOLD, HEIGHT, HOT, LEVEL, TEAL, WHITE, WIDTH},
    rng::Rng,
    year::{DAYS, WEEKS, Year},
};
use std::collections::{HashMap, VecDeque};

const LANE: i32 = 20;
const HOP: i32 = 16;
const COLUMNS: i32 = WIDTH / HOP;
/// Ticks per hop.
const PACE: u32 = 6;
/// The bank to start from is row 0, then one lane per weekday, then home.
const HOME: i32 = DAYS as i32 + 1;
const SPACING: f32 = 40.0;
const ROAD: f32 = WEEKS as f32 * SPACING;
const SPEEDS: [f32; DAYS] = [1.1, -1.6, 1.3, -2.1, 1.5, -1.2, 1.8];
/// How many hops ahead the frog can plan.
const FORESIGHT: u32 = 70;

const FROG: [&str; 7] =
    ["T.WT.TW.T", "TTTTTTTTT", "..TTTTT..", "..TTTTT..", ".TTTTTTT.", "TT.TTT.TT", "T.......T"];

struct Car {
    x: f32,
    length: f32,
    level: u8,
}

pub struct Frogger {
    lanes: [Vec<Car>; DAYS],
    /// Column and row.
    frog: (i32, i32),
    from: (i32, i32),
    plan: VecDeque<(i32, i32)>,
    homes: Vec<i32>,
    crossings: usize,
    tick: u32,
    sparks: Sparks,
}

impl Frogger {
    pub fn new(year: &Year, rng: &mut Rng) -> Self {
        let lanes = std::array::from_fn(|day| {
            let busy = (0..WEEKS).map(|week| (week, year.levels[week][day])).filter(|(_, l)| *l > 2);
            busy.map(|(week, level)| Car {
                x: week as f32 * SPACING,
                length: if level == 4 { 32.0 } else { 22.0 },
                level,
            })
            .collect()
        });
        let start = (rng.below(COLUMNS as usize) as i32, 0);
        Self {
            lanes,
            frog: start,
            from: start,
            plan: VecDeque::new(),
            homes: Vec::new(),
            crossings: 0,
            tick: 0,
            sparks: Sparks::default(),
        }
    }

    /// Left edge of a car on screen at some tick.
    fn position(car: &Car, lane: usize, tick: u32) -> f32 {
        (car.x + SPEEDS[lane] * tick as f32).rem_euclid(ROAD) - 60.0
    }

    fn safe(&self, (column, row): (i32, i32), tick: u32) -> bool {
        if !(1..HOME).contains(&row) {
            return true;
        }
        let lane = row as usize - 1;
        let middle = (column * HOP + HOP / 2) as f32;
        (0..=PACE).step_by(2).all(|later| {
            self.lanes[lane].iter().all(|car| {
                let left = Self::position(car, lane, tick + later);
                middle + 8.0 < left || middle - 8.0 > left + car.length
            })
        })
    }

    /// Searches through space and time for a way home that nothing drives through.
    fn plan_crossing(&self) -> VecDeque<(i32, i32)> {
        let mut from = HashMap::new();
        let mut queue = VecDeque::from([(self.frog, 0)]);
        while let Some((at, hops)) = queue.pop_front() {
            if at.1 == HOME {
                let mut plan = VecDeque::new();
                let mut state = (at, hops);
                while state.1 > 0 {
                    plan.push_front(state.0);
                    state = from[&state];
                }
                return plan;
            }
            if hops == FORESIGHT {
                continue;
            }
            for (dx, dy) in [(0, 1), (0, 0), (1, 0), (-1, 0), (0, -1)] {
                let next = ((at.0 + dx, at.1 + dy), hops + 1);
                let inside = (0..COLUMNS).contains(&next.0.0) && next.0.1 >= 0;
                let arrival = self.tick + hops * PACE;
                if inside && !from.contains_key(&next) && self.safe(next.0, arrival) {
                    from.insert(next, (at, hops));
                    queue.push_back(next);
                }
            }
        }
        VecDeque::new()
    }
}

impl Game for Frogger {
    fn step(&mut self, rng: &mut Rng) {
        self.sparks.step();
        if self.tick.is_multiple_of(PACE) {
            if self.frog.1 == HOME {
                self.crossings += 1;
                self.homes.push(self.frog.0);
                if self.homes.len() > 12 {
                    self.homes.remove(0);
                }
                let at = ((self.frog.0 * HOP + 8) as f32, 10.0);
                self.sparks.burst(rng, at, GOLD, 12);
                self.frog = (rng.below(COLUMNS as usize) as i32, 0);
                self.plan.clear();
            }
            if self.plan.is_empty() {
                self.plan = self.plan_crossing();
            }
            self.from = self.frog;
            self.frog = self.plan.pop_front().unwrap_or(self.frog);
        }
        self.tick += 1;
    }

    fn draw(&self, canvas: &mut Canvas) {
        let y = |row: i32| HEIGHT - 2 - (row + 1) * LANE;
        for row in [0, HOME] {
            canvas.rect(0, y(row), WIDTH, LANE, DIM);
        }
        for row in 2..HOME {
            for x in (4..WIDTH).step_by(24) {
                canvas.rect(x, y(row) + LANE - 1, 10, 1, CELL);
            }
        }
        for (lane, cars) in self.lanes.iter().enumerate() {
            let top = y(lane as i32 + 1) + 4;
            for car in cars {
                let left = Self::position(car, lane, self.tick) as i32;
                if left > WIDTH {
                    continue;
                }
                let (length, forward) = (car.length as i32, SPEEDS[lane] > 0.0);
                canvas.rect(left, top, length, 12, LEVEL + car.level);
                let front = if forward { left + length - 9 } else { left + 4 };
                canvas.rect(front, top + 2, 4, 8, BG);
                let lights = if forward { left + length - 1 } else { left };
                canvas.rect(lights, top + 1, 1, 3, GOLD);
                canvas.rect(lights, top + 8, 1, 3, GOLD);
            }
        }
        let paint = |c| if c == 'W' { WHITE } else { TEAL };
        for &column in &self.homes {
            canvas.rect(column * HOP, y(HOME) + 2, HOP - 1, LANE - 4, HOT);
            canvas.sprite(&FROG, column * HOP + 3, y(HOME) + 6, 1, paint);
        }
        let hop = ((self.tick.max(1) - 1) % PACE + 1) as f32 / PACE as f32;
        let blend = |a: i32, b: i32| a as f32 + (b - a) as f32 * (hop * 1.5).min(1.0);
        let x = blend(self.from.0 * HOP, self.frog.0 * HOP) as i32;
        let top = blend(y(self.from.1), y(self.frog.1)) as i32;
        canvas.sprite(&FROG, x - 1, top + 3, 2, paint);
        self.sparks.draw(canvas);
    }

    fn score(&self) -> String {
        format!("CROSSINGS {}", self.crossings)
    }
}
