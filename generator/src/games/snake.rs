use super::{Cell, Game, STEPS, Sparks, first_step};
use crate::{
    canvas::{BG, CELL, Canvas, HOT, LEVEL, WHITE},
    rng::Rng,
    year::{WEEKS, Year},
};
use std::collections::{HashMap, VecDeque};

const FIELD: Cell = (WEEKS as i32, 23);
const LONGEST: usize = 70;

pub struct Snake {
    food: HashMap<Cell, u8>,
    total: usize,
    body: VecDeque<Cell>,
    /// Segments still to grow, in halves.
    growth: u32,
    tick: u32,
    sparks: Sparks,
}

impl Snake {
    pub fn new(year: &Year, _: &mut Rng) -> Self {
        let food: HashMap<Cell, u8> =
            year.active().map(|(x, y, level)| ((x as i32, y as i32 + 8), level)).collect();
        Self {
            total: food.len(),
            food,
            body: VecDeque::from([(0, 2)]),
            growth: 12,
            tick: 0,
            sparks: Sparks::default(),
        }
    }
}

impl Game for Snake {
    fn step(&mut self, rng: &mut Rng) {
        self.sparks.step();
        self.tick += 1;
        if !self.tick.is_multiple_of(4) || self.done() {
            return;
        }
        let head = self.body[0];
        let open = |at: Cell| !self.body.contains(&at);
        let inside = |at: Cell| (0..FIELD.0).contains(&at.0) && (0..FIELD.1).contains(&at.1);
        let step = first_step(FIELD, head, open, |at| self.food.contains_key(&at)).or_else(|| {
            let around = STEPS.map(|(dx, dy)| (head.0 + dx, head.1 + dy));
            around.into_iter().find(|&at| inside(at) && open(at))
        });
        let Some(next) = step else {
            // Boxed in by its own tail: shed some of it.
            self.body.truncate(8);
            return;
        };
        self.body.push_front(next);
        if let Some(level) = self.food.remove(&next) {
            let at = ((next.0 * 8 + 3) as f32, (next.1 * 8 + 3) as f32);
            self.sparks.burst(rng, at, LEVEL + level, 4);
            self.growth += u32::from(self.body.len() < LONGEST);
        }
        if self.growth >= 2 {
            self.growth -= 2;
        } else {
            self.body.pop_back();
        }
    }

    fn draw(&self, canvas: &mut Canvas) {
        for x in 0..FIELD.0 {
            for y in 0..FIELD.1 {
                let color = self.food.get(&(x, y)).map_or(CELL, |level| LEVEL + level);
                canvas.rect(x * 8, y * 8, 7, 7, color);
            }
        }
        for (i, &(x, y)) in self.body.iter().enumerate() {
            canvas.rect(x * 8, y * 8, 7, 7, if i % 4 == 3 { HOT } else { WHITE });
        }
        let (x, y) = self.body[0];
        canvas.rect(x * 8 + 1, y * 8 + 2, 2, 2, BG);
        canvas.rect(x * 8 + 4, y * 8 + 2, 2, 2, BG);
        self.sparks.draw(canvas);
    }

    fn score(&self) -> String {
        format!("DAYS EATEN {}/{}", self.total - self.food.len(), self.total)
    }

    fn done(&self) -> bool {
        self.food.is_empty()
    }
}
