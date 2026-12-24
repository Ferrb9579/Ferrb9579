use super::{Cell, Game};
use crate::{
    canvas::{CELL, Canvas, HOT, LEVEL, WHITE},
    rng::Rng,
    year::{DAYS, WEEKS, Year},
};
use std::collections::VecDeque;

const COLUMNS: i32 = WEEKS as i32;
const ROWS: i32 = 23;
const FLASH: u32 = 9;

type Piece = [Cell; 4];

const PIECES: [Piece; 7] = [
    [(0, 0), (1, 0), (2, 0), (3, 0)],
    [(0, 0), (1, 0), (0, 1), (1, 1)],
    [(0, 0), (1, 0), (2, 0), (1, 1)],
    [(0, 0), (1, 0), (2, 0), (0, 1)],
    [(0, 0), (1, 0), (2, 0), (2, 1)],
    [(0, 0), (1, 0), (1, 1), (2, 1)],
    [(1, 0), (2, 0), (0, 1), (1, 1)],
];

struct Falling {
    piece: Piece,
    x: i32,
    y: i32,
    landing: i32,
    color: u8,
}

pub struct Tetris {
    /// Rows from the top; 0 is empty, otherwise a contribution level.
    board: Vec<[u8; WEEKS]>,
    falling: Option<Falling>,
    recent: VecDeque<usize>,
    full: Vec<usize>,
    flash: u32,
    pieces: u8,
    lines: usize,
}

impl Tetris {
    pub fn new(year: &Year, _: &mut Rng) -> Self {
        let mut board = vec![[0; WEEKS]; ROWS as usize];
        for (week, day, level) in year.active() {
            board[ROWS as usize - DAYS + day][week] = level;
        }
        let mut game = Self {
            board,
            falling: None,
            recent: VecDeque::new(),
            full: Vec::new(),
            flash: 0,
            pieces: 0,
            lines: 0,
        };
        game.find_full_rows();
        game.next_piece();
        game
    }

    fn filled(&self, x: i32, y: i32) -> bool {
        !(0..COLUMNS).contains(&x) || y >= ROWS || y >= 0 && self.board[y as usize][x as usize] > 0
    }

    fn fits(&self, piece: &Piece, x: i32, y: i32) -> bool {
        piece.iter().all(|&(dx, dy)| !self.filled(x + dx, y + dy))
    }

    fn find_full_rows(&mut self) {
        let rows = self.board.iter().enumerate();
        self.full = rows.filter(|(_, row)| row.iter().all(|&c| c > 0)).map(|(y, _)| y).collect();
        self.flash = FLASH;
    }

    /// Tries every piece in every place and keeps the best landing.
    fn next_piece(&mut self) {
        let mut best: Option<(f32, usize, Falling)> = None;
        for (kind, mut piece) in PIECES.into_iter().enumerate() {
            let repeats = self.recent.iter().filter(|&&recent| recent == kind).count();
            for _ in 0..4 {
                piece = turned(&piece);
                for x in (0..COLUMNS).filter(|&x| self.fits(&piece, x, 0)) {
                    let landing = (0..ROWS).take_while(|&y| self.fits(&piece, x, y)).last().unwrap_or(0);
                    let score = self.rate(&piece, x, landing) - repeats as f32 * 2.5;
                    if best.as_ref().is_none_or(|(top, ..)| score > *top) {
                        let color = 1 + self.pieces % 4;
                        best = Some((score, kind, Falling { piece, x, y: -2, landing, color }));
                    }
                }
            }
        }
        self.pieces = self.pieces.wrapping_add(1);
        self.falling = best.map(|(_, kind, falling)| {
            self.recent.push_back(kind);
            if self.recent.len() > 4 {
                self.recent.pop_front();
            }
            falling
        });
    }

    /// Higher is better: low, snug, and without holes underneath.
    fn rate(&self, piece: &Piece, x: i32, y: i32) -> f32 {
        let cells = piece.map(|(dx, dy)| (x + dx, y + dy));
        let taken = |x, y| self.filled(x, y) || cells.contains(&(x, y));
        let holes: usize =
            cells.iter().map(|&(x, y)| (y + 1..ROWS).take_while(|&below| !taken(x, below)).count()).sum();
        let touching = cells
            .iter()
            .flat_map(|&(x, y)| [(x + 1, y), (x - 1, y), (x, y + 1)])
            .filter(|&(x, y)| self.filled(x, y))
            .count();
        let depth: i32 = cells.iter().map(|cell| cell.1).sum();
        let mut rows = cells.map(|cell| cell.1).to_vec();
        rows.dedup();
        let progress: f32 = rows
            .iter()
            .map(|&y| {
                let filled = (0..COLUMNS).filter(|&x| taken(x, y)).count() as f32;
                filled / COLUMNS as f32 * 4.0 + if filled as i32 == COLUMNS { 40.0 } else { 0.0 }
            })
            .sum();
        depth as f32 * 1.5 + touching as f32 * 1.6 - holes as f32 * 14.0 + progress
    }
}

/// A quarter turn, moved back against the axes.
fn turned(piece: &Piece) -> Piece {
    let turned = piece.map(|(x, y)| (-y, x));
    let left = turned.iter().map(|cell| cell.0).min().unwrap_or(0);
    let mut cells = turned.map(|(x, y)| (x - left, y));
    cells.sort_unstable_by_key(|cell| cell.1);
    cells
}

impl Game for Tetris {
    fn step(&mut self, _: &mut Rng) {
        if !self.full.is_empty() {
            self.flash -= 1;
            if self.flash == 0 {
                self.lines += self.full.len();
                for y in self.full.drain(..) {
                    self.board.remove(y);
                    self.board.insert(0, [0; WEEKS]);
                }
                self.next_piece();
            }
            return;
        }
        for _ in 0..2 {
            let Some(falling) = &mut self.falling else { return };
            if falling.y < falling.landing {
                falling.y += 1;
                continue;
            }
            for (dx, dy) in falling.piece {
                self.board[(falling.y + dy) as usize][(falling.x + dx) as usize] = falling.color;
            }
            self.falling = None;
            self.find_full_rows();
            if self.full.is_empty() {
                self.next_piece();
            }
            return;
        }
    }

    fn draw(&self, canvas: &mut Canvas) {
        for (y, row) in self.board.iter().enumerate() {
            let flashing = self.full.contains(&y) && (self.flash / 2).is_multiple_of(2);
            for (x, &level) in (0..).zip(row) {
                let color = match level {
                    _ if flashing => WHITE,
                    0 => CELL,
                    level => LEVEL + level,
                };
                canvas.rect(x * 8, y as i32 * 8, 7, 7, color);
            }
        }
        if let Some(falling) = &self.falling {
            for (dx, dy) in falling.piece {
                canvas.rect((falling.x + dx) * 8, (falling.y + dy) * 8, 7, 7, HOT);
            }
        }
    }

    fn score(&self) -> String {
        format!("LINES {}", self.lines)
    }

    fn done(&self) -> bool {
        self.falling.is_none() && self.full.is_empty()
    }
}
