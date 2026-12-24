use super::{Cell, Game, STEPS, first_step};
use crate::{
    canvas::{BG, BLUE, Canvas, GOLD, HOT, LEVEL, PINK, RED, TEAL, WHITE, WIDTH},
    rng::Rng,
    year::{WEEKS, Year},
};
use std::collections::HashMap;

/// One corridor per weekday, with walls between them.
const MAZE: Cell = (WEEKS as i32, 15);
const TOP: i32 = 32;
const START: Cell = (0, 7);
const POWER: u32 = 150;
/// How long an eaten ghost stays away.
const TIME_OUT: u32 = 90;
/// Ghosts this close to their home are left alone, and only return once the coast is clear.
const HOME_TURF: i32 = 9;
const GHOST: [&str; 6] = [".#####.", "#######", "#oo#oo#", "#ox#ox#", "#######", "#######"];
const HOMES: [Cell; 4] = [(52, 1), (52, 7), (52, 13), (40, 7)];
const COLORS: [u8; 4] = [RED, PINK, GOLD, TEAL];

struct Ghost {
    home: Cell,
    at: Cell,
    before: Cell,
    /// Set by a power pellet, cleared by being eaten: nobody is eaten twice per pellet.
    scared: bool,
    away: u32,
}

impl Ghost {
    fn at_home(home: Cell) -> Self {
        Self { home, at: home, before: home, scared: false, away: 0 }
    }

    fn dangerous(&self) -> bool {
        !self.scared && self.away == 0
    }
}

fn distance(a: Cell, b: Cell) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

pub struct PacMan {
    /// Pellets, and whether each one is a power pellet.
    pellets: HashMap<Cell, bool>,
    total: usize,
    at: Cell,
    facing: Cell,
    ghosts: [Ghost; 4],
    power: u32,
    eaten: u32,
    tick: u32,
}

impl PacMan {
    pub fn new(year: &Year, _: &mut Rng) -> Self {
        let mut pellets: HashMap<Cell, bool> =
            year.active().map(|(x, y, _)| (corridor(x, y), false)).collect();
        // The biggest day of every seven weeks is a power pellet.
        for first in (0..WEEKS).step_by(7) {
            let days = year.active().filter(|day| (first..first + 7).contains(&day.0));
            if let Some((x, y, _)) = days.max_by_key(|&(x, y, _)| year.counts[x][y]) {
                pellets.insert(corridor(x, y), true);
            }
        }
        Self {
            total: pellets.len(),
            pellets,
            at: START,
            facing: (1, 0),
            ghosts: HOMES.map(Ghost::at_home),
            power: 0,
            eaten: 0,
            tick: 0,
        }
    }

    fn walk(&mut self) {
        let danger = |at: Cell| {
            let ghosts = self.ghosts.iter().filter(|ghost| ghost.dangerous());
            ghosts.map(|ghost| distance(ghost.at, at)).min().unwrap_or(99)
        };
        let prey = |at: Cell| {
            self.ghosts.iter().any(|ghost| {
                ghost.scared
                    && ghost.at == at
                    && distance(at, ghost.home) > HOME_TURF
                    && distance(at, self.at) < 9
            })
        };
        let safe = |at: Cell| !wall(at) && danger(at) > 3;
        let next = (self.power > 20)
            .then(|| first_step(MAZE, self.at, safe, prey))
            .flatten()
            .or_else(|| first_step(MAZE, self.at, safe, |at| self.pellets.contains_key(&at)))
            .or_else(|| {
                let around = STEPS.map(|(dx, dy)| (self.at.0 + dx, self.at.1 + dy));
                around.into_iter().filter(|&at| !wall(at)).max_by_key(|&at| danger(at))
            });
        if let Some(next) = next {
            self.facing = (next.0 - self.at.0, next.1 - self.at.1);
            self.at = next;
        }
        if self.pellets.remove(&self.at) == Some(true) {
            self.power = POWER;
            for ghost in self.ghosts.iter_mut().filter(|ghost| ghost.away == 0) {
                ghost.scared = true;
            }
        }
    }

    fn haunt(&mut self, rng: &mut Rng) {
        for (i, ghost) in (0..).zip(&mut self.ghosts).filter(|(_, ghost)| ghost.away == 0) {
            // Each ghost aims at a different spot around the player.
            let target = (self.at.0 + (i - 1) * 5, self.at.1);
            let mut ways: Vec<Cell> = STEPS
                .map(|(dx, dy)| (ghost.at.0 + dx, ghost.at.1 + dy))
                .into_iter()
                .filter(|&at| !wall(at) && at != ghost.before)
                .collect();
            ways.sort_by_key(|at| {
                let apart = (at.0 - target.0).pow(2) + (at.1 - target.1).pow(2);
                if ghost.scared { -apart } else { apart }
            });
            let choice = if rng.unit() < 0.25 { rng.below(ways.len()) } else { 0 };
            let next = ways.get(choice).copied().unwrap_or(ghost.before);
            ghost.before = ghost.at;
            ghost.at = next;
        }
    }

    /// Whoever is stronger wins when Pac-Man and a ghost touch.
    fn meet_ghosts(&mut self) {
        let mut caught = false;
        for ghost in &mut self.ghosts {
            if ghost.away > 0 || distance(ghost.at, self.at) > 1 {
                continue;
            }
            if ghost.scared {
                *ghost = Ghost { away: TIME_OUT, ..Ghost::at_home(ghost.home) };
                self.eaten += 1;
            } else {
                caught |= ghost.at == self.at;
            }
        }
        if caught {
            self.at = START;
            self.ghosts = HOMES.map(Ghost::at_home);
        }
    }

    fn rest_ghosts(&mut self) {
        for ghost in &mut self.ghosts {
            // Wait for Pac-Man to leave before coming back.
            if ghost.away > 1 || distance(ghost.home, self.at) > HOME_TURF {
                ghost.away = ghost.away.saturating_sub(1);
            }
            ghost.scared &= self.power > 0;
        }
    }
}

fn corridor(week: usize, day: usize) -> Cell {
    (week as i32, 2 * day as i32 + 1)
}

fn wall((x, y): Cell) -> bool {
    let outside = !(0..MAZE.0).contains(&x) || !(1..MAZE.1 - 1).contains(&y);
    let gap = x == 0 || x == MAZE.0 - 1 || (x * 3 + y * 5) % 11 == 0;
    outside || y % 2 == 0 && !gap
}

impl Game for PacMan {
    fn step(&mut self, rng: &mut Rng) {
        self.tick += 1;
        self.power = self.power.saturating_sub(1);
        if self.done() {
            return;
        }
        self.rest_ghosts();
        if self.tick.is_multiple_of(2) {
            self.walk();
            self.meet_ghosts();
        }
        if self.tick.is_multiple_of(if self.power > 0 { 6 } else { 3 }) {
            self.haunt(rng);
            self.meet_ghosts();
        }
    }

    fn draw(&self, canvas: &mut Canvas) {
        canvas.rect(0, TOP, WIDTH, 2, LEVEL + 2);
        canvas.rect(0, TOP + 118, WIDTH, 2, LEVEL + 2);
        for y in (2..MAZE.1 - 1).step_by(2) {
            for x in (0..MAZE.0).filter(|&x| wall((x, y))) {
                canvas.rect(x * 8, TOP + y * 8 + 2, 8, 3, LEVEL + 1);
            }
        }
        for (&(x, y), &power) in &self.pellets {
            let (size, color) = if power { (6, WHITE) } else { (2, HOT) };
            if !power || (self.tick / 8).is_multiple_of(2) {
                canvas.rect(x * 8 + 4 - size / 2, TOP + y * 8 + 4 - size / 2, size, size, color);
            }
        }

        let ending = self.power < 40 && (self.power / 4).is_multiple_of(2);
        for (ghost, color) in self.ghosts.iter().zip(COLORS) {
            let (x, y) = (ghost.at.0 * 8, TOP + ghost.at.1 * 8 - 1);
            let body = match ghost.scared {
                false => color,
                true if ending => WHITE,
                true => BLUE,
            };
            if ghost.away > 0 {
                // Only the eyes wait at home.
                canvas.sprite(&GHOST[2..4], x, y + 2, 1, |c| match c {
                    'o' => WHITE,
                    'x' => BLUE,
                    _ => BG,
                });
                continue;
            }
            canvas.sprite(&GHOST, x, y, 1, |c| match c {
                'o' => WHITE,
                'x' => BG,
                _ => body,
            });
            let feet = if (self.tick / 4).is_multiple_of(2) { "#.#.#.#" } else { ".#.#.#." };
            canvas.sprite(&[feet], x, y + 6, 1, |_| body);
        }

        let (x, y) = (self.at.0 * 8 + 4, TOP + self.at.1 * 8 + 4);
        canvas.disc(x, y, 5, GOLD);
        if (self.tick / 2).is_multiple_of(2) {
            for reach in 0..7 {
                let half = reach * 2 / 3;
                let (dx, dy) = (self.facing.0 * reach, self.facing.1 * reach);
                if self.facing.0 != 0 {
                    canvas.rect(x + dx, y - half, 1, 2 * half + 1, BG);
                } else {
                    canvas.rect(x - half, y + dy, 2 * half + 1, 1, BG);
                }
            }
        }
    }

    fn score(&self) -> String {
        format!("DAYS EATEN {}/{}", self.total - self.pellets.len(), self.total)
    }

    fn done(&self) -> bool {
        self.pellets.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ghost_is_never_eaten_twice_on_one_pellet() {
        let mut rng = Rng::new(3);
        let weeks: Vec<Vec<u64>> = (0..53).map(|week| (0..7).map(|day| 1 + week * day).collect()).collect();
        let mut game = PacMan::new(&Year::new(&weeks), &mut rng);
        let mut eaten = [0; 4];
        for _ in 0..1800 {
            let (away, power) = (game.ghosts.each_ref().map(|ghost| ghost.away), game.power);
            game.step(&mut rng);
            if game.power > power {
                eaten = [0; 4];
            }
            for i in 0..4 {
                if away[i] == 0 && game.ghosts[i].away > 0 {
                    eaten[i] += 1;
                    assert!(eaten[i] == 1, "ghost {i} was eaten again");
                }
                if away[i] > 0 && game.ghosts[i].away == 0 {
                    assert!(distance(game.at, game.ghosts[i].home) >= HOME_TURF);
                }
            }
        }
        assert!(game.eaten > 0);
    }
}
