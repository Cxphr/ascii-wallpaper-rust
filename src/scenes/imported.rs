//! Artwork from the three-scene archive; terminal I/O is not used.
use crate::canvas::{Canvas, COLS, ROWS, CELL_BG_DEFAULT};
use std::cell::RefCell;

type V3 = [f32; 3];
#[derive(Clone, Copy, PartialEq)]
struct Cell { c: u8, f: [u8; 3], b: [u8; 3] }
const CLEAR: Cell = Cell { c: b' ', f: [0; 3], b: [0; 3] };
const TR: u8 = 0xFF; // transparent marker for overlays

#[inline(always)] fn u8c(v: V3) -> [u8; 3] { [v[0].clamp(0., 255.) as u8, v[1].clamp(0., 255.) as u8, v[2].clamp(0., 255.) as u8] }
#[inline(always)] fn mix(a: V3, b: V3, t: f32) -> V3 { let t = t.clamp(0., 1.); [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }
#[inline(always)] fn mul(a: V3, k: f32) -> V3 { [a[0] * k, a[1] * k, a[2] * k] }
#[inline(always)] fn hs(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 * (1.0 / 65535.0)
}
/// Fast parabolic sine (max error ~0.001), no libm call.
#[inline(always)] fn fsin(x: f32) -> f32 {
    let x = x - (x * 0.159_154_94).floor() * 6.283_185_5;
    let y = if x > 3.141_592_7 { x - 6.283_185_5 } else { x };
    let b = 1.273_239_5 * y - 0.405_284_7 * y * y.abs();
    0.225 * (b * b.abs() - b) + b
}
#[inline(always)] fn fcos(x: f32) -> f32 { fsin(x + 1.570_796_3) }
#[inline(always)] fn ell(x: i32, y: i32, cx: f32, cy: f32, rx: f32, ry: f32) -> f32 {
    let a = (x as f32 - cx) / rx; let b = (y as f32 - cy) / ry; a * a + b * b
}
fn inpoly(p: &[[f32; 2]], x: f32, y: f32) -> bool {
    let mut inside = false; let mut j = p.len() - 1;
    for i in 0..p.len() {
        if (p[i][1] > y) != (p[j][1] > y) && x < (p[j][0] - p[i][0]) * (y - p[i][1]) / (p[j][1] - p[i][1]) + p[i][0] { inside = !inside; }
        j = i;
    }
    inside
}

struct Surf { w: i32, h: i32, v: Vec<Cell> }
impl Surf {
    fn new(w: i32, h: i32, fill: Cell) -> Self { Surf { w, h, v: vec![fill; (w * h) as usize] } }
    #[inline(always)] fn idx(&self, x: i32, y: i32) -> Option<usize> {
        if (x as u32) < (self.w as u32) && (y as u32) < (self.h as u32) { Some((y * self.w + x) as usize) } else { None }
    }
    #[inline(always)] fn bg(&mut self, x: i32, y: i32, c: V3) { if let Some(i) = self.idx(x, y) { self.v[i].b = u8c(c); } }
    #[inline(always)] fn put(&mut self, x: i32, y: i32, ch: u8, c: V3) { if let Some(i) = self.idx(x, y) { self.v[i].c = ch; self.v[i].f = u8c(c); } }
    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, ch: u8, c: V3) {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let n = (dx.abs().max(dy.abs() * 2.0) * 1.5) as i32 + 1;
        let a = if ch != 0 { ch } else {
            let (ax, ay) = (dx.abs(), dy.abs() * 2.0);
            if ay > 2.2 * ax { b'|' } else if ax > 2.2 * ay { b'-' } else if dx * dy > 0.0 { b'\\' } else { b'/' }
        };
        let inv = 1.0 / n as f32;
        for i in 0..=n { let t = i as f32 * inv; self.put((x0 + dx * t).round() as i32, (y0 + dy * t).round() as i32, a, c); }
    }
    fn blit(&mut self, o: &[Cell]) { for (d, s) in self.v.iter_mut().zip(o) { if s.c != TR { *d = *s; } } }
}

/* ============ 1. Low tide ============ */
const INK: V3 = [27., 26., 24.];
const CREAM: V3 = [247., 240., 224.];
const CU: V3 = [184., 115., 61.];
const RK1: [[f32; 2]; 7] = [[0., 0.62], [0.1, 0.57], [0.17, 0.66], [0.28, 0.7], [0.37, 0.84], [0.31, 1.], [0., 1.]];
const RK2: [[f32; 2]; 7] = [[1., 0.58], [0.9, 0.6], [0.82, 0.7], [0.7, 0.76], [0.63, 0.9], [0.68, 1.], [1., 1.]];
const RK3: [[f32; 2]; 4] = [[0.47, 0.7], [0.52, 0.67], [0.56, 0.72], [0.5, 0.75]];

struct S1 { base: Vec<Cell>, front: Vec<Cell>, pools: Vec<(i16, i16, u8, bool)> }
impl S1 {
    fn new(w: i32, h: i32) -> Self {
        let (wf, hf) = (w as f32, h as f32);
        let mut b = Surf::new(w, h, CLEAR);
        let hz = (hf * 0.62) as i32; let sea = (hf * 0.72) as i32;
        for y in 0..h { for x in 0..w {
            if y < hz { b.bg(x, y, mix([233., 220., 195.], [201., 138., 82.], (y as f32 / hz as f32).powf(1.6))); }
            else if y < sea { b.bg(x, y, INK); if y & 1 == 1 && hs(x / 6, y) < 0.5 { b.put(x, y, b'-', [150., 140., 115.]); } }
            else { b.bg(x, y, [216., 204., 176.]); }
        } }
        for y in 0..=hz { for x in 0..w { if ell(x, y, wf * 0.58, hz as f32, hf * 0.34, hf * 0.1) < 1.0 { b.bg(x, y, [176., 98., 48.]); } } }
        let ps = [[0.41, 0.79, 0.08, 0.04], [0.6, 0.87, 0.08, 0.05], [0.5, 0.95, 0.06, 0.03]];
        let mut pools = Vec::new();
        for (k, p) in ps.iter().enumerate() {
            let (cx, cy, rx, ry) = (p[0] * wf, p[1] * hf, p[2] * wf, p[3] * hf);
            for y in (cy - ry) as i32 - 1..=(cy + ry) as i32 + 1 { for x in (cx - rx) as i32 - 1..=(cx + rx) as i32 + 1 {
                let e = ell(x, y, cx, cy, rx, ry); if e > 1.0 { continue; }
                b.bg(x, y, mix([201., 138., 82.], [243., 234., 214.], (y as f32 - cy + ry) / (2.0 * ry)));
                pools.push((x as i16, y as i16, k as u8, e > 0.72));
            } }
        }
        let mut f = Surf::new(w, h, Cell { c: TR, f: [0; 3], b: [0; 3] });
        for p in [&RK1[..], &RK2[..], &RK3[..]] {
            for y in 0..h { for x in 0..w {
                let (nx, ny) = ((x as f32 + 0.5) / wf, (y as f32 + 0.5) / hf);
                if !inpoly(p, nx, ny) { continue; }
                f.bg(x, y, [22., 21., 18.]);
                f.put(x, y, if (x + y * 2) % 5 == 0 { b'/' } else { b' ' }, [120., 108., 84.]);
                if !inpoly(p, nx, (y as f32 - 0.5) / hf) { f.put(x, y, b'=', CU); }
            } }
        }
        S1 { base: b.v, front: f.v, pools }
    }
    fn draw(&self, t: f32, s: &mut Surf) {
        s.v.copy_from_slice(&self.base);
        let (w, h) = (s.w, s.h);
        let p = (t / 9.0) % 1.0; let r = fsin(std::f32::consts::PI * p);
        let amp = if p < 0.5 { 1.0 } else { (1.0 - (p - 0.5) * 2.2).max(0.0) };
        for &(x, y, k, edge) in &self.pools {
            let o = (fsin(y as f32 * 0.9 + t * 3.0 + k as f32) * amp * 3.0) as i32;
            let ch = if edge { b'.' } else if (x as i32 + o).rem_euclid(6) < 3 { b'=' } else { b' ' };
            s.put(x as i32, y as i32, ch, INK);
        }
        if r > 0.02 {
            let fy = h as f32 * (1.02 - 0.24 * r);
            for x in 0..w {
                let wy = fy + fsin(x as f32 * 0.1 + t * 2.0) * 1.5 * r; let y0 = wy.ceil() as i32;
                for y in y0.max(0)..h {
                    s.bg(x, y, CREAM); s.put(x, y, b' ', INK);
                    if (y - y0) % 3 == 2 && hs(x / 5, y) < 0.6 { s.put(x, y, b'-', [120., 112., 95.]); }
                }
                s.put(x, y0, b'~', INK);
                if hs(x, 3) < 0.35 { s.put(x, y0 - 1, b'o', INK); }
                if hs(x, 9) < 0.2 { s.put(x, y0 + 1, b'.', INK); }
            }
        }
        s.blit(&self.front);
    }
}

/* ============ 2. Forest after rain ============ */
const BR: [[f32; 6]; 4] = [[0.45, 0., 0.5, 0.12, 0.62, 0.2], [0.7, 0., 0.75, 0.1, 0.9, 0.18], [0.55, 0., 0.6, 0.06, 0.5, 0.16], [0.85, 0., 0.82, 0.12, 0.7, 0.08]];
const MOSS: V3 = [60., 98., 56.];
const GOLD: V3 = [235., 190., 90.];

fn fern(s: &mut Surf, bx: f32, by: f32, l: f32, ph: f32, lean: f32, t: f32) {
    const N: i32 = 22;
    let (mut a, mut x, mut y) = (-std::f32::consts::FRAC_PI_2 + lean, bx, by);
    let sw = fsin(t * 0.9 + ph) * 0.014;
    for i in 0..N {
        let (px, py) = (x, y);
        x += fcos(a) * l / N as f32 * 2.0; y += fsin(a) * l / N as f32;
        a += if lean > 0.0 { 0.05 } else { -0.05 } + sw;
        let k = i as f32 / N as f32;
        let col = mix([70., 105., 60.], [130., 170., 95.], k);
        s.line(px, py, x, y, 0, col);
        if i > 2 {
            let ll = (1.0 - k).powf(0.7) * l * 0.3; let c2 = mul(col, 0.85);
            for d in [-1.15f32, 1.15] { s.line(x, y, x + fcos(a + d) * ll * 2.0, y + fsin(a + d) * ll, 0, c2); }
        }
    }
}
struct S2 { base: Vec<Cell>, px: f32, py: f32, rx: f32, ry: f32, dark: Vec<u16> }
impl S2 {
    fn new(w: i32, h: i32) -> Self {
        let (wf, hf) = (w as f32, h as f32);
        let mut b = Surf::new(w, h, CLEAR);
        for y in 0..h { for x in 0..w { b.bg(x, y, mix([15., 23., 17.], [5., 7., 5.], y as f32 / hf)); } }
        for y in 0..h { for x in 0..w {
            let u = x as f32 - (wf * 0.74 - wf * 0.29 * y as f32 / hf);
            let wd = wf * 0.06 * (1.0 - 0.4 * y as f32 / hf);
            let k = (1.0 - u.abs() / wd) * (1.0 - y as f32 / hf * 0.7);
            if k <= 0.0 { continue; }
            b.bg(x, y, mix([15., 23., 17.], [120., 90., 30.], k * 0.35));
            if hs(x, y) < k * 0.9 { b.put(x, y, if hs(x + 1, y) < 0.5 { b'.' } else { b':' }, mix([120., 90., 30.], GOLD, k)); }
        } }
        for br in &BR { for j in 0..30 {
            let pt = |s: f32| { let m = 1.0 - s; (m * m * br[0] + 2.0 * m * s * br[2] + s * s * br[4], m * m * br[1] + 2.0 * m * s * br[3] + s * s * br[5]) };
            let (x1, y1) = pt(j as f32 / 30.0); let (x2, y2) = pt((j + 1) as f32 / 30.0);
            b.line(x1 * wf, y1 * hf, x2 * wf, y2 * hf, 0, MOSS); b.line(x1 * wf + 1.0, y1 * hf, x2 * wf + 1.0, y2 * hf, 0, MOSS);
        } }
        let (px, py, rx, ry) = (wf * 0.62, hf * 0.86, wf * 0.22, hf * 0.075);
        for y in (py - ry) as i32 - 1..=(py + ry) as i32 + 1 { for x in (px - rx) as i32 - 1..=(px + rx) as i32 + 1 {
            let e = ell(x, y, px, py, rx, ry); if e > 1.0 { continue; }
            b.bg(x, y, [2., 3., 2.]); b.put(x, y, if e > 0.9 { b'.' } else { b' ' }, [50., 80., 46.]);
        } }
        let n = (wf * 0.3) as usize;
        let dark = (0..n).map(|x| ((0.08 + 0.92 * x as f32 / n as f32) * 256.0) as u16).collect();
        S2 { base: b.v, px, py, rx, ry, dark }
    }
    fn draw(&self, t: f32, s: &mut Surf) {
        s.v.copy_from_slice(&self.base);
        let (w, h) = (s.w, s.h); let (wf, hf) = (w as f32, h as f32);
        let (px, py, rx, ry) = (self.px, self.py, self.rx, self.ry);
        let cyc = t % 4.5; let rip = if cyc > 0.55 { cyc - 0.55 } else { -1.0 };
        for k in 0..4 {
            for y in (py - ry) as i32 + 1..(py + ry) as i32 {
                let row = (y as f32 - (py - ry)) / (2.0 * ry);
                let xc = px + (k as f32 - 1.5) * rx * 0.5 + fsin(y as f32 * 0.7 + k as f32) * 1.5;
                let mut o = 0.0;
                if rip >= 0.0 { let d = ((xc - px).powi(2) + ((y as f32 - py) * 3.2).powi(2)).sqrt(); let rr = rip * 28.0; o = 4.0 * (-rip * 0.9).exp() * fsin((d - rr) * 0.5) * (-(d - rr).abs() / 10.0).exp(); }
                let col = mul(MOSS, 1.0 - row * 0.6);
                for i in -3..=3 { let xx = (xc + o + i as f32).round() as i32; if ell(xx, y, px, py, rx, ry) < 1.0 { s.put(xx, y, b'=', col); } }
            }
        }
        if rip >= 0.0 { for k in 0..3 {
            let a = rip - k as f32 * 0.35; if a <= 0.0 { continue; }
            let c = mul(GOLD, (-a * 0.8).exp());
            for i in 0..80 { let th = i as f32 * 0.0785398; s.put((px + fcos(th) * a * 28.0).round() as i32, (py + fsin(th) * a * 8.4).round() as i32, b'~', c); }
        } }
        if cyc < 0.55 { let q = cyc / 0.55; s.put(px as i32, (q * q * py) as i32, b'o', GOLD); }
        fern(s, wf * 0.42, hf * 1.02, hf * 0.62, 0.0, -0.5, t);
        fern(s, wf * 0.86, hf * 1.02, hf * 0.5, 2.0, 0.55, t);
        fern(s, wf * 0.5, hf * 1.02, hf * 0.34, 4.0, 0.25, t);
        let wu = w as usize;
        for y in 0..h as usize { for (x, &k) in self.dark.iter().enumerate() {
            let c = &mut s.v[y * wu + x];
            for i in 0..3 { c.f[i] = ((c.f[i] as u16 * k) >> 8) as u8; c.b[i] = ((c.b[i] as u16 * k) >> 8) as u8; }
        } }
    }
}

/* ============ 3. Sunny prairie ============ */
const PAL: [V3; 6] = [[255., 120., 170.], [235., 60., 60.], [250., 250., 245.], [170., 110., 230.], [255., 160., 50.], [255., 225., 70.]];
const C8: [f32; 8] = [1., 0.7071, 0., -0.7071, -1., -0.7071, 0., 0.7071];
const S8: [f32; 8] = [0., 0.7071, 1., 0.7071, 0., -0.7071, -1., -0.7071];
struct Fl { x: f32, y: f32, len: f32, d: f32, col: V3, rr: f32 }
struct S3 {
    base: Vec<Cell>, grass: Vec<(u32, f32, [u8; 3], u8)>, trunk: Vec<Cell>,
    canopy: Vec<Cell>, cx0: i32, cw: i32, cy1: i32, fl: Vec<Fl>, split: usize, hy: i32,
}
impl S3 {
    fn new(w: i32, h: i32) -> Self {
        let (wf, hf) = (w as f32, h as f32);
        let hy = (hf * 0.52) as i32;
        let mut b = Surf::new(w, h, CLEAR);
        for y in 0..hy { for x in 0..w { b.bg(x, y, mix([92., 170., 235.], [190., 225., 245.], (y as f32 / hy as f32).powf(1.3))); } }
        let (sx, sy, sr) = (wf * 0.2, hf * 0.14, hf * 0.14);
        for y in 0..(hf * 0.4) as i32 { for x in 0..(wf * 0.5) as i32 { if ell(x, y, sx, sy, sr * 2.0, sr) < 1.0 { b.bg(x, y, [255., 238., 120.]); } } }
        for x in 0..w {
            let xf = x as f32;
            let r1 = hy - 4 - (fsin(xf * 0.05 + 1.0) * 2.0 + fsin(xf * 0.13)) as i32;
            let r2 = hy - (fsin(xf * 0.04 + 3.0) * 1.5) as i32;
            for y in r1..hy { b.bg(x, y, [122., 172., 128.]); }
            for y in r2..hy { b.bg(x, y, [96., 160., 90.]); }
        }
        let mut grass = Vec::new();
        for y in hy..h { for x in 0..w {
            let d = (y - hy) as f32 / (h - hy) as f32;
            b.bg(x, y, mix([106., 170., 86.], [46., 104., 42.], d));
            if hs(x, y) < 0.25 + 0.3 * d {
                let col = u8c(mix([120., 190., 90.], [170., 225., 110.], hs(x + 9, y)));
                grass.push(((y * w + x) as u32, x as f32 * 0.15 + y as f32 * 0.3, col, if hs(x, y + 7) < 0.5 { b'|' } else { b'"' }));
            }
        } }
        // tree
        let (tx, top, base_y) = (wf * 0.7, hf * 0.44, hf * 0.8);
        for y in (base_y - hf * 0.05) as i32..=(base_y + hf * 0.05) as i32 { for x in 0..w {
            if y as f32 > hf * 0.52 && ell(x, y, tx + wf * 0.05, base_y, wf * 0.22, hf * 0.05) < 1.0 {
                if let Some(i) = b.idx(x, y) { let c = &mut b.v[i]; c.b = [(c.b[0] as f32 * 0.7) as u8, (c.b[1] as f32 * 0.75) as u8, (c.b[2] as f32 * 0.7) as u8]; }
            }
        } }
        let mut tr = Surf::new(w, h, Cell { c: TR, f: [0; 3], b: [0; 3] });
        for y in top as i32..=base_y as i32 {
            let k = (y as f32 - top) / (base_y - top); let hw = wf * (0.014 + 0.02 * k + 0.03 * k.powi(6));
            for x in (tx - hw) as i32..=(tx + hw) as i32 {
                let l = (x as f32 - (tx - hw)) / (2.0 * hw);
                tr.bg(x, y, mix([120., 82., 52.], [62., 40., 24.], l));
                tr.put(x, y, if hs(x, y) < 0.5 { b'|' } else { b':' }, mix([70., 44., 26.], [40., 26., 16.], l));
            }
        }
        let bc = [70., 44., 26.];
        for (dx, ty, tw) in [(-0.17, 0.36, 2.0), (0.17, 0.36, 2.0), (-0.1, 0.3, 6.0), (0.1, 0.3, 6.0)] {
            tr.line(tx, top + tw, tx + dx * wf, hf * ty, 0, bc);
        }
        // canopy (static, shifted per row at draw time)
        let bl: [[f32; 4]; 8] = [[-0.2, 0.3, 0.14, 0.17], [-0.08, 0.2, 0.15, 0.18], [0.07, 0.18, 0.15, 0.17], [0.2, 0.28, 0.14, 0.17], [-0.13, 0.38, 0.11, 0.12], [0.14, 0.38, 0.11, 0.12], [0., 0.3, 0.2, 0.2], [0., 0.1, 0.12, 0.1]];
        let cx0 = (tx - wf * 0.4).max(0.0) as i32; let cx1 = ((tx + wf * 0.4) as i32).min(w); let cw = cx1 - cx0; let cy1 = (hf * 0.6) as i32;
        let lf = *b"&%#@8";
        let mut can = vec![Cell { c: TR, f: [0; 3], b: [0; 3] }; (cw * cy1).max(0) as usize];
        for y in 0..cy1 { for x in cx0..cx1 {
            let (mut best, mut n) = (9.0f32, 0.0f32);
            for p in &bl {
                let (cx, cy, rx, ry) = (tx + p[0] * wf, p[1] * hf, p[2] * wf * 1.3, p[3] * hf * 1.3);
                let e = ell(x, y, cx, cy, rx, ry);
                if e < best { best = e; n = (x as f32 - cx) / rx * -0.5 + (y as f32 - cy) / ry * 0.6; }
            }
            if best > 1.0 { continue; }
            let l = (0.55 - n * 0.4 + hs(x, y) * 0.3 - best * 0.15).clamp(0.0, 1.0);
            can[(y * cw + x - cx0) as usize] = Cell {
                c: lf[(hs(x + 3, y + 5) * 5.0) as usize % 5],
                f: u8c(mix([25., 95., 35.], [150., 215., 80.], l)), b: u8c(mix([14., 62., 26.], [90., 160., 50.], l * 0.8)),
            };
        } }
        // flowers, sorted by depth by construction
        let n = 330; let mut fl = Vec::with_capacity(n); let mut split = n;
        for i in 0..n {
            let d = (i as f32 / n as f32).powf(0.8);
            let y = hy as f32 + 2.0 + d * (hf - hy as f32 - 3.0);
            if split == n && y > hf * 0.8 { split = i; }
            fl.push(Fl { x: hs(i as i32, 1) * wf, y, len: 1.0 + d * 4.0, d, col: PAL[(hs(i as i32, 2) * 6.0) as usize % 6], rr: if d < 0.35 { 0.0 } else if d > 0.7 { 3.0 } else { 2.0 } });
        }
        S3 { base: b.v, grass, trunk: tr.v, canopy: can, cx0, cw, cy1, fl, split, hy }
    }
    fn flowers(&self, s: &mut Surf, t: f32, r: std::ops::Range<usize>) {
        for f in &self.fl[r] {
            let hx = f.x + fsin(t * 1.8 + f.x * 0.15) * (0.5 + f.d); let hy = f.y - f.len;
            s.line(f.x, f.y, hx, hy, 0, [50., 130., 50.]);
            if f.rr == 0.0 { s.put(hx.round() as i32, hy.round() as i32, b'*', f.col); }
            else {
                for k in 0..8 { s.put((hx + C8[k] * f.rr).round() as i32, (hy + S8[k] * f.rr * 0.5).round() as i32, b'o', f.col); }
                s.put(hx.round() as i32, hy.round() as i32, b'@', [255., 215., 40.]);
            }
        }
    }
    fn draw(&self, t: f32, s: &mut Surf) {
        s.v.copy_from_slice(&self.base);
        let (w, h) = (s.w, s.h); let (wf, hf) = (w as f32, h as f32);
        for &(i, ph, col, alt) in &self.grass {
            let k = fsin(ph + t * 1.8);
            let c = &mut s.v[i as usize]; c.c = if k > 0.35 { b'/' } else if k < -0.35 { b'\\' } else { alt }; c.f = col;
        }
        let (sx, sy, sr) = (wf * 0.2, hf * 0.14, hf * 0.14);
        for k in 0..14 { let a = k as f32 * 0.448799 + t * 0.2; let (c, sn) = (fcos(a), fsin(a)); s.line(sx + c * sr * 2.5, sy + sn * sr * 1.25, sx + c * sr * 3.4, sy + sn * sr * 1.7, 0, [255., 220., 90.]); }
        for k in 0..3 {
            let cx = (t * 1.5 + k as f32 * wf * 0.4 + 20.0).rem_euclid(wf + 60.0) - 30.0; let cy = hf * (0.12 + k as f32 * 0.1);
            for j in 0..3 { for y in cy as i32 - 4..=cy as i32 + 4 { for x in cx as i32 - 16..=cx as i32 + 16 {
                if ell(x, y, cx + (j as f32 - 1.0) * 9.0, cy + if j == 1 { -1.5 } else { 0.0 }, 9.0 - (j % 2) as f32 * 2.0, 2.7) < 1.0 {
                    s.bg(x, y, mix([252., 252., 255.], [222., 230., 245.], (y as f32 - cy + 4.0) / 8.0));
                }
            } } }
        }
        let _ = self.hy;
        self.flowers(s, t, 0..self.split);
        s.blit(&self.trunk);
        for y in 0..self.cy1 {
            let sh = (fsin(t * 0.9 + y as f32 * 0.12) * 1.2).round() as i32;
            let row = &self.canopy[(y * self.cw) as usize..((y + 1) * self.cw) as usize];
            for (i, c) in row.iter().enumerate() {
                if c.c == TR { continue; }
                let x = self.cx0 + i as i32 + sh;
                if let Some(j) = s.idx(x, y) { s.v[j] = *c; }
            }
        }
        self.flowers(s, t, self.split..self.fl.len());
    }
}

enum Scene { A(S1), B(S2), C(S3) }
impl Scene {
    fn new(i: usize, w: i32, h: i32) -> Self { match i { 0 => Scene::A(S1::new(w, h)), 1 => Scene::B(S2::new(w, h)), _ => Scene::C(S3::new(w, h)) } }
    fn draw(&self, t: f32, s: &mut Surf) { match self { Scene::A(x) => x.draw(t, s), Scene::B(x) => x.draw(t, s), Scene::C(x) => x.draw(t, s) } }
}


thread_local! {
    static STATE: RefCell<Option<(usize, Scene, Surf)>> = const { RefCell::new(None) };
}

pub fn draw(index: usize, canvas: &mut Canvas, t: f32) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.as_ref().map(|s| s.0) != Some(index) {
            *state = Some((index, Scene::new(index, COLS as i32, ROWS as i32),
                           Surf::new(COLS as i32, ROWS as i32, CLEAR)));
        }
        let (_, scene, surface) = state.as_mut().unwrap();
        // Ease back to the starting time instead of abruptly resetting the motion.
        let phase = t * std::f32::consts::TAU / 12.0;
        let elapsed = (1.0 - phase.cos()) * 1.5;
        scene.draw(elapsed, surface);
        let rgb = |[r, g, b]: [u8; 3]| ((r as u32) << 16) | ((g as u32) << 8) | b as u32;
        for (cell, p) in canvas.cells.iter_mut().zip(&surface.v) {
            cell.glyph = p.c.clamp(32, 126);
            cell.ink = if cell.glyph == b' ' { 0 } else { rgb(p.f) };
            let bg = rgb(p.b);
            cell.bg = if bg == canvas.background { CELL_BG_DEFAULT } else { bg + 1 };
        }
    });
}
