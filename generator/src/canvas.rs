//! A small indexed-color screen: a title bar with a play field below it.

pub const WIDTH: i32 = 424;
/// Height of the play field. Drawing coordinates start at its top left.
pub const HEIGHT: i32 = 184;
pub const BAR: i32 = 16;
pub const FULL_HEIGHT: i32 = HEIGHT + BAR;

pub const BG: u8 = 0;
pub const CELL: u8 = 1;
pub const DIM: u8 = 2;
pub const MID: u8 = 3;
/// `LEVEL + n` is the color of contribution level `n`, from 1 to 4.
pub const LEVEL: u8 = 3;
pub const RED: u8 = LEVEL + 4;
pub const HOT: u8 = 8;
pub const WHITE: u8 = 9;
pub const SNOW: u8 = 10;
pub const GOLD: u8 = 11;
pub const BLUE: u8 = 12;
pub const PINK: u8 = 13;
pub const TEAL: u8 = 14;
/// Not a color: marks pixels that match the previous frame.
pub const UNCHANGED: u8 = 15;

pub const PALETTE: [[u8; 3]; 16] = [
    [0x14, 0x0c, 0x0d],
    [0x1f, 0x14, 0x15],
    [0x3a, 0x17, 0x1a],
    [0x6b, 0x1c, 0x1f],
    [0x5e, 0x14, 0x16],
    [0x94, 0x18, 0x1a],
    [0xc9, 0x21, 0x1f],
    [0xf5, 0x40, 0x3a],
    [0xff, 0xd9, 0xd3],
    [0xff, 0xfa, 0xf5],
    [0x9c, 0x7a, 0x88],
    [0xff, 0xd3, 0x5c],
    [0x3f, 0x6f, 0xd8],
    [0xff, 0x9a, 0xa8],
    [0x7f, 0xd6, 0xd0],
    [0x00, 0x00, 0x00],
];

/// The same colors with the background of the winter header.
pub fn winter_palette() -> [[u8; 3]; 16] {
    let mut palette = PALETTE;
    palette[BG as usize] = [0x1c, 0x0c, 0x16];
    palette[CELL as usize] = [0x2a, 0x14, 0x20];
    palette[DIM as usize] = [0x45, 0x20, 0x2f];
    palette
}

pub struct Canvas {
    pub pixels: Vec<u8>,
}

impl Canvas {
    pub fn new() -> Self {
        Self { pixels: vec![BG; (WIDTH * FULL_HEIGHT) as usize] }
    }

    pub fn clear(&mut self) {
        self.pixels.fill(BG);
    }

    /// Clipped to the play field, so nothing draws over the title bar.
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u8) {
        self.fill(x, (y + BAR).max(BAR), w, h + y.min(0), color);
    }

    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u8) {
        let (left, right) = (x.max(0), (x + w).min(WIDTH));
        if left >= right {
            return;
        }
        for row in y.max(0)..(y + h).min(FULL_HEIGHT) {
            let start = row * WIDTH;
            self.pixels[(start + left) as usize..(start + right) as usize].fill(color);
        }
    }

    /// Paints a flake only where the background shows.
    pub fn snow(&mut self, x: i32, y: i32, size: i32) {
        for row in y..y + size {
            for column in x..x + size {
                if (0..WIDTH).contains(&column) && (0..HEIGHT).contains(&row) {
                    let pixel = &mut self.pixels[((row + BAR) * WIDTH + column) as usize];
                    if *pixel <= CELL {
                        *pixel = SNOW;
                    }
                }
            }
        }
    }

    pub fn disc(&mut self, x: i32, y: i32, radius: i32, color: u8) {
        for dy in -radius..=radius {
            let half = ((radius * radius + radius - dy * dy).max(0) as f32).sqrt() as i32;
            self.rect(x - half, y + dy, 2 * half + 1, 1, color);
        }
    }

    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), color: u8) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0);
        for i in 0..=steps as i32 {
            let t = i as f32 / steps;
            self.rect((from.0 + dx * t) as i32, (from.1 + dy * t) as i32, 1, 1, color);
        }
    }

    /// Draws rows of characters, using `color` to pick each one's color.
    pub fn sprite(&mut self, rows: &[&str], x: i32, y: i32, scale: i32, color: impl Fn(char) -> u8) {
        for (row, line) in (0..).zip(rows) {
            for (column, c) in (0..).zip(line.chars()).filter(|(_, c)| *c != '.') {
                self.rect(x + column * scale, y + row * scale, scale, scale, color(c));
            }
        }
    }

    pub fn title_bar(&mut self, title: &str, score: &str) {
        self.fill(0, 0, WIDTH, BAR, DIM);
        self.text(6, 3 - BAR, title, WHITE);
        self.text(WIDTH - 6 - score.len() as i32 * 8 + 2, 3 - BAR, score, HOT);
    }

    /// Letters are 6 by 10 pixels, 8 apart.
    pub fn text(&mut self, x: i32, y: i32, text: &str, color: u8) {
        for (i, c) in (0..).zip(text.chars()) {
            for (row, bits) in (0..).zip(glyph(c)) {
                for column in (0..3).filter(|column| bits >> (2 - column) & 1 == 1) {
                    self.fill(x + i * 8 + column * 2, y + BAR + row * 2, 2, 2, color);
                }
            }
        }
    }
}

/// A 3 by 5 pixel letter, one number of three bits per row.
fn glyph(c: char) -> [u8; 5] {
    match c.to_ascii_uppercase() {
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [6, 5, 5, 5, 5],
        'O' => [7, 5, 5, 5, 7],
        'P' => [7, 5, 7, 4, 4],
        'Q' => [7, 5, 5, 7, 1],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [7, 1, 7, 4, 7],
        '3' => [7, 1, 3, 1, 7],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 7, 1, 7],
        '6' => [7, 4, 7, 5, 7],
        '7' => [7, 1, 1, 2, 2],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 7],
        '-' => [0, 0, 7, 0, 0],
        '/' => [1, 1, 2, 4, 4],
        _ => [0; 5],
    }
}
