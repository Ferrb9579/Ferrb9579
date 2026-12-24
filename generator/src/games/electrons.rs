//! "I force electrons to do math."
//!
//! Every commit day lets an electron loose. A proton rounds them up and drags
//! them into a ripple-carry adder, which sums the year's contributions in binary.

use super::{Game, Sparks};
use crate::{
    canvas::{BG, CELL, Canvas, DIM, GOLD, HOT, LEVEL, MID, RED, TEAL, WHITE, WIDTH},
    rng::Rng,
    year::{DAYS, WEEKS, Year},
};
use std::{collections::VecDeque, f32::consts::TAU};

const RIGHT: f32 = WIDTH as f32;
/// The chamber the electrons bounce around in.
const CEILING: f32 = 62.0;
const FLOOR: f32 = 128.0;
const FUNNEL: (f32, f32) = (RIGHT / 2.0, FLOOR - 4.0);
const BUS: i32 = 135;
const ADDER: i32 = 144;
const PROTON_SPEED: f32 = 6.5;
const PULL: f32 = 64.0;
const CATCH: f32 = 22.0;
const PIPE_SPEED: f32 = 11.0;
/// Distance between electrons in the pipe, which gives each addition a head start.
const PIPE_GAP: f32 = 2.0 * PIPE_SPEED;
/// Ticks over which the days are released, leaving time to round up the last ones.
const RELEASE_TIME: f32 = 1570.0;

type Point = (f32, f32);

struct Electron {
    at: Point,
    speed: Point,
    count: u64,
}

/// One number moving through the adder, a bit per tick, lowest first.
struct Addition {
    number: u64,
    bit: usize,
    carry: bool,
}

pub struct Electrons {
    /// Week, weekday and count of the days still to come.
    days: VecDeque<(usize, usize, u64)>,
    levels: [[u8; DAYS]; WEEKS],
    release_every: f32,
    released: usize,
    free: Vec<Electron>,
    /// Counts of the electrons in orbit.
    orbit: Vec<u64>,
    capacity: usize,
    delivering: bool,
    proton: Point,
    /// How far each electron is along the pipe, and its count.
    pipe: VecDeque<(f32, u64)>,
    additions: Vec<Addition>,
    register: Vec<bool>,
    /// Ticks each output bit stays highlighted after it changes.
    glow: Vec<u8>,
    sum: u64,
    total: u64,
    tick: usize,
    sparks: Sparks,
}

impl Electrons {
    pub fn new(year: &Year, _: &mut Rng) -> Self {
        let days: VecDeque<_> =
            year.active().map(|(week, day, _)| (week, day, year.counts[week][day])).collect();
        let total: u64 = days.iter().map(|day| day.2).sum();
        // Enough bits for the total, but never so few that the circuit looks empty.
        let bits = (u64::BITS - total.leading_zeros()).max(8) as usize;
        Self {
            release_every: (RELEASE_TIME / days.len().max(1) as f32).min(12.0),
            released: 0,
            capacity: (days.len() / 24).clamp(5, 16),
            days,
            levels: year.levels,
            free: Vec::new(),
            orbit: Vec::new(),
            delivering: false,
            proton: (RIGHT / 2.0, 95.0),
            pipe: VecDeque::new(),
            additions: Vec::new(),
            register: vec![false; bits],
            glow: vec![0; bits],
            sum: 0,
            total,
            tick: 0,
            sparks: Sparks::default(),
        }
    }

    /// Left edge and width of the full adder for a bit. The lowest is rightmost.
    fn adder(&self, bit: usize) -> (i32, i32) {
        let width = (WIDTH - 8) / self.register.len() as i32;
        let margin = (WIDTH - width * self.register.len() as i32) / 2;
        (margin + (self.register.len() - 1 - bit) as i32 * width, width)
    }

    fn pipe_length(&self) -> f32 {
        let (left, width) = self.adder(0);
        (left + width / 2) as f32 - FUNNEL.0 + (ADDER - FUNNEL.1 as i32) as f32
    }

    /// Down from the funnel, along the bus, then down into the lowest bit.
    fn along_pipe(&self, distance: f32) -> Point {
        let (left, width) = self.adder(0);
        let down = BUS as f32 - FUNNEL.1;
        let across = (left + width / 2) as f32 - FUNNEL.0;
        let after = distance - down;
        if after < 0.0 {
            (FUNNEL.0, FUNNEL.1 + distance)
        } else {
            (FUNNEL.0 + after.min(across), BUS as f32 + (after - across).max(0.0))
        }
    }

    fn release(&mut self, rng: &mut Rng) {
        if let Some((week, day, count)) = self.days.pop_front() {
            let at = (week as f32 * 8.0 + 3.0, day as f32 * 8.0 + 5.0);
            self.sparks.burst(rng, at, LEVEL + self.levels[week][day], 3);
            self.free.push(Electron { at, speed: (rng.range(-1.5, 1.5), 3.0), count });
        }
    }

    fn drift(&mut self, rng: &mut Rng) {
        let places: Vec<Point> = self.free.iter().map(|electron| electron.at).collect();
        let proton = self.proton;
        let pulling = !self.delivering;
        for (i, electron) in self.free.iter_mut().enumerate() {
            let mut push = (rng.range(-0.25, 0.25), rng.range(-0.25, 0.25));
            // Like charges repel.
            for (_, other) in places.iter().enumerate().filter(|(j, _)| *j != i) {
                let (dx, dy) = (electron.at.0 - other.0, electron.at.1 - other.1);
                let distance = dx.hypot(dy).max(1.0);
                if distance < 26.0 {
                    push.0 += dx / distance * 3.0 / distance;
                    push.1 += dy / distance * 3.0 / distance;
                }
            }
            // Opposites attract.
            let (dx, dy) = (proton.0 - electron.at.0, proton.1 - electron.at.1);
            let distance = dx.hypot(dy).max(1.0);
            if pulling && distance < PULL {
                push.0 += dx / distance * 0.9;
                push.1 += dy / distance * 0.9;
            }
            electron.speed.0 = (electron.speed.0 + push.0) * 0.95;
            electron.speed.1 = (electron.speed.1 + push.1) * 0.95;
            electron.at.0 += electron.speed.0;
            electron.at.1 += electron.speed.1;
            if !(4.0..RIGHT - 4.0).contains(&electron.at.0) {
                electron.at.0 = electron.at.0.clamp(4.0, RIGHT - 4.0);
                electron.speed.0 *= -1.0;
            }
            if electron.at.1 > FLOOR - 5.0 {
                electron.at.1 = FLOOR - 5.0;
                electron.speed.1 = -electron.speed.1.abs();
            } else if electron.at.1 < CEILING + 5.0 {
                // New arrivals fall in; the rest bounce back.
                electron.speed.1 = electron.speed.1.abs().max(1.0);
            }
        }
    }

    fn wrangle(&mut self) {
        let nearest = |a: &&Electron, b: &&Electron| {
            let distance = |e: &Electron| (e.at.0 - self.proton.0).hypot(e.at.1 - self.proton.1);
            distance(a).total_cmp(&distance(b))
        };
        let last = self.free.is_empty() && self.days.is_empty();
        if self.orbit.len() >= self.capacity || last && !self.orbit.is_empty() {
            self.delivering = true;
        }
        let target = if self.delivering {
            (FUNNEL.0, FUNNEL.1 - 16.0)
        } else {
            let electron = self.free.iter().min_by(nearest);
            electron.map_or((RIGHT / 2.0, 95.0), |e| (e.at.0, e.at.1.clamp(CEILING + 18.0, FLOOR - 18.0)))
        };
        let (dx, dy) = (target.0 - self.proton.0, target.1 - self.proton.1);
        let distance = dx.hypot(dy);
        let step = distance.min(PROTON_SPEED);
        if distance > 0.0 {
            self.proton.0 += dx / distance * step;
            self.proton.1 += dy / distance * step;
        }

        if self.delivering {
            if distance <= PROTON_SPEED {
                for count in self.orbit.drain(..) {
                    let behind = self.pipe.back().map_or(0.0, |last| (last.0 - PIPE_GAP).min(0.0));
                    self.pipe.push_back((behind, count));
                }
                self.delivering = false;
            }
            return;
        }
        let (proton, room) = (self.proton, self.capacity - self.orbit.len());
        let mut caught = 0;
        self.free.retain(|electron| {
            let close = (electron.at.0 - proton.0).hypot(electron.at.1 - proton.1) < CATCH;
            if close && caught < room {
                caught += 1;
                self.orbit.push(electron.count);
                return false;
            }
            true
        });
    }

    fn add(&mut self) {
        // Older numbers are always a few bits ahead, so many can be added at once.
        for addition in &mut self.additions {
            let bit = addition.bit;
            let ones = u8::from(self.register[bit])
                + u8::from(addition.number >> bit & 1 == 1)
                + u8::from(addition.carry);
            let output = ones % 2 == 1;
            if self.register[bit] != output {
                self.glow[bit] = 5;
            }
            self.register[bit] = output;
            addition.carry = ones > 1;
            addition.bit += 1;
        }
        let bits = self.register.len();
        self.additions.retain(|addition| {
            if addition.bit == bits {
                self.sum += addition.number;
            }
            addition.bit < bits
        });

        let end = self.pipe_length();
        for electron in &mut self.pipe {
            electron.0 += PIPE_SPEED;
        }
        while let Some(&(_, number)) = self.pipe.front().filter(|electron| electron.0 >= end) {
            self.pipe.pop_front();
            self.additions.push(Addition { number, bit: 0, carry: false });
        }
    }
}

fn draw_electron(canvas: &mut Canvas, (x, y): Point) {
    let (x, y) = (x as i32, y as i32);
    canvas.disc(x, y, 3, TEAL);
    canvas.rect(x - 1, y, 3, 1, BG);
}

impl Game for Electrons {
    fn step(&mut self, rng: &mut Rng) {
        self.tick += 1;
        self.sparks.step();
        for glow in &mut self.glow {
            *glow = glow.saturating_sub(1);
        }
        while !self.days.is_empty() && self.tick as f32 >= self.released as f32 * self.release_every {
            self.released += 1;
            self.release(rng);
        }
        self.drift(rng);
        self.wrangle();
        self.add();
    }

    fn draw(&self, canvas: &mut Canvas) {
        // The year, with the days still to come lit up.
        let next = self.days.front().map_or((WEEKS, 0), |day| (day.0, day.1));
        for (week, days) in self.levels.iter().enumerate() {
            for (day, &level) in days.iter().enumerate() {
                let color = match level {
                    0 => CELL,
                    _ if (week, day) < next => DIM,
                    level => LEVEL + level,
                };
                canvas.rect(week as i32 * 8, day as i32 * 8 + 1, 7, 7, color);
            }
        }

        // Chamber floor with a funnel in the middle, then the bus to the lowest bit.
        let funnel = FUNNEL.0 as i32;
        for (from, to) in [(0, funnel - 14), (funnel + 14, WIDTH)] {
            canvas.rect(from, FLOOR as i32, to - from, 2, MID);
        }
        for i in 0..5 {
            canvas.rect(funnel - 14 + i * 2, FLOOR as i32 + i, 3, 2, MID);
            canvas.rect(funnel + 11 - i * 2, FLOOR as i32 + i, 3, 2, MID);
        }
        let (left, width) = self.adder(0);
        let lowest = left + width / 2;
        canvas.rect(funnel, BUS - 3, 1, 4, MID);
        canvas.rect(funnel, BUS, lowest - funnel, 1, MID);
        canvas.rect(lowest, BUS, 1, ADDER - BUS, MID);

        for bit in 0..self.register.len() {
            let (left, width) = self.adder(bit);
            let on = self.register[bit];
            let color = match self.glow[bit] {
                0 if on => RED,
                0 => DIM,
                _ => {
                    if on {
                        WHITE
                    } else {
                        MID
                    }
                }
            };
            canvas.rect(left + 1, ADDER + 6, width - 4, 30, color);
            // The carry wire to the next bit.
            canvas.rect(left - 3, ADDER + 20, 4, 1, MID);
            if width >= 12 {
                let ink = if on { BG } else { HOT };
                canvas.text(left + (width - 9) / 2, ADDER + 16, if on { "1" } else { "0" }, ink);
            }
        }
        for addition in &self.additions {
            let (left, width) = self.adder(addition.bit);
            let input = addition.number >> addition.bit & 1 == 1;
            canvas.rect(left + 1, ADDER + 1, width - 4, 3, if input { TEAL } else { MID });
            if addition.carry {
                canvas.disc(left + width - 1, ADDER + 20, 3, GOLD);
            }
        }

        for &(distance, _) in self.pipe.iter().filter(|electron| electron.0 >= 0.0) {
            draw_electron(canvas, self.along_pipe(distance));
        }
        for electron in &self.free {
            draw_electron(canvas, electron.at);
        }

        let (x, y) = self.proton;
        if !self.delivering {
            // A pulse that closes in, like the pull itself.
            let radius = 34.0 - (self.tick % 16) as f32 * 1.4;
            for i in 0..20 {
                let angle = i as f32 * TAU / 20.0;
                canvas.rect(
                    (x + angle.cos() * radius) as i32,
                    (y + angle.sin() * radius * 0.8) as i32,
                    1,
                    1,
                    HOT,
                );
            }
        }
        canvas.disc(x as i32, y as i32, 8, RED);
        canvas.rect(x as i32 - 4, y as i32 - 1, 9, 3, WHITE);
        canvas.rect(x as i32 - 1, y as i32 - 4, 3, 9, WHITE);
        for i in 0..self.orbit.len() {
            // Three tilted rings, like the drawing of an atom everyone knows.
            let ring = (i % 3) as f32 * TAU / 6.0;
            let place = (i / 3) as f32 * TAU / self.orbit.len().div_ceil(3) as f32;
            let angle = self.tick as f32 * 0.22 + place + ring;
            let (along, over) = (angle.cos() * 21.0, angle.sin() * 7.0);
            let at = (x + along * ring.cos() - over * ring.sin(), y + along * ring.sin() + over * ring.cos());
            draw_electron(canvas, at);
        }
        self.sparks.draw(canvas);
    }

    fn score(&self) -> String {
        format!("SUM {}/{}", self.sum, self.total)
    }

    fn done(&self) -> bool {
        self.sum == self.total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_circuit_really_adds_up_the_year() {
        let mut rng = Rng::new(11);
        for density in [0.05, 0.5, 1.0] {
            let day = |rng: &mut Rng| if rng.unit() < density { rng.below(700) as u64 } else { 0 };
            let weeks: Vec<Vec<u64>> = (0..53).map(|_| (0..7).map(|_| day(&mut rng)).collect()).collect();
            let expected: u64 = weeks.iter().flatten().sum();
            let mut game = Electrons::new(&Year::new(&weeks), &mut rng);
            let ticks = (0..3000).take_while(|_| {
                game.step(&mut rng);
                !game.done()
            });
            let ticks = ticks.count();
            eprintln!("density {density} finished at {ticks}");
            let register = game.register.iter().rev().fold(0, |sum, &bit| sum * 2 + u64::from(bit));
            assert_eq!(register, expected);
            assert!(ticks < 1780, "took {ticks} ticks at density {density}");
        }
    }
}
