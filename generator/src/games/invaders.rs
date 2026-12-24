use super::{Game, Sparks};
use crate::{
    canvas::{Canvas, HEIGHT, HOT, LEVEL, RED, WHITE, WIDTH},
    rng::Rng,
    year::Year,
};

const ALIEN: [[&str; 5]; 2] =
    [["#...#", ".###.", "#.#.#", "#####", ".#.#."], [".#.#.", "#####", "#.#.#", "#####", "#...#"]];
const SHIP: [&str; 5] = [".....#.....", "....###....", ".#########.", "###########", "###########"];

struct Alien {
    x: f32,
    y: f32,
    level: u8,
}

pub struct Invaders {
    aliens: Vec<Alien>,
    total: usize,
    offset: (f32, f32),
    direction: f32,
    ship: f32,
    shots: Vec<(f32, f32)>,
    bombs: Vec<(f32, f32)>,
    tick: u32,
    sparks: Sparks,
}

impl Invaders {
    pub fn new(year: &Year, _: &mut Rng) -> Self {
        let aliens: Vec<Alien> = year
            .active()
            .map(|(x, y, level)| Alien { x: x as f32 * 7.0, y: y as f32 * 8.0, level })
            .collect();
        Self {
            total: aliens.len(),
            aliens,
            offset: (4.0, 8.0),
            direction: 1.0,
            ship: 60.0,
            shots: Vec::new(),
            bombs: Vec::new(),
            tick: 0,
            sparks: Sparks::default(),
        }
    }

    fn march(&mut self) {
        let xs = self.aliens.iter().map(|alien| alien.x + self.offset.0);
        let (left, right) = xs.fold((f32::MAX, f32::MIN), |(l, r), x| (l.min(x), r.max(x)));
        let turning = if self.direction > 0.0 { right > WIDTH as f32 - 12.0 } else { left < 4.0 };
        if turning {
            self.direction = -self.direction;
            self.offset.1 = (self.offset.1 + 2.0).min(60.0);
        } else {
            self.offset.0 += self.direction * 2.0;
        }
    }

    fn aim(&mut self) {
        // Prefer low aliens, then near ones.
        let cost = |alien: &Alien| (alien.x + self.offset.0 - self.ship).abs() - alien.y * 1.2;
        let target = self.aliens.iter().min_by(|a, b| cost(a).total_cmp(&cost(b)));
        if let Some(alien) = target {
            let gap = alien.x + self.offset.0 + 3.0 + self.direction * 6.0 - self.ship;
            self.ship += gap.clamp(-5.0, 5.0);
            if self.tick.is_multiple_of(6) && gap.abs() < 9.0 {
                let muzzle = HEIGHT as f32 - 16.0;
                self.shots.extend([(self.ship - 3.0, muzzle), (self.ship + 3.0, muzzle)]);
            }
        }
    }
}

impl Game for Invaders {
    fn step(&mut self, rng: &mut Rng) {
        self.sparks.step();
        self.tick += 1;
        if self.tick.is_multiple_of(4) && !self.aliens.is_empty() {
            self.march();
        }
        self.aim();

        let (left, top) = self.offset;
        let (aliens, sparks) = (&mut self.aliens, &mut self.sparks);
        self.shots.retain_mut(|shot| {
            for _ in 0..3 {
                shot.1 -= 4.0;
                let hit = aliens.iter().position(|alien| {
                    (-1.0..=6.0).contains(&(shot.0 - alien.x - left))
                        && (0.0..=6.0).contains(&(shot.1 - alien.y - top))
                });
                if let Some(hit) = hit {
                    let alien = aliens.swap_remove(hit);
                    let at = (alien.x + left + 3.0, alien.y + top + 3.0);
                    sparks.burst(rng, at, LEVEL + alien.level, 5);
                    return false;
                }
            }
            shot.1 > 0.0
        });

        if self.tick.is_multiple_of(16)
            && let Some(alien) = self.aliens.get(rng.below(self.aliens.len()))
        {
            self.bombs.push((alien.x + left + 3.0, alien.y + top + 6.0));
        }
        let ship = self.ship;
        self.bombs.retain_mut(|bomb| {
            bomb.1 += 2.0;
            let shielded = (bomb.0 - ship).abs() < 14.0 && bomb.1 > HEIGHT as f32 - 20.0;
            if shielded {
                sparks.burst(rng, *bomb, RED, 3);
            }
            bomb.1 < HEIGHT as f32 - 4.0 && !shielded
        });
    }

    fn draw(&self, canvas: &mut Canvas) {
        let frame = &ALIEN[(self.tick / 8 % 2) as usize];
        for alien in &self.aliens {
            let (x, y) = (alien.x + self.offset.0, alien.y + self.offset.1);
            canvas.sprite(frame, x as i32, y as i32, 1, |_| LEVEL + alien.level.max(2));
        }
        for shot in &self.shots {
            canvas.rect(shot.0 as i32, shot.1 as i32, 1, 6, WHITE);
        }
        for bomb in &self.bombs {
            canvas.rect(bomb.0 as i32, bomb.1 as i32, 2, 4, RED);
        }
        canvas.sprite(&SHIP, self.ship as i32 - 11, HEIGHT - 12, 2, |_| HOT);
        self.sparks.draw(canvas);
    }

    fn score(&self) -> String {
        format!("ALIENS {}/{}", self.total - self.aliens.len(), self.total)
    }

    fn done(&self) -> bool {
        self.aliens.is_empty()
    }
}
