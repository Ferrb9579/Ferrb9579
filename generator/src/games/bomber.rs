//! Commits are crates, and two bombers clear them without blowing themselves up.

use super::{Cell, Game, STEPS, Sparks, first_step};
use crate::{
    canvas::{BG, CELL, Canvas, GOLD, HOT, LEVEL, MID, RED, WHITE},
    rng::Rng,
    year::{WEEKS, Year},
};
use std::collections::{HashMap, HashSet};

const FIELD: Cell = (WEEKS as i32, 15);
const TOP: i32 = 32;
const FUSE: u32 = 36;
const FIRE: u32 = 10;
const REACH: i32 = 4;
const COLORS: [u8; 2] = [WHITE, GOLD];

struct Bomb {
    at: Cell,
    owner: usize,
    fuse: u32,
}

pub struct Bomber {
    crates: HashMap<Cell, u8>,
    total: usize,
    players: [Cell; 2],
    bombs: Vec<Bomb>,
    fire: HashMap<Cell, u32>,
    tick: u32,
    sparks: Sparks,
}

impl Bomber {
    pub fn new(year: &Year, _: &mut Rng) -> Self {
        let crates: HashMap<Cell, u8> =
            year.active().map(|(x, y, level)| ((x as i32, 2 * y as i32 + 1), level)).collect();
        Self {
            total: crates.len(),
            crates,
            players: [(0, 0), (FIELD.0 - 1, FIELD.1 - 1)],
            bombs: Vec::new(),
            fire: HashMap::new(),
            tick: 0,
            sparks: Sparks::default(),
        }
    }

    fn open(&self, at: Cell) -> bool {
        !pillar(at) && !self.crates.contains_key(&at) && self.bombs.iter().all(|bomb| bomb.at != at)
    }

    fn danger(&self) -> HashSet<Cell> {
        let blasts = self.bombs.iter().flat_map(|bomb| blast(bomb.at));
        blasts.chain(self.fire.keys().copied()).collect()
    }

    fn act(&mut self, player: usize) {
        let at = self.players[player];
        let danger = self.danger();
        let step = if danger.contains(&at) {
            let passable = |cell: Cell| self.open(cell) && !self.fire.contains_key(&cell);
            first_step(FIELD, at, passable, |cell| !danger.contains(&cell))
        } else if self.bombs.iter().any(|bomb| bomb.owner == player) {
            None
        } else {
            let worth = |cell: Cell, least: usize| {
                let hits = blast(cell).filter(|cell| self.crates.contains_key(cell)).count();
                hits >= least && self.can_escape(cell, &danger)
            };
            let open = |cell: Cell| self.open(cell) && !danger.contains(&cell);
            // Look for a spot that clears a lot before settling for any crate.
            let least = [4, 1].into_iter().find(|&least| {
                worth(at, least) || first_step(FIELD, at, open, |cell| worth(cell, least)).is_some()
            });
            let least = least.unwrap_or(1);
            if worth(at, least) {
                self.bombs.push(Bomb { at, owner: player, fuse: FUSE });
                None
            } else {
                first_step(FIELD, at, open, |cell| worth(cell, least))
            }
        };
        if let Some(step) = step {
            self.players[player] = step;
        }
    }

    /// Whether a bomb here would leave a way to safety within its fuse.
    fn can_escape(&self, bomb: Cell, danger: &HashSet<Cell>) -> bool {
        let blast: HashSet<Cell> = blast(bomb).collect();
        let mut reached = HashSet::from([bomb]);
        let mut edge = vec![bomb];
        for _ in 0..9 {
            let mut next = Vec::new();
            for (x, y) in edge {
                for (dx, dy) in STEPS {
                    let cell = (x + dx, y + dy);
                    if self.open(cell) && !danger.contains(&cell) && reached.insert(cell) {
                        if !blast.contains(&cell) {
                            return true;
                        }
                        next.push(cell);
                    }
                }
            }
            edge = next;
        }
        false
    }

    fn explode(&mut self, rng: &mut Rng) {
        let mut burning: Vec<Cell> = Vec::new();
        for bomb in &mut self.bombs {
            // Fire sets off other bombs.
            bomb.fuse = if self.fire.contains_key(&bomb.at) { 0 } else { bomb.fuse - 1 };
            if bomb.fuse == 0 {
                burning.extend(blast(bomb.at));
            }
        }
        self.bombs.retain(|bomb| bomb.fuse > 0);
        for cell in burning {
            self.fire.insert(cell, FIRE);
            if let Some(level) = self.crates.remove(&cell) {
                let at = ((cell.0 * 8 + 3) as f32, (TOP + cell.1 * 8 + 3) as f32);
                self.sparks.burst(rng, at, LEVEL + level, 5);
            }
        }
    }
}

fn pillar((x, y): Cell) -> bool {
    let inside = (0..FIELD.0).contains(&x) && (0..FIELD.1).contains(&y);
    !inside || x % 2 == 1 && y % 2 == 0 && y > 0 && y < FIELD.1 - 1
}

/// Every cell a bomb reaches. Pillars stop the fire; crates don't.
fn blast(at: Cell) -> impl Iterator<Item = Cell> {
    let arms = STEPS.into_iter().flat_map(move |(dx, dy)| {
        (1..=REACH).map(move |i| (at.0 + dx * i, at.1 + dy * i)).take_while(|&cell| !pillar(cell))
    });
    std::iter::once(at).chain(arms)
}

impl Game for Bomber {
    fn step(&mut self, rng: &mut Rng) {
        self.tick += 1;
        self.sparks.step();
        self.fire.retain(|_, time| {
            *time -= 1;
            *time > 0
        });
        self.explode(rng);
        if self.tick.is_multiple_of(2) {
            for player in 0..self.players.len() {
                self.act(player);
            }
        }
    }

    fn draw(&self, canvas: &mut Canvas) {
        for x in 0..FIELD.0 {
            for y in 0..FIELD.1 {
                let color = match self.crates.get(&(x, y)) {
                    Some(level) => LEVEL + level,
                    None if pillar((x, y)) => MID,
                    None => CELL,
                };
                canvas.rect(x * 8, TOP + y * 8, 7, 7, color);
                if self.crates.contains_key(&(x, y)) {
                    canvas.rect(x * 8 + 1, TOP + y * 8 + 3, 5, 1, BG);
                }
            }
        }
        for (&(x, y), &time) in &self.fire {
            canvas.rect(x * 8 - 1, TOP + y * 8 - 1, 9, 9, if time > FIRE / 2 { GOLD } else { RED });
            canvas.rect(x * 8 + 1, TOP + y * 8 + 1, 5, 5, WHITE);
        }
        for bomb in &self.bombs {
            let (x, y) = (bomb.at.0 * 8, TOP + bomb.at.1 * 8);
            let swell = (bomb.fuse / 6 % 2) as i32;
            canvas.disc(x + 3, y + 4, 3 + swell, HOT);
            canvas.disc(x + 3, y + 4, 2 + swell, BG);
            canvas.rect(x + 5, y - 1, 2, 2, GOLD);
        }
        for (&(x, y), color) in self.players.iter().zip(COLORS) {
            let (x, y) = (x * 8 - 1, TOP + y * 8 - 3);
            canvas.rect(x + 1, y, 7, 6, color);
            canvas.rect(x + 2, y + 2, 5, 3, HOT);
            canvas.rect(x + 3, y + 2, 1, 3, BG);
            canvas.rect(x + 5, y + 2, 1, 3, BG);
            canvas.rect(x + 2, y + 6, 5, 3, RED);
            canvas.rect(x + 2 + (self.tick / 4 % 2) as i32 * 3, y + 9, 2, 1, color);
        }
        self.sparks.draw(canvas);
    }

    fn score(&self) -> String {
        format!("CRATES {}/{}", self.total - self.crates.len(), self.total)
    }

    fn done(&self) -> bool {
        self.crates.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bombers_stay_out_of_their_own_fire() {
        let weeks: Vec<Vec<u64>> =
            (0..53u64).map(|week| (0..7).map(|day| (week * 5 + day * 3) % 4).collect()).collect();
        let mut rng = Rng::new(5);
        let mut game = Bomber::new(&Year::new(&weeks), &mut rng);
        for tick in 0..1800 {
            game.step(&mut rng);
            for player in &game.players {
                assert!(!game.fire.contains_key(player), "burned at tick {tick}");
            }
        }
        assert!(game.crates.len() < game.total / 2);
    }
}
