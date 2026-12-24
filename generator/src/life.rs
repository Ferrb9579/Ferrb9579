//! Conway's Game of Life, seeded with the contribution calendar.

use crate::{Result, christmas::Rng};
use gif::{DisposalMethod, Encoder, Frame, Repeat};
use std::collections::HashSet;

const ROWS: usize = 25;
const DAYS: usize = 7;
const MARGIN: usize = 4;
const CELL: usize = 16;
const GAP: usize = 3;
const PAD: usize = 16;

const MAX_GENERATIONS: usize = 160;
const TRAIL: u8 = 4;

/// Background, empty cell, four fading trails, four calendar levels, newborn,
/// and an entry that marks pixels as unchanged since the previous frame.
const PALETTE: [[u8; 3]; 12] = [
    [0x14, 0x0c, 0x0d],
    [0x1f, 0x14, 0x15],
    [0x2a, 0x15, 0x17],
    [0x3a, 0x17, 0x1a],
    [0x4f, 0x1a, 0x1d],
    [0x6b, 0x1c, 0x1f],
    [0x5e, 0x14, 0x16],
    [0x94, 0x18, 0x1a],
    [0xc9, 0x21, 0x1f],
    [0xf5, 0x40, 0x3a],
    [0xff, 0xd9, 0xd3],
    [0x00, 0x00, 0x00],
];
const EMPTY: u8 = 1;
const LEVEL: u8 = 5;
/// The color a cell that keeps surviving cools down to.
const SETTLED: u8 = 8;
const NEWBORN: u8 = 10;
const UNCHANGED: u8 = 11;

/// The same entries as a winter dusk, then red, evergreen and warm
/// white bulbs, and falling snow.
const CHRISTMAS_PALETTE: [[u8; 3]; 16] = [
    [0x1c, 0x0c, 0x16],
    [0x2a, 0x14, 0x20],
    [0x36, 0x18, 0x27],
    [0x45, 0x20, 0x2f],
    [0x5a, 0x29, 0x37],
    [0x74, 0x34, 0x40],
    [0x5e, 0x14, 0x16],
    [0x94, 0x18, 0x1a],
    [0xc9, 0x21, 0x1f],
    [0xf5, 0x40, 0x3a],
    [0xff, 0xfa, 0xf5],
    [0x00, 0x00, 0x00],
    [0xf5, 0x40, 0x3a],
    [0x3f, 0xae, 0x74],
    [0xff, 0xe3, 0xd6],
    [0x9c, 0x7a, 0x88],
];
const BULB: u8 = 12;
const SNOW: u8 = 15;
/// Length of an ordinary frame, in hundredths of a second.
const TICK: u16 = 11;

type Grid = Vec<Vec<bool>>;

pub fn render(weeks: &[Vec<u64>], christmas: bool) -> Result<Vec<u8>> {
    let columns = weeks.len() + 2 * MARGIN;
    let width = u16::try_from(2 * PAD + columns * CELL - GAP)?;
    let height = u16::try_from(2 * PAD + ROWS * CELL - GAP)?;

    let mut bytes = Vec::new();
    let palette = if christmas {
        CHRISTMAS_PALETTE.as_flattened()
    } else {
        PALETTE.as_flattened()
    };
    let mut gif = Encoder::new(&mut bytes, width, height, palette)?;
    gif.set_repeat(Repeat::Infinite)?;
    let mut shown: Vec<u8> = Vec::new();
    let mut write = |colors: &[Vec<u8>], centiseconds: u16| -> Result<()> {
        let pixels = paint(colors, usize::from(width), usize::from(height));
        let mut changes = pixels.clone();
        for (pixel, before) in changes.iter_mut().zip(&shown) {
            if pixel == before {
                *pixel = UNCHANGED;
            }
        }
        shown = pixels;
        let mut frame = Frame::from_indexed_pixels(width, height, changes, Some(UNCHANGED));
        frame.dispose = DisposalMethod::Keep;
        frame.delay = centiseconds;
        gif.write_frame(&frame)?;
        Ok(())
    };
    let mut snow = Snowfall::new(columns);
    let mut push = |colors: &[Vec<u8>], centiseconds: u16, bulbs: bool| -> Result<()> {
        if !christmas {
            return write(colors, centiseconds);
        }
        // Snow keeps falling through the pauses, so they become several frames.
        for _ in 0..centiseconds.div_ceil(TICK) {
            write(&snow.decorate(colors, bulbs), TICK)?;
        }
        Ok(())
    };

    let (calendar, mut alive) = seed(weeks, columns);
    push(&calendar, 220, false)?;

    let mut heat: Vec<Vec<u8>> = alive
        .iter()
        .map(|row| {
            row.iter()
                .map(|&on| if on { NEWBORN } else { EMPTY })
                .collect()
        })
        .collect();
    push(&heat, 70, true)?;

    let mut seen = HashSet::from([alive.clone()]);
    for _ in 0..MAX_GENERATIONS {
        let next = step(&alive);
        for (y, row) in heat.iter_mut().enumerate() {
            for (x, color) in row.iter_mut().enumerate() {
                *color = match (alive[y][x], next[y][x]) {
                    (false, true) => NEWBORN,
                    // Survivors cool from newborn down to a steady orange.
                    (true, true) => (*color - 1).max(SETTLED),
                    (true, false) => EMPTY + TRAIL,
                    (false, false) => (*color - 1).max(EMPTY),
                };
            }
        }
        alive = next;
        push(&heat, TICK, true)?;
        // Once a state repeats, the rest of the run is already known.
        if !seen.insert(alive.clone()) {
            break;
        }
    }
    push(&heat, 120, true)?;
    drop(gif);
    Ok(bytes)
}

/// Snow that drifts down behind the live cells.
struct Snowfall {
    /// Column, starting row, and how many frames it takes to fall one row.
    flakes: Vec<(usize, usize, usize)>,
    frame: usize,
}

impl Snowfall {
    fn new(columns: usize) -> Self {
        let mut rng = Rng(0x5eed);
        let mut below = |n: usize| (rng.range(0.0, n as f32) as usize).min(n - 1);
        let flakes = (0..columns)
            .map(|_| (below(columns), below(ROWS), 2 + below(3)))
            .collect();
        Self { flakes, frame: 0 }
    }

    /// Adds the snow and, for live cells, turns settled ones into colored bulbs.
    fn decorate(&mut self, colors: &[Vec<u8>], bulbs: bool) -> Vec<Vec<u8>> {
        let mut scene = colors.to_vec();
        for (y, row) in scene.iter_mut().enumerate() {
            for (x, color) in row.iter_mut().enumerate() {
                if bulbs && *color == SETTLED {
                    *color = BULB + ((x + 2 * y) % 3) as u8;
                }
            }
        }
        for &(x, start, pace) in &self.flakes {
            let y = (start + self.frame / pace) % ROWS;
            if scene[y][x] == EMPTY {
                scene[y][x] = SNOW;
            }
        }
        self.frame += 1;
        scene
    }
}

/// The calendar as colors, and the busier half of its active days as live cells.
fn seed(weeks: &[Vec<u64>], columns: usize) -> (Vec<Vec<u8>>, Grid) {
    let mut active: Vec<u64> = weeks.iter().flatten().copied().filter(|&n| n > 0).collect();
    active.sort_unstable();
    let quartile = |q: usize| active.get(active.len() * q / 4).copied().unwrap_or(1);
    let cuts = [quartile(1), quartile(2), quartile(3)];

    let mut colors = vec![vec![EMPTY; columns]; ROWS];
    let mut alive = vec![vec![false; columns]; ROWS];
    let top = (ROWS - DAYS) / 2;
    for (x, week) in weeks.iter().enumerate() {
        for (y, &count) in week.iter().take(DAYS).enumerate().filter(|(_, n)| **n > 0) {
            let level = cuts.iter().filter(|&&cut| count >= cut).count() as u8;
            colors[top + y][MARGIN + x] = LEVEL + 1 + level;
            alive[top + y][MARGIN + x] = count >= cuts[1];
        }
    }
    (colors, alive)
}

/// One generation on a grid whose edges wrap around.
fn step(alive: &Grid) -> Grid {
    let (h, w) = (alive.len(), alive[0].len());
    let neighbors = |y: usize, x: usize| {
        [h - 1, 0, 1]
            .into_iter()
            .flat_map(|dy| [w - 1, 0, 1].map(|dx| (dy, dx)))
            .filter(|&(dy, dx)| (dy, dx) != (0, 0) && alive[(y + dy) % h][(x + dx) % w])
            .count()
    };
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| matches!((alive[y][x], neighbors(y, x)), (_, 3) | (true, 2)))
                .collect()
        })
        .collect()
}

fn paint(colors: &[Vec<u8>], width: usize, height: usize) -> Vec<u8> {
    let mut pixels = vec![0; width * height];
    for (y, row) in colors.iter().enumerate() {
        for (x, &color) in row.iter().enumerate() {
            let left = PAD + x * CELL;
            for line in 0..CELL - GAP {
                let start = (PAD + y * CELL + line) * width + left;
                pixels[start..start + CELL - GAP].fill(color);
            }
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blinker_oscillates() {
        let mut grid = vec![vec![false; 5]; 5];
        grid[2][1..4].fill(true);
        let turned = step(&grid);
        assert!((1..4).all(|y| turned[y][2]));
        assert_eq!(turned.iter().flatten().filter(|&&on| on).count(), 3);
        assert_eq!(step(&turned), grid);
    }

    #[test]
    fn renders_an_empty_and_a_partial_year() {
        for christmas in [false, true] {
            for weeks in [vec![vec![0; 7]; 53], vec![vec![0, 3], vec![9; 7]]] {
                assert!(render(&weeks, christmas).unwrap().starts_with(b"GIF89a"));
            }
        }
    }
}
