use super::Game;
use crate::{
    canvas::{CELL, Canvas, DIM, HOT, LEVEL, MID},
    rng::Rng,
    year::{WEEKS, Year},
};
use std::collections::HashSet;

const ROWS: usize = 23;
const TOP: usize = 8;
/// Colors from long dead to newborn.
const HEAT: [u8; 6] = [CELL, DIM, MID, LEVEL + 3, LEVEL + 4, HOT];
const NEWBORN: u8 = 5;
const SETTLED: u8 = 3;

type Grid = [[bool; WEEKS]; ROWS];

pub struct Life {
    seed: Vec<(usize, usize)>,
    alive: Grid,
    heat: [[u8; WEEKS]; ROWS],
    seen: HashSet<Grid>,
    tick: u32,
    generation: u32,
}

impl Life {
    pub fn new(year: &Year, _: &mut Rng) -> Self {
        let mut life = Self {
            seed: year.active().filter(|day| day.2 > 2).map(|(x, y, _)| (x, TOP + y)).collect(),
            alive: [[false; WEEKS]; ROWS],
            heat: [[0; WEEKS]; ROWS],
            seen: HashSet::new(),
            tick: 0,
            generation: 0,
        };
        life.drop_commits();
        life
    }

    fn drop_commits(&mut self) {
        for &(x, y) in &self.seed {
            self.alive[y][x] = true;
            self.heat[y][x] = NEWBORN;
        }
        self.seen.clear();
    }
}

impl Game for Life {
    fn step(&mut self, _: &mut Rng) {
        self.tick += 1;
        // Hold the calendar for a moment before it comes alive.
        if self.tick < 45 || !self.tick.is_multiple_of(4) {
            return;
        }
        let next = evolve(&self.alive);
        for (y, row) in self.heat.iter_mut().enumerate() {
            for (x, heat) in row.iter_mut().enumerate() {
                *heat = match (self.alive[y][x], next[y][x]) {
                    (false, true) => NEWBORN,
                    (true, true) => heat.saturating_sub(1).max(SETTLED),
                    (true, false) => SETTLED - 1,
                    (false, false) => heat.saturating_sub(1),
                };
            }
        }
        self.alive = next;
        self.generation += 1;
        // A repeated state means nothing new will happen, so stir it up.
        if !self.seen.insert(next) {
            self.drop_commits();
        }
    }

    fn draw(&self, canvas: &mut Canvas) {
        for (y, row) in (0..).zip(&self.heat) {
            for (x, &heat) in (0..).zip(row) {
                canvas.rect(x * 8, y * 8, 7, 7, HEAT[heat as usize]);
            }
        }
    }

    fn score(&self) -> String {
        format!("GENERATION {}", self.generation)
    }
}

/// One generation on a grid whose edges wrap around.
fn evolve(alive: &Grid) -> Grid {
    let mut next = [[false; WEEKS]; ROWS];
    for (y, row) in next.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            let neighbors = [ROWS - 1, 0, 1]
                .into_iter()
                .flat_map(|dy| [WEEKS - 1, 0, 1].map(|dx| (dy, dx)))
                .filter(|&(dy, dx)| (dy, dx) != (0, 0) && alive[(y + dy) % ROWS][(x + dx) % WEEKS])
                .count();
            *cell = neighbors == 3 || neighbors == 2 && alive[y][x];
        }
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blinker_oscillates() {
        let mut grid = [[false; WEEKS]; ROWS];
        grid[2][1..4].fill(true);
        let turned = evolve(&grid);
        assert!((1..4).all(|y| turned[y][2]));
        assert_eq!(turned.iter().flatten().filter(|&&on| on).count(), 3);
        assert_eq!(evolve(&turned), grid);
    }
}
