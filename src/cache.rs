//! One active loop, captured on demand. No unbounded collection of full images.
use crate::canvas::{Canvas, Cell, COLS, ROWS};
const CELLS: usize = COLS * ROWS;

enum Frame {
    Base,
    Sparse { indices: Vec<u16>, values: Vec<u32> },
    Dense(Vec<u32>),
}
pub struct LoopCache {
    pub rate: usize,
    base: Vec<u32>,
    frames: Vec<Option<Frame>>,
    pub captured: usize,
    pub bytes: usize,
    pub background: u32,
}
fn pack(c: Cell) -> u32 {
    if c.glyph <= 32 {
        32
    } else {
        (c.ink << 8) | c.glyph as u32
    }
}
fn unpack(p: u32) -> Cell {
    Cell {
        glyph: p as u8,
        ink: p >> 8,
    }
}
impl LoopCache {
    pub fn new(period: f64, rate: usize) -> Option<Self> {
        let count = (period * rate as f64).ceil() as usize;
        if count == 0 || count > 1080 {
            return None;
        }
        let mut frames = Vec::new();
        frames.try_reserve_exact(count).ok()?;
        frames.resize_with(count, || None);
        Some(Self {
            rate,
            base: Vec::new(),
            frames,
            captured: 0,
            bytes: 0,
            background: 0,
        })
    }
    pub fn count(&self) -> usize {
        self.frames.len()
    }
    pub fn index(&self, time: f64) -> usize {
        ((time * self.rate as f64 + 1e-7).floor() as usize).min(self.frames.len() - 1)
    }
    pub fn restore(&self, index: usize, canvas: &mut Canvas) -> bool {
        let Some(frame) = &self.frames[index] else {
            return false;
        };
        canvas.background = self.background;
        match frame {
            Frame::Base => {
                for (c, &p) in canvas.cells.iter_mut().zip(&self.base) {
                    *c = unpack(p);
                }
            }
            Frame::Sparse { indices, values } => {
                for (c, &p) in canvas.cells.iter_mut().zip(&self.base) {
                    *c = unpack(p);
                }
                for (&i, &v) in indices.iter().zip(values) {
                    canvas.cells[i as usize] = unpack(v);
                }
            }
            Frame::Dense(data) => {
                for (c, &p) in canvas.cells.iter_mut().zip(data) {
                    *c = unpack(p);
                }
            }
        }
        true
    }
    pub fn capture(&mut self, index: usize, canvas: &Canvas) -> bool {
        if self.frames[index].is_some() {
            return true;
        }
        if self.base.is_empty() {
            if self.base.try_reserve_exact(CELLS).is_err() {
                return false;
            }
            self.base.extend(canvas.cells.iter().copied().map(pack));
            self.background = canvas.background;
            self.bytes += self.base.len() * 4;
            self.frames[index] = Some(Frame::Base);
        } else {
            if canvas.background != self.background {
                return false;
            }
            let changed = canvas
                .cells
                .iter()
                .zip(&self.base)
                .filter(|(c, p)| pack(**c) != **p)
                .count();
            let frame = if changed * 6 < CELLS * 4 {
                let (mut indices, mut values) = (Vec::new(), Vec::new());
                if indices.try_reserve_exact(changed).is_err()
                    || values.try_reserve_exact(changed).is_err()
                {
                    return false;
                }
                for (i, (&c, &base)) in canvas.cells.iter().zip(&self.base).enumerate() {
                    let value = pack(c);
                    if value != base {
                        indices.push(i as u16);
                        values.push(value);
                    }
                }
                self.bytes += changed * 6;
                Frame::Sparse { indices, values }
            } else {
                let mut data = Vec::new();
                if data.try_reserve_exact(CELLS).is_err() {
                    return false;
                }
                data.extend(canvas.cells.iter().copied().map(pack));
                self.bytes += CELLS * 4;
                Frame::Dense(data)
            };
            self.frames[index] = Some(frame);
        }
        self.captured += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restores_deltas_random_access() {
        let mut cache = LoopCache::new(12.0, 30).unwrap();
        let mut c = Canvas::new();
        c.clear(0x060d1b);
        c.put(3, 2, b'C', 0xabcdef);
        assert!(cache.capture(5, &c));
        let base = c.cells.clone();
        c.put(3, 2, b'R', 0x123456);
        c.put(7, 4, b'@', 0xff8844);
        let changed = c.cells.clone();
        assert!(cache.capture(200, &c));
        assert!(cache.restore(5, &mut c));
        assert_eq!(
            c.cells.iter().map(|c| pack(*c)).collect::<Vec<_>>(),
            base.iter().map(|c| pack(*c)).collect::<Vec<_>>()
        );
        assert!(cache.restore(200, &mut c));
        assert_eq!(
            c.cells.iter().map(|c| pack(*c)).collect::<Vec<_>>(),
            changed.iter().map(|c| pack(*c)).collect::<Vec<_>>()
        );
        assert!(!cache.restore(17, &mut c));
        assert_eq!(cache.bytes, CELLS * 4 + 12);
    }
}
