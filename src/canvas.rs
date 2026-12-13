pub const COLS: usize = 240;
pub const ROWS: usize = 77;
// Zero inherits the scene background; other values encode RGB + 1.
pub const CELL_BG_DEFAULT: u32 = 0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub glyph: u8,
    pub ink: u32,
    pub bg: u32,
}

pub struct Canvas {
    pub cells: Vec<Cell>,
    pub background: u32,
}
impl Default for Canvas {
    fn default() -> Self {
        Self::new()
    }
}
impl Canvas {
    pub fn new() -> Self {
        Self {
            cells: vec![Cell::default(); COLS * ROWS],
            background: 0x060d1b,
        }
    }
    pub fn clear(&mut self, background: u32) {
        self.background = background & 0xffffff;
        self.cells.fill(Cell::default());
    }
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, glyph: u8, ink: u32) {
        if (0..COLS as i32).contains(&x) && (0..ROWS as i32).contains(&y) {
            self.cells[y as usize * COLS + x as usize] = Cell {
                glyph: glyph.clamp(32, 126),
                ink: ink & 0xffffff,
                bg: CELL_BG_DEFAULT,
            };
        }
    }
    pub fn text(&mut self, x: i32, y: i32, text: &str, ink: u32) {
        for (i, ch) in text.bytes().enumerate() {
            self.put(x + i as i32, y, ch, ink);
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, ch: u8, ink: u32) {
        for yy in y.max(0)..(y + h).min(ROWS as i32) {
            for xx in x.max(0)..(x + w).min(COLS as i32) {
                self.put(xx, yy, ch, ink);
            }
        }
    }
    pub fn line(&mut self, mut x: i32, mut y: i32, x1: i32, y1: i32, ch: u8, ink: u32) {
        let dx = (x1 - x).abs();
        let dy = -(y1 - y).abs();
        let sx = if x < x1 { 1 } else { -1 };
        let sy = if y < y1 { 1 } else { -1 };
        let mut error = dx + dy;
        loop {
            self.put(x, y, ch, ink);
            if x == x1 && y == y1 {
                break;
            }
            let e = 2 * error;
            if e >= dy {
                error += dy;
                x += sx;
            }
            if e <= dx {
                error += dx;
                y += sy;
            }
        }
    }
    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, ch: u8, ink: u32) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        for y in ((cy - ry).floor() as i32).max(0)..=((cy + ry).ceil() as i32).min(ROWS as i32 - 1)
        {
            let v = (y as f32 - cy) / ry;
            let span = rx * (1.0 - v * v).max(0.0).sqrt();
            for x in ((cx - span).ceil() as i32).max(0)
                ..=((cx + span).floor() as i32).min(COLS as i32 - 1)
            {
                self.put(x, y, ch, ink);
            }
        }
    }
}
#[inline]
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |s: u32| {
        let x = ((a >> s) & 255u32) as f32;
        let y = ((b >> s) & 255u32) as f32;
        (x + (y - x) * t).round() as u32
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}
#[inline]
pub fn hash(mut seed: u32) -> f32 {
    seed ^= seed >> 16;
    seed = seed.wrapping_mul(0x7feb352d);
    seed ^= seed >> 15;
    seed = seed.wrapping_mul(0x846ca68b);
    seed ^= seed >> 16;
    (seed >> 8) as f32 / 16_777_216.0
}
#[inline]
pub fn shade(light: f32) -> u8 {
    b" .,:;i+=x*%#@"[(light.clamp(0.0, 1.0) * 12.0) as usize]
}
