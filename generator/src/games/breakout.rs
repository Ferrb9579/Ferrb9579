use super::{Game, Sparks};
use crate::{
    canvas::{Canvas, HEIGHT, HOT, LEVEL, WHITE, WIDTH},
    rng::Rng,
    year::{DAYS, WEEKS, Year},
};

const TOP: f32 = 16.0;
const RIGHT: f32 = WIDTH as f32;
const PADDLE_Y: f32 = HEIGHT as f32 - 9.0;
const SPEED: f32 = 4.0;

struct Ball {
    at: [f32; 2],
    speed: [f32; 2],
    trail: Vec<[f32; 2]>,
}

pub struct Breakout {
    bricks: [[u8; DAYS]; WEEKS],
    total: usize,
    balls: Vec<Ball>,
    paddle: f32,
    sparks: Sparks,
}

impl Breakout {
    pub fn new(year: &Year, rng: &mut Rng) -> Self {
        let balls = (0..5)
            .map(|i| {
                let angle = rng.range(-2.3, -0.8);
                Ball {
                    at: [100.0 + i as f32 * 55.0, 120.0],
                    speed: [angle.cos() * SPEED, angle.sin() * SPEED],
                    trail: Vec::new(),
                }
            })
            .collect();
        Self {
            bricks: year.levels,
            total: year.active().count(),
            balls,
            paddle: RIGHT / 2.0,
            sparks: Sparks::default(),
        }
    }

    fn left(&self) -> usize {
        self.bricks.iter().flatten().filter(|&&level| level > 0).count()
    }
}

impl Game for Breakout {
    fn step(&mut self, rng: &mut Rng) {
        self.sparks.step();
        for ball in &mut self.balls {
            ball.trail.insert(0, ball.at);
            ball.trail.truncate(4);
            // Half steps, one axis at a time, so a hit knows which side it was on.
            for axis in [0, 1, 0, 1] {
                ball.at[axis] += ball.speed[axis] / 2.0;
                let (column, row) = (ball.at[0] / 8.0, (ball.at[1] - TOP) / 8.0);
                if column >= 0.0
                    && row >= 0.0
                    && let Some(brick) = self
                        .bricks
                        .get_mut(column as usize)
                        .and_then(|week| week.get_mut(row as usize))
                        .filter(|level| **level > 0)
                {
                    self.sparks.burst(rng, (ball.at[0], ball.at[1]), LEVEL + *brick, 3);
                    *brick = brick.saturating_sub(2);
                    ball.at[axis] -= ball.speed[axis] / 2.0;
                    ball.speed[axis] *= -1.0;
                }
            }
            if ball.at[0] < 2.0 {
                ball.speed[0] = ball.speed[0].abs();
            } else if ball.at[0] > RIGHT - 3.0 {
                ball.speed[0] = -ball.speed[0].abs();
            }
            if ball.at[1] < 2.0 {
                ball.speed[1] = ball.speed[1].abs();
            }
            if ball.at[1] > PADDLE_Y - 4.0 && ball.speed[1] > 0.0 {
                // The paddle aims at a week that still has bricks.
                let weeks: Vec<usize> =
                    (0..WEEKS).filter(|&week| self.bricks[week].iter().any(|&level| level > 0)).collect();
                let target = weeks.get(rng.below(weeks.len())).map_or(RIGHT / 2.0, |&w| w as f32 * 8.0);
                let across = target - ball.at[0];
                let distance = across.hypot(110.0);
                ball.speed = [across / distance * SPEED, -(110.0 / distance * SPEED).max(1.4)];
            }
        }
        let lowest =
            self.balls.iter().filter(|ball| ball.speed[1] > 0.0).max_by(|a, b| a.at[1].total_cmp(&b.at[1]));
        if let Some(ball) = lowest {
            self.paddle += (ball.at[0] - self.paddle).clamp(-13.0, 13.0);
        }
    }

    fn draw(&self, canvas: &mut Canvas) {
        for (x, week) in (0..).zip(&self.bricks) {
            for (y, &level) in (0..).zip(week).filter(|(_, level)| **level > 0) {
                canvas.rect(x * 8, TOP as i32 + y * 8, 7, 7, LEVEL + level);
            }
        }
        for ball in &self.balls {
            for (i, at) in (0..).zip(&ball.trail) {
                canvas.rect(at[0] as i32 - 1, at[1] as i32 - 1, 3, 3, LEVEL + 4 - i);
            }
            canvas.rect(ball.at[0] as i32 - 2, ball.at[1] as i32 - 2, 4, 4, WHITE);
        }
        canvas.rect(self.paddle as i32 - 24, PADDLE_Y as i32, 48, 4, HOT);
        canvas.rect(self.paddle as i32 - 24, PADDLE_Y as i32 + 4, 48, 1, LEVEL + 3);
        self.sparks.draw(canvas);
    }

    fn score(&self) -> String {
        format!("BRICKS {}/{}", self.total - self.left(), self.total)
    }

    fn done(&self) -> bool {
        self.left() == 0
    }
}
