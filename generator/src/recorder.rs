//! Plays a game by itself for a minute and records it as a GIF.

use crate::{
    Result,
    canvas::{self, Canvas, FULL_HEIGHT, HEIGHT, UNCHANGED, WIDTH},
    games::Kind,
    rng::Rng,
    year::Year,
};
use gif::{DisposalMethod, Encoder, Frame, Repeat};
use std::borrow::Cow;

/// Games advance 30 times a second.
pub const TICKS: u32 = 1800;
const TICKS_PER_FRAME: u32 = 2;
/// In hundredths of a second.
const FRAME_DELAY: u16 = 7;
/// How long a finished game stays on screen before it starts over.
const ENCORE: u32 = 45;
/// With less time left than this, a finished game keeps its final score up instead.
const SHORTEST_REPLAY: u32 = 240;
const SCALE: usize = 2;

pub fn record(kind: Kind, year: &Year, winter: bool, seed: u32) -> Result<Vec<u8>> {
    let mut rng = Rng::new(seed);
    let mut game = kind.start(year, &mut rng);
    let mut snow = Snow::new();
    let mut canvas = Canvas::new();
    let palette = if winter { canvas::winter_palette() } else { canvas::PALETTE };

    let mut bytes = Vec::new();
    let mut film = Film::new(&mut bytes, palette.as_flattened())?;
    let mut finished = 0;
    for tick in 0..TICKS {
        game.step(&mut rng);
        snow.step();
        if game.done() {
            finished += 1;
            if finished > ENCORE && TICKS - tick > SHORTEST_REPLAY {
                finished = 0;
                game = kind.start(year, &mut rng);
            }
        }
        if tick % TICKS_PER_FRAME == 0 {
            canvas.clear();
            game.draw(&mut canvas);
            canvas.title_bar(kind.title(), &game.score());
            if winter {
                snow.draw(&mut canvas);
            }
            film.shoot(&canvas)?;
        }
    }
    drop(film);
    Ok(bytes)
}

/// Writes frames, storing only the area that changed since the previous one.
struct Film<'a> {
    gif: Encoder<&'a mut Vec<u8>>,
    shown: Vec<u8>,
}

impl<'a> Film<'a> {
    fn new(bytes: &'a mut Vec<u8>, palette: &[u8]) -> Result<Self> {
        let size = |pixels: i32| u16::try_from(pixels as usize * SCALE);
        let mut gif = Encoder::new(bytes, size(WIDTH)?, size(FULL_HEIGHT)?, palette)?;
        gif.set_repeat(Repeat::Infinite)?;
        Ok(Self { gif, shown: vec![UNCHANGED; (WIDTH * FULL_HEIGHT) as usize] })
    }

    fn shoot(&mut self, canvas: &Canvas) -> Result<()> {
        let width = WIDTH as usize;
        let (mut left, mut right, mut top, mut bottom) = (width, 0, FULL_HEIGHT as usize, 0);
        for (i, _) in canvas.pixels.iter().zip(&self.shown).enumerate().filter(|(_, (a, b))| a != b) {
            left = left.min(i % width);
            right = right.max(i % width + 1);
            top = top.min(i / width);
            bottom = bottom.max(i / width + 1);
        }
        if left >= right {
            // Nothing moved: one untouched pixel keeps the time.
            (left, right, top, bottom) = (0, 1, 0, 1);
        }

        let mut pixels = Vec::with_capacity((right - left) * (bottom - top) * SCALE * SCALE);
        for y in top..bottom {
            let start = pixels.len();
            for i in y * width + left..y * width + right {
                let color = canvas.pixels[i];
                let change = if color == self.shown[i] { UNCHANGED } else { color };
                pixels.extend([change; SCALE]);
            }
            for _ in 1..SCALE {
                pixels.extend_from_within(start..start + (right - left) * SCALE);
            }
        }
        self.shown.copy_from_slice(&canvas.pixels);
        self.gif.write_frame(&Frame {
            delay: FRAME_DELAY,
            dispose: DisposalMethod::Keep,
            transparent: Some(UNCHANGED),
            left: u16::try_from(left * SCALE)?,
            top: u16::try_from(top * SCALE)?,
            width: u16::try_from((right - left) * SCALE)?,
            height: u16::try_from((bottom - top) * SCALE)?,
            buffer: Cow::Owned(pixels),
            ..Frame::default()
        })?;
        Ok(())
    }
}

/// December's snow, falling behind whatever is being played.
struct Snow {
    /// Position, speed and size of each flake.
    flakes: Vec<(f32, f32, f32, i32)>,
}

impl Snow {
    fn new() -> Self {
        let mut rng = Rng::new(24);
        let flakes = (0..42)
            .map(|i| {
                let (x, y) = (rng.range(0.0, WIDTH as f32), rng.range(0.0, HEIGHT as f32));
                (x, y, rng.range(0.4, 1.1), 1 + i % 2)
            })
            .collect();
        Self { flakes }
    }

    fn step(&mut self) {
        for (_, y, speed, _) in &mut self.flakes {
            *y = (*y + *speed) % HEIGHT as f32;
        }
    }

    fn draw(&self, canvas: &mut Canvas) {
        for &(x, y, _, size) in &self.flakes {
            canvas.snow((x + (y / 14.0).sin() * 5.0) as i32, y as i32, size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games;

    /// CI plays unattended, so no calendar may ever crash a game.
    #[test]
    fn every_game_survives_any_year() {
        let mut rng = Rng::new(7);
        let mut years = vec![vec![], vec![vec![0; 7]; 53], vec![vec![9; 7]; 54], vec![vec![0, 3]]];
        for busy in [0.1, 0.5, 0.9] {
            let day = |rng: &mut Rng| if rng.unit() < busy { 1 + rng.below(40) as u64 } else { 0 };
            years.push((0..53).map(|_| (0..7).map(|_| day(&mut rng)).collect()).collect());
        }
        for &kind in games::ALL {
            for (i, weeks) in years.iter().enumerate() {
                let year = Year::new(weeks);
                let mut game = kind.start(&year, &mut rng);
                let mut canvas = Canvas::new();
                for tick in 0..TICKS {
                    game.step(&mut rng);
                    if tick % 20 == 0 {
                        game.draw(&mut canvas);
                        assert!(game.score().len() < 30, "{} year {i}", kind.title());
                    }
                }
            }
        }
    }

    #[test]
    fn records_a_gif() {
        let gif = record(games::ALL[0], &Year::new(&[vec![1, 2, 3]]), true, 1).unwrap();
        assert!(gif.starts_with(b"GIF89a"));
    }
}
