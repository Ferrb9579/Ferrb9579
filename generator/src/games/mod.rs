//! Games that play themselves, with a year of contributions as the level.

mod bomber;
mod breakout;
mod electrons;
mod flappy;
mod invaders;
mod life;
mod missile;
mod pacman;
mod snake;
mod snowman;
mod tetris;

use crate::{canvas::Canvas, rng::Rng, year::Year};
use std::collections::VecDeque;

/// Days each game stays up before the next takes over.
const DAYS_PER_GAME: i64 = 3;

/// The games CI cycles through, in order.
const ROTATION: &[Kind] = &[
    Kind::PacMan,
    Kind::Bomber,
    Kind::Tetris,
    Kind::Missile,
    Kind::Breakout,
    Kind::Flappy,
    Kind::Snake,
    Kind::Snowman,
    Kind::Invaders,
    Kind::Life,
    Kind::Electrons,
];

pub trait Game {
    /// Advances a thirtieth of a second.
    fn step(&mut self, rng: &mut Rng);
    fn draw(&self, canvas: &mut Canvas);
    fn score(&self) -> String;
    /// Whether it is over and should start again.
    fn done(&self) -> bool {
        false
    }
}

macro_rules! games {
    ($($kind:ident $name:literal $title:literal $start:expr,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub enum Kind { $($kind),* }

        #[cfg(test)]
        pub const ALL: &[Kind] = &[$(Kind::$kind),*];

        impl Kind {
            pub fn named(name: &str) -> Option<Self> {
                match name { $($name => Some(Self::$kind),)* _ => None }
            }

            pub fn title(self) -> &'static str {
                match self { $(Self::$kind => $title),* }
            }

            pub fn start(self, year: &Year, rng: &mut Rng) -> Box<dyn Game> {
                match self { $(Self::$kind => Box::new($start(year, rng))),* }
            }
        }
    };
}

games! {
    PacMan "pac-man" "PAC-MAN" pacman::PacMan::new,
    Tetris "tetris" "TETRIS" tetris::Tetris::new,
    Breakout "breakout" "BREAKOUT" breakout::Breakout::new,
    Snake "snake" "SNAKE" snake::Snake::new,
    Invaders "space-invaders" "SPACE INVADERS" invaders::Invaders::new,
    Life "game-of-life" "GAME OF LIFE" life::Life::new,
    Snowman "snowman-run" "SNOWMAN RUN" snowman::Snowman::new,
    Bomber "bomberman" "BOMBERMAN" bomber::Bomber::new,
    Missile "missile-command" "MISSILE COMMAND" missile::Missile::new,
    Flappy "flappy-ferris" "FLAPPY FERRIS" flappy::Flappy::new,
    Electrons "electron-wrangler" "ELECTRON WRANGLER" electrons::Electrons::new,
}

/// The game for a day, counted from any fixed date.
pub fn on_day(day: i64) -> Kind {
    let turn = day.div_euclid(DAYS_PER_GAME).rem_euclid(ROTATION.len() as i64);
    ROTATION[turn as usize]
}

type Cell = (i32, i32);

const STEPS: [Cell; 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// The first step of a shortest path from `start` to the nearest goal.
fn first_step(
    (width, height): Cell,
    start: Cell,
    open: impl Fn(Cell) -> bool,
    goal: impl Fn(Cell) -> bool,
) -> Option<Cell> {
    let index = |(x, y): Cell| (y * width + x) as usize;
    let mut from = vec![None; (width * height) as usize];
    from[index(start)] = Some(start);
    let mut queue = VecDeque::from([start]);
    while let Some(at) = queue.pop_front() {
        if at != start && goal(at) {
            let mut step = at;
            while let Some(previous) = from[index(step)].filter(|&p| p != start) {
                step = previous;
            }
            return Some(step);
        }
        for (dx, dy) in STEPS {
            let next = (at.0 + dx, at.1 + dy);
            let inside = (0..width).contains(&next.0) && (0..height).contains(&next.1);
            if inside && from[index(next)].is_none() && open(next) {
                from[index(next)] = Some(at);
                queue.push_back(next);
            }
        }
    }
    None
}

/// Debris from things that break.
#[derive(Default)]
struct Sparks(Vec<Spark>);

struct Spark {
    at: (f32, f32),
    speed: (f32, f32),
    life: u32,
    color: u8,
}

impl Sparks {
    fn burst(&mut self, rng: &mut Rng, at: (f32, f32), color: u8, count: usize) {
        self.0.extend((0..count).map(|_| Spark {
            at,
            speed: (rng.range(-1.5, 1.5), rng.range(-2.0, 1.0)),
            life: 9 + rng.below(9) as u32,
            color,
        }));
    }

    fn step(&mut self) {
        self.0.retain_mut(|spark| {
            spark.at.0 += spark.speed.0;
            spark.at.1 += spark.speed.1;
            spark.speed.1 += 0.12;
            spark.life -= 1;
            spark.life > 0
        });
    }

    fn draw(&self, canvas: &mut Canvas) {
        for spark in &self.0 {
            canvas.rect(spark.at.0 as i32, spark.at.1 as i32, 2, 2, spark.color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_shows_every_game_for_the_same_time() {
        let days = DAYS_PER_GAME * ROTATION.len() as i64;
        for &kind in ROTATION {
            let shown = (-days..0).filter(|&day| on_day(day) == kind).count();
            assert_eq!(shown as i64, DAYS_PER_GAME, "{kind:?}");
        }
    }

    #[test]
    fn paths_go_around_walls() {
        let open = |(x, y): Cell| x != 1 || y == 2;
        assert_eq!(first_step((3, 3), (0, 0), open, |at| at == (2, 0)), Some((0, 1)));
        assert_eq!(first_step((3, 3), (0, 0), |(x, _)| x != 1, |at| at.0 == 2), None);
    }
}
