//! Procedural ASCII reinterpretations, built from silhouettes and drawn marks.
//! All animated terms complete an integer number of cycles in twelve seconds.
use crate::canvas::{hash, mix, shade, Canvas, Cell};
use std::f32::consts::TAU;
use std::sync::OnceLock;

pub fn draw(index: usize, c: &mut Canvas, t: f32) {
    let p = (t.rem_euclid(12.0) / 12.0) * TAU;
    match index {
        0 => creation(c, p),
        1 => wave(c, p),
        2 => pearl(c, p),
        3 => scream(c, p),
        4 => starry(c, p),
        _ => c99(c, p),
    }
}

// Only static drawing is cached. A scene's first frame builds these small layers;
// subsequent frames restore cells without allocating or changing sample times.
struct Snapshot {
    cells: Box<[Cell]>,
    background: u32,
}
fn restore(c: &mut Canvas, cache: &OnceLock<Snapshot>, draw: impl FnOnce(&mut Canvas)) {
    let saved = cache.get_or_init(|| {
        let mut base = Canvas::new();
        draw(&mut base);
        Snapshot {
            cells: base.cells.into_boxed_slice(),
            background: base.background,
        }
    });
    c.cells.copy_from_slice(&saved.cells);
    c.background = saved.background;
}
fn overlay(c: &mut Canvas, cache: &OnceLock<Vec<(usize, Cell)>>, draw: impl FnOnce(&mut Canvas)) {
    let saved = cache.get_or_init(|| {
        let mut layer = Canvas::new();
        draw(&mut layer);
        layer
            .cells
            .into_iter()
            .enumerate()
            .filter(|(_, v)| v.glyph != 0)
            .collect()
    });
    for &(index, cell) in saved {
        c.cells[index] = cell;
    }
}

fn poly(c: &mut Canvas, pts: &[(i32, i32)], light: u32, dark: u32, marks: &[u8]) {
    let minx = pts.iter().map(|v| v.0).min().unwrap_or(0).max(0);
    let maxx = pts.iter().map(|v| v.0).max().unwrap_or(0).min(239);
    let miny = pts.iter().map(|v| v.1).min().unwrap_or(0).max(0);
    let maxy = pts.iter().map(|v| v.1).max().unwrap_or(0).min(76);
    for y in miny..=maxy {
        for x in minx..=maxx {
            let mut inside = false;
            let mut j = pts.len() - 1;
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[j]);
                if (a.1 > y) != (b.1 > y)
                    && (x as f32)
                        < a.0 as f32 + (b.0 - a.0) as f32 * (y - a.1) as f32 / (b.1 - a.1) as f32
                {
                    inside = !inside;
                }
                j = i;
            }
            if inside {
                let grain = hash((x + 251 * y) as u32);
                let v = (0.25 + grain * 0.3 + (maxy - y) as f32 * 0.011).min(1.0);
                c.put(
                    x,
                    y,
                    marks[(grain * marks.len() as f32) as usize % marks.len()],
                    mix(dark, light, v),
                );
            }
        }
    }
}

fn creation(c: &mut Canvas, p: f32) {
    static BASE: OnceLock<Snapshot> = OnceLock::new();
    restore(c, &BASE, |c| {
        c.clear(0x151311);
        // Warm plaster. The texture is fixed so the fresco never flickers.
        for y in 8..68 {
            for x in 8..232 {
                let n = hash((x + y * 251) as u32);
                if n > 0.2 {
                    c.put(
                        x,
                        y,
                        if n > 0.9 { b':' } else { b'.' },
                        mix(0x302820, 0x715744, n * 0.6),
                    );
                }
            }
        }
        // The broad forearms taper into separate knuckles and fingers.
        let left = [
            (8, 59),
            (40, 53),
            (69, 40),
            (82, 38),
            (92, 40),
            (105, 36),
            (115, 35),
            (119, 36),
            (116, 38),
            (104, 39),
            (96, 42),
            (98, 44),
            (109, 43),
            (112, 44),
            (110, 46),
            (100, 48),
            (92, 48),
            (99, 51),
            (97, 53),
            (88, 51),
            (79, 48),
            (67, 49),
            (40, 63),
            (8, 68),
        ];
        let right = [
            (232, 16),
            (202, 20),
            (176, 25),
            (164, 28),
            (153, 28),
            (143, 31),
            (132, 34),
            (126, 36),
            (125, 38),
            (129, 39),
            (136, 37),
            (146, 35),
            (149, 35),
            (145, 40),
            (144, 44),
            (146, 46),
            (149, 45),
            (153, 39),
            (157, 41),
            (164, 41),
            (177, 36),
            (202, 32),
            (232, 29),
        ];
        poly(c, &left, 0xf4d1a0, 0x89584a, b".:+=ox");
        poly(c, &right, 0xffddb1, 0xa66d55, b".:+=ox");
        c.line(10, 60, 67, 43, b'/', 0xd9b181);
        c.line(15, 64, 62, 47, b'/', 0x9d7056);
        c.line(73, 42, 84, 41, b'-', 0xf0ca94);
        c.line(86, 43, 96, 44, b'~', 0x7a5147);
        c.line(96, 42, 113, 37, b'-', 0xf4cea2);
        c.line(146, 32, 165, 30, b'-', 0xffe1b1);
        c.line(170, 29, 222, 23, b'_', 0xf0c499);
        c.line(170, 33, 221, 27, b'_', 0x91634d);
        c.line(84, 41, 89, 44, b'/', 0x92654f);
        c.line(89, 43, 94, 43, b'_', 0x835844);
        c.line(100, 37, 105, 36, b'_', 0xb68b68);
        c.line(111, 35, 116, 35, b'_', 0xffdeb1);
        c.line(146, 34, 151, 32, b'/', 0xc4976f);
        c.line(150, 36, 153, 38, b'/', 0x8c614b);
        c.line(157, 32, 162, 33, b'_', 0xd9ac84);
    });
    // A quiet pulse illuminates the almost-touching fingertips.
    let pulse = 0.5 + 0.5 * p.cos();
    for i in 0..42 {
        let a = hash(i * 17 + 4) * TAU;
        let r = 5.0 + hash(i * 23 + 7) * 21.0;
        let x = 122.0 + 1.7 * r * a.cos();
        let y = 37.0 + 0.58 * r * a.sin();
        let glow = (0.3 + pulse * 0.7) * (1.0 - r / 30.0);
        c.put(x as i32, y as i32, b'.', mix(0x514031, 0xe6c38b, glow));
    }
    c.put(122, 37, b'*', mix(0x876b46, 0xffedb7, pulse));
}

fn wave(c: &mut Canvas, p: f32) {
    static BASE: OnceLock<Snapshot> = OnceLock::new();
    restore(c, &BASE, |c| {
        c.clear(0x0e1a27);
        // Warm unprinted paper above a solid, asymmetrical breaking crest.
        for y in 8..69 {
            for x in 8..232 {
                let n = hash((x + y * 251) as u32);
                if n > 0.52 {
                    c.put(x, y, b'.', mix(0x3d4449, 0x8b8c7b, n * 0.5));
                }
            }
        }
        poly(
            c,
            &[(146, 59), (175, 36), (180, 31), (187, 41), (211, 59)],
            0x7f969f,
            0x34485e,
            b".:-=",
        );
        poly(
            c,
            &[
                (167, 43),
                (180, 31),
                (192, 46),
                (183, 42),
                (178, 46),
                (174, 42),
            ],
            0xe3dfc1,
            0xa9b3aa,
            b".:-",
        );
        // The open underside is cut by the contour, rather than a circular ring.
        let body = [
            (8, 69),
            (8, 45),
            (22, 36),
            (31, 23),
            (45, 15),
            (62, 11),
            (79, 12),
            (96, 17),
            (111, 26),
            (118, 35),
            (112, 34),
            (105, 28),
            (95, 26),
            (85, 29),
            (81, 37),
            (86, 44),
            (100, 49),
            (123, 54),
            (157, 59),
            (188, 56),
            (231, 50),
            (231, 69),
        ];
        poly(c, &body, 0x518da0, 0x12384f, b".:=+x");
        // Arc-shaped strokes describe the moving water's volume without
        // translating a high-contrast texture every frame.
        for k in 0..9 {
            let inset = k as f32 * 1.2;
            bezier(
                c,
                [
                    (8.0, 50.0 + inset),
                    (29.0, 35.0 + inset),
                    (32.0, 15.0 + inset),
                    (66.0, 16.0 + inset),
                ],
                if k % 3 == 0 { b'~' } else { b'-' },
                mix(0x20465e, 0x74a6ad, k as f32 / 11.0),
            );
            bezier(
                c,
                [
                    (66.0, 16.0 + inset),
                    (91.0, 14.0 + inset),
                    (102.0, 24.0 + inset * 0.7),
                    (110.0, 31.0 + inset * 0.2),
                ],
                b'~',
                mix(0x386c85, 0xc8d4bd, k as f32 / 11.0),
            );
        }
        for k in 0..6 {
            bezier(
                c,
                [
                    (8.0, 62.0 + k as f32 * 2.0),
                    (61.0, 49.0 + k as f32 * 2.0),
                    (140.0, 76.0 - k as f32 * 2.0),
                    (231.0, 53.0 + k as f32 * 2.0),
                ],
                b'~',
                if k % 2 == 0 { 0x628f9d } else { 0x29516d },
            );
        }
        // Foam fingers fold over the lip, with the final tip pointing down.
        for (x, y, len) in [
            (34, 23, 9),
            (42, 18, 10),
            (51, 15, 11),
            (61, 14, 10),
            (71, 15, 10),
            (81, 17, 9),
            (91, 21, 8),
            (101, 26, 7),
            (110, 31, 5),
        ] {
            bezier(
                c,
                [
                    (x as f32, y as f32),
                    ((x + 5) as f32, (y - 2) as f32),
                    ((x + len) as f32, (y + 2) as f32),
                    ((x + len - 1) as f32, (y + 6) as f32),
                ],
                b'*',
                0xdde2cd,
            );
            c.put(x + len - 2, y + 7, b'.', 0xacc8c0);
            c.put(x + len - 3, y + 8, b'.', 0x799eaa);
        }
        for i in 0..63 {
            let x = 45 + (hash(i * 31 + 7) * 84.0) as i32;
            let y = 14 + (hash(i * 17 + 5) * 27.0) as i32;
            if hash(i * 71) > 0.25 {
                c.put(x, y, b'.', 0x8fbbb9);
            }
        }
        for (cx, cy) in [(115, 62), (178, 65)] {
            c.line(cx - 19, cy, cx + 20, cy - 2, b'_', 0xd8bd8e);
            c.line(cx - 16, cy + 1, cx + 14, cy + 2, b'=', 0x9d7c53);
            for i in 0..8 {
                c.put(cx - 12 + i * 4, cy - 1, b'o', 0xc9af80);
            }
        }
    });
    // Only the scattered foam glints animate. No camera movement or moving noise.
    for i in 0..24 {
        let x = 49 + (hash(i * 31 + 7) * 75.0) as i32;
        let y = 14 + (hash(i * 17 + 5) * 23.0) as i32;
        let glow = 0.5 + 0.5 * (p + hash(i * 53) * TAU).sin();
        c.put(x, y, b'.', mix(0x829f9e, 0xdde3c9, 0.25 + glow * 0.35));
    }
}

fn bezier(c: &mut Canvas, points: [(f32, f32); 4], glyph: u8, ink: u32) {
    let mut last = points[0];
    for i in 1..=70 {
        let t = i as f32 / 70.0;
        let u = 1.0 - t;
        let x = u * u * u * points[0].0
            + 3.0 * u * u * t * points[1].0
            + 3.0 * u * t * t * points[2].0
            + t * t * t * points[3].0;
        let y = u * u * u * points[0].1
            + 3.0 * u * u * t * points[1].1
            + 3.0 * u * t * t * points[2].1
            + t * t * t * points[3].1;
        c.line(last.0 as i32, last.1 as i32, x as i32, y as i32, glyph, ink);
        last = (x, y);
    }
}

fn pearl(c: &mut Canvas, p: f32) {
    static BASE: OnceLock<Snapshot> = OnceLock::new();
    restore(c, &BASE, |c| {
        c.clear(0x070d12);
        // A narrow halo keeps the portrait separate from the almost black field.
        for y in 9..69 {
            for x in 32..211 {
                let r = ((x as f32 - 129.0) * 0.42).hypot((y as f32 - 41.0) * 0.9);
                let v = (1.0 - r / 52.0).max(0.0);
                if v > 0.05 {
                    c.put(x, y, b'.', mix(0x101b20, 0x344b42, v * 0.65));
                }
            }
        }
        poly(
            c,
            &[
                (51, 69),
                (65, 59),
                (93, 52),
                (117, 51),
                (147, 58),
                (165, 69),
            ],
            0x936d3e,
            0x423d2d,
            b".:=+ox",
        );
        poly(
            c,
            &[
                (84, 58),
                (108, 49),
                (134, 54),
                (145, 59),
                (124, 65),
                (107, 62),
            ],
            0xdad1ae,
            0x84765a,
            b".:-=",
        );
        poly(
            c,
            &[(105, 44), (106, 57), (125, 60), (138, 51), (134, 43)],
            0xd3a36b,
            0x7f4d35,
            b".:=o",
        );
        // Face shaded as a continuous volume instead of flat polygons.
        for y in 20..54 {
            for x in 91..150 {
                let dx = (x as f32 - 121.0) / 26.0;
                let dy = (y as f32 - 37.0) / 18.0;
                let d = dx * dx + dy * dy;
                if d < 1.0 && !(x > 143 && y < 31) {
                    let light = ((1.0 - d).sqrt() * 0.65 - dx * 0.28 + 0.2).clamp(0.0, 1.0);
                    let n = hash((x + y * 251) as u32);
                    c.put(
                        x,
                        y,
                        b".:=+ox"[(light * 4.99) as usize],
                        mix(0x514238, 0xe7c7a7, light * 0.88 + n * 0.06),
                    );
                }
            }
        }
        poly(
            c,
            &[
                (90, 34),
                (84, 26),
                (88, 17),
                (102, 10),
                (127, 9),
                (145, 16),
                (153, 24),
                (138, 23),
                (119, 19),
                (105, 22),
                (97, 31),
            ],
            0x6893ad,
            0x1c364d,
            b".:+ox#",
        );
        poly(
            c,
            &[
                (121, 10),
                (142, 12),
                (158, 21),
                (157, 38),
                (171, 51),
                (164, 60),
                (151, 55),
                (147, 40),
                (149, 24),
                (134, 17),
            ],
            0xd8b167,
            0x775b2d,
            b".:=+x",
        );
        c.line(90, 26, 104, 18, b'/', 0x8fb9c4);
        c.line(96, 24, 121, 15, b'/', 0x457a98);
        c.line(153, 26, 154, 47, b'|', 0xf1cd85);
        c.line(157, 34, 161, 53, b'|', 0x8b662e);
        c.line(122, 30, 136, 31, b'_', 0x6a503b);
        c.ellipse(132.0, 33.0, 5.0, 1.3, b'=', 0xe8d8a6);
        c.ellipse(134.0, 33.0, 1.8, 1.3, b'@', 0x243b36);
        c.put(134, 32, b'.', 0xf6f0d2);
        c.line(140, 32, 143, 40, b'/', 0xeec992);
        c.line(140, 41, 145, 41, b'-', 0x81563d);
        c.line(132, 45, 143, 45, b'~', 0x8e4536);
        c.line(134, 46, 141, 46, b'_', 0xd79a78);
        c.ellipse(113.0, 49.0, 3.4, 3.0, b'o', 0x6f6a51);
    });
    // The pearl's highlight travels a fraction of a cell over a twelve-second cycle.
    for y in 45..54 {
        for x in 106..120 {
            let dx = (x as f32 - 112.5) / 6.0;
            let dy = (y as f32 - 49.0) / 4.0;
            let d = dx * dx + dy * dy;
            if d < 1.0 {
                let spec = (1.0
                    - ((dx + 0.35 - 0.15 * p.sin()).powi(2) + (dy + 0.3).powi(2)) * 2.0)
                    .max(0.0);
                c.put(
                    x,
                    y,
                    shade(0.35 + 0.6 * spec),
                    mix(0x787d71, 0xfff6d9, 0.2 + spec * 0.8),
                );
            }
        }
    }
}

fn scream(c: &mut Canvas, p: f32) {
    static PAINTING: OnceLock<Snapshot> = OnceLock::new();
    restore(c, &PAINTING, |c| {
        c.clear(0x171823);
        struct RibbonSample {
            x: i32,
            y: i32,
            angle: f32,
            glyph: u8,
            colors: [u32; 8],
        }
        static RIBBONS: OnceLock<Vec<RibbonSample>> = OnceLock::new();
        let ribbons = RIBBONS.get_or_init(|| {
            let palette = [
                0x733447, 0xb54940, 0xe57542, 0xf9af69, 0x943d42, 0x382e50, 0x333d5c, 0x455d6b,
            ];
            let mut samples = Vec::new();
            for y in 8..69 {
                for x in 8..232 {
                    let grain = hash((x + y * 251) as u32);
                    let mut colors = [0u32; 8];
                    for (i, ink) in palette.iter().enumerate() {
                        colors[i] = mix(*ink, 0xe6b17b, grain * 0.12);
                    }
                    samples.push(RibbonSample {
                        x,
                        y,
                        angle: x as f32 * 0.024 + y as f32 * 0.05,
                        glyph: if grain > 0.22 { b'~' } else { b'-' },
                        colors,
                    });
                }
            }
            samples
        });
        let drift = 0.0;
        for v in ribbons {
            let ribbon = v.y as f32 + 7.5 * (v.angle + drift).sin();
            let band = ((ribbon + 20.0) / 5.6) as usize % 8;
            c.put(v.x, v.y, v.glyph, v.colors[band]);
        }
        static FJORD: OnceLock<Vec<(usize, Cell)>> = OnceLock::new();
        overlay(c, &FJORD, |c| {
            // A blue-black fjord follows the same distant perspective as the bridge.
            poly(
                c,
                &[(233, 37), (169, 40), (137, 48), (124, 69), (233, 69)],
                0x425563,
                0x202f44,
                b"~-=:",
            );
        });
        for j in 0..6 {
            for x in 140..232 {
                let y = 45 + j * 4 + (3.0 * (x as f32 * 0.043 + j as f32 + 0.0).sin()) as i32;
                c.put(x, y, b'~', 0x708b8c);
            }
        }
        static FOREGROUND: OnceLock<Vec<(usize, Cell)>> = OnceLock::new();
        overlay(c, &FOREGROUND, |c| {
            poly(
                c,
                &[(8, 43), (181, 39), (127, 69), (8, 69)],
                0x7c594a,
                0x3e3032,
                b"/=:",
            );
            for j in 0..6 {
                c.line(9, 43 + j * 6, 183, 39 + j / 2, b'/', 0xa78465);
            }
            c.line(9, 47, 185, 39, b'=', 0xd8a079);
            c.line(9, 56, 172, 42, b'=', 0xc18b65);
            for i in 0..10 {
                let x = 13 + i * 17;
                let y = 47 - (i as f32 * 0.8) as i32;
                c.line(x, y, x, y + 13 - i, b'|', 0x322e31);
            }
            for (x, y) in [(170, 39), (185, 38)] {
                c.ellipse(x as f32, y as f32, 2.7, 2.3, b'o', 0x25272b);
                c.line(x, y + 2, x - 2, y + 9, b'#', 0x2d2c32);
            }
            poly(
                c,
                &[(72, 69), (77, 59), (91, 53), (104, 54), (113, 69)],
                0x4a3d48,
                0x211e2b,
                b".:#@",
            );
            poly(
                c,
                &[
                    (84, 61),
                    (77, 50),
                    (79, 41),
                    (85, 37),
                    (89, 39),
                    (86, 47),
                    (91, 56),
                ],
                0xd6b084,
                0x9c7157,
                b".:+=",
            );
            poly(
                c,
                &[
                    (103, 61),
                    (111, 50),
                    (107, 41),
                    (103, 37),
                    (99, 40),
                    (102, 47),
                    (98, 55),
                ],
                0xd6b084,
                0x9c7157,
                b".:+=",
            );
            c.ellipse(94.0, 42.0, 13.0, 14.0, b'o', 0xc9ad83);
            c.ellipse(94.0, 43.0, 10.0, 12.0, b':', 0xe6c999);
            c.ellipse(88.0, 38.5, 3.2, 2.0, b'@', 0x4b3b39);
            c.ellipse(99.0, 38.5, 3.2, 2.0, b'@', 0x4b3b39);
            c.line(94, 39, 92, 45, b'|', 0x8c7159);
        });
    });
    let open = 5.0;
    c.ellipse(
        94.0,
        49.0,
        4.7,
        open,
        b'@',
        mix(0x4b3434, 0x63483e, 0.20 + 0.08 * p.sin()),
    );
    c.line(82, 40, 82, 47, b'|', 0xf0c995);
    c.line(106, 41, 106, 47, b'|', 0xf0c995);
}

const NIGHT_STARS: [(i32, i32, f32); 7] = [
    (48, 14, 4.0),
    (78, 19, 3.2),
    (116, 10, 3.0),
    (149, 16, 4.3),
    (185, 29, 3.6),
    (72, 40, 3.2),
    (157, 41, 2.6),
];

#[cfg(test)]
mod starry_tests {
    use super::*;

    #[test]
    fn loop_animates_only_seven_star_centres() {
        let mut canvas = Canvas::new();
        starry(&mut canvas, 0.0);
        let first = canvas.cells.clone();
        let mut changed = std::collections::BTreeSet::new();
        for sample in 1..360 {
            starry(&mut canvas, sample as f32 * TAU / 360.0);
            for (i, (before, after)) in first.iter().zip(&canvas.cells).enumerate() {
                assert_eq!(before.glyph, after.glyph);
                if before != after {
                    changed.insert(i);
                }
            }
        }
        assert_eq!(changed.len(), NIGHT_STARS.len());
        for (before, after) in first.iter().zip(&canvas.cells) {
            for shift in [0, 8, 16] {
                let a = ((before.ink >> shift) & 255) as i32;
                let b = ((after.ink >> shift) & 255) as i32;
                assert!((a - b).abs() <= 1, "colour jump across loop seam");
            }
        }
    }
}

fn starry(c: &mut Canvas, phase: f32) {
    static BASE: OnceLock<Snapshot> = OnceLock::new();
    restore(c, &BASE, |c| {
        let navy = 0x080f22;
        c.clear(navy);
        for y in 4..58 {
            for x in 2..238 {
                let grain = hash((x + 241 * y) as u32);
                if grain < 0.25 {
                    continue;
                }
                let brush = (y as f32 * 0.41 + (x as f32 * 0.06).sin()).sin();
                let blue = 0.18 + 0.18 * grain + 0.12 * brush + y as f32 * 0.005;
                c.put(
                    x,
                    y,
                    if grain > 0.75 { b':' } else { b'.' },
                    mix(0x132545, 0x38689a, blue),
                );
            }
        }

        // Close brush strokes build two spirals with opposite winding.
        for (cx, cy, scale, direction) in [(103.0, 29.0, 1.0, 1.0), (171.0, 33.0, 0.69, -1.0)] {
            for stripe in 0..11 {
                for step in 0..335 {
                    let u = step as f32 / 334.0;
                    let a = direction * (u * 8.9 + 0.74) + stripe as f32 * 0.022;
                    let radius = scale * (1.8 + u * 32.0 + stripe as f32 * 1.05);
                    let x = (cx + 1.66 * radius * a.cos()).round() as i32;
                    let y = (cy + 0.50 * radius * a.sin() + 0.08 * (x as f32 - cx)).round() as i32;
                    if !(3..237).contains(&x) || !(3..51).contains(&y) {
                        continue;
                    }
                    let grain = hash((x + 241 * y + 391 * stripe) as u32);
                    let fade = (u * 8.0).min(1.0) * ((1.0 - u) * 5.0).min(1.0);
                    let color = mix(
                        0x1c355c,
                        if stripe % 3 == 0 { 0x9db9ae } else { 0x5493b8 },
                        fade * (0.48 + grain * 0.45),
                    );
                    let mark = if grain > 0.72 {
                        b'+'
                    } else if a.cos().abs() > 0.67 {
                        b'~'
                    } else {
                        b':'
                    };
                    if grain > 0.17 {
                        c.put(x, y, mark, color);
                    }
                }
            }
        }

        // Each halo stays the same shape. Only the centre ink changes during playback.
        for (x, y, radius) in NIGHT_STARS {
            for yy in (y - 6)..=(y + 6) {
                for xx in (x - 11)..=(x + 11) {
                    let d = ((xx - x) as f32 * 0.58).hypot((yy - y) as f32);
                    let strength = (1.0 - d / (radius + 1.7)).max(0.0);
                    if strength > 0.12 {
                        c.put(
                            xx,
                            yy,
                            if d < 2.0 { b'*' } else { b':' },
                            mix(0x274a64, 0xe4b96e, strength * 0.93),
                        );
                    }
                }
            }
        }
        // The crescent occupies its own patch of sky. The cutout leaves the sky below visible.
        for y in 6..25 {
            for x in 192..229 {
                let dx = (x as f32 - 209.0) * 0.58;
                let dy = y as f32 - 15.0;
                let outer = dx.hypot(dy);
                let inner = (dx - 3.8).hypot(dy + 2.6);
                if outer < 8.25 && inner > 7.3 {
                    let edge = ((8.25 - outer).min(inner - 7.3) / 2.6).min(1.0);
                    c.put(
                        x,
                        y,
                        if edge > 0.45 { b'#' } else { b'*' },
                        mix(0xb8874d, 0xffdaa0, edge),
                    );
                }
            }
        }

        for x in 0..240 {
            let ridge = 52.0 + 4.0 * (x as f32 * 0.031).sin() + 1.8 * (x as f32 * 0.096).sin();
            let near = 62.0 + 3.3 * (x as f32 * 0.045 + 1.1).sin();
            for y in ridge as i32..77 {
                let r = hash((x + y * 241) as u32);
                let ink = if y < near as i32 {
                    mix(0x172b49, 0x344f69, r * 0.65)
                } else {
                    mix(0x111c31, 0x233c4a, r * 0.5)
                };
                c.put(x, y, if r > 0.61 { b'~' } else { b'.' }, ink);
            }
        }

        for i in 0..16 {
            let seed = (i * 73 + 4) as u32;
            let x = 52 + i * 11 + (hash(seed) * 6.0) as i32;
            let y = 60 + (hash(seed + 1) * 10.0) as i32;
            let w = 5 + (hash(seed + 2) * 7.0) as i32;
            let roof = y - 3 - (hash(seed + 3) * 2.0) as i32;
            c.rect(x, y, w, 4, b':', 0x475168);
            c.line(x - 1, y, x + w / 2, roof, b'/', 0x657486);
            c.line(x + w / 2, roof, x + w, y, b'\\', 0x525b71);
            c.put(x + w / 2, y + 1, b'+', 0xd8af6b);
        }

        c.rect(151, 55, 9, 11, b':', 0x5d6e81);
        poly(
            c,
            &[(149, 55), (155, 43), (162, 55)],
            0x8b9ca4,
            0x394b66,
            b"|/",
        );
        c.line(155, 45, 155, 42, b'|', 0xbabcb8);
        poly(
            c,
            &[
                (4, 76),
                (10, 64),
                (17, 53),
                (20, 41),
                (25, 35),
                (28, 19),
                (31, 11),
                (35, 28),
                (39, 39),
                (46, 43),
                (43, 52),
                (49, 61),
                (57, 76),
            ],
            0x3d6453,
            0x10212a,
            b"|:#",
        );
        poly(
            c,
            &[(27, 76), (33, 60), (31, 45), (38, 50), (44, 60), (48, 76)],
            0x2b4c49,
            0x12282e,
            b"|:/",
        );
    });
    for (i, (x, y, _)) in NIGHT_STARS.iter().enumerate() {
        let glow = 0.62 + 0.13 * (phase + i as f32 * 1.7).sin();
        c.put(*x, *y, b'@', mix(0xd19f61, 0xffe6ad, glow));
    }
}

fn c99(c: &mut Canvas, p: f32) {
    c.clear(0x060d16);
    let seconds = p / TAU * 12.0;
    let trace_alpha = (seconds / 0.65).min(1.0) * ((12.0 - seconds) / 0.8).min(1.0);
    let trace_color = |color| mix(0x060d16, color, trace_alpha);
    // A quiet technical field. The circuit paths converge on the letter.
    for y in 9..68 {
        for x in 7..233 {
            if x % 6 == 0 && y % 3 == 0 {
                c.put(x, y, b'.', 0x18313e);
            }
        }
    }
    for (i, y) in [18, 27, 38, 49, 59].iter().enumerate() {
        c.line(9, *y, 25, *y, b'-', 0x264c56);
        c.line(
            25,
            *y,
            35,
            *y + if i % 2 == 0 { 4 } else { -4 },
            b'/',
            0x264c56,
        );
        c.line(
            35,
            *y + if i % 2 == 0 { 4 } else { -4 },
            45,
            *y + if i % 2 == 0 { 4 } else { -4 },
            b'-',
            0x264c56,
        );
        let travel = ((p / TAU + i as f32 * 0.2).fract() * 20.0) as i32;
        c.put(10 + travel, *y, b'>', 0x69c7af);
    }
    // Thick rounded C, corrected for the glyphs' rectangular aspect ratio.
    for y in 15..61 {
        for x in 34..120 {
            let dx = (x as f32 - 76.0) * 0.55;
            let dy = y as f32 - 38.0;
            let r = dx.hypot(dy);
            let open = dx > 8.0 && dy.abs() < 10.0;
            if (13.0..23.0).contains(&r) && !open {
                let bevel = ((r - 13.0).min(23.0 - r) / 3.0).clamp(0.0, 1.0);
                let lighting =
                    (0.5 - dx * 0.013 - dy * 0.017 + 0.09 * (p + dy * 0.1).sin()).clamp(0.0, 1.0);
                let color = mix(
                    0x1c5964,
                    0xd2ffde,
                    (lighting * 0.65 + bevel * 0.35).clamp(0.0, 1.0),
                );
                c.put(
                    x,
                    y,
                    b".:=+*#%@"[(3.0 + lighting * 4.0).min(7.0) as usize],
                    color,
                );
            }
        }
    }
    // Sparse orbit around the monogram with a single moving packet.
    for i in 0..180 {
        let a = i as f32 * TAU / 180.0;
        if i % 3 != 0 {
            c.put(
                (76.0 + 54.0 * a.cos()) as i32,
                (38.0 + 29.0 * a.sin()) as i32,
                b'.',
                0x24434d,
            );
        }
    }
    c.put(
        (76.0 + 54.0 * p.cos()) as i32,
        (38.0 + 29.0 * p.sin()) as i32,
        b'@',
        0xffc26f,
    );
    // Framed source, with a second panel for the synchronized loop trace.
    c.line(140, 15, 224, 15, b'-', 0x3a6068);
    c.line(140, 17, 224, 17, b'-', 0x223e49);
    c.text(143, 16, "squares.c", 0xe9f3e7);
    c.text(207, 16, "C99", 0xffc26f);
    let code = [
        "#include <stdio.h>",
        "",
        "int main(void)",
        "{",
        "    for (int i = 0; i < 4; ++i) {",
        "        printf(\"%d\\n\", i * i);",
        "    }",
        "    return 0;",
        "}",
    ];
    for (i, s) in code.iter().enumerate() {
        c.text(
            145,
            21 + i as i32 * 3,
            s,
            if i == 0 {
                0x89a4be
            } else if i == 4 || i == 5 {
                0x9be4bd
            } else {
                0xc1d4d9
            },
        );
    }
    let step = ((seconds - 2.0) / 1.8).floor() as i32;
    let running = (0..4).contains(&step);
    if running {
        c.text(140, 33, ">", trace_color(0xffc26f));
        c.text(140, 36, ">", trace_color(0xffc26f));
    } else if seconds >= 9.2 {
        c.text(140, 42, ">", trace_color(0xffc26f));
    }
    c.line(140, 49, 224, 49, b'-', 0x3a6068);
    c.text(144, 52, "$ ./squares", 0x7b9da6);
    let outputs = ["0", "1", "4", "9"];
    let count = if seconds < 2.0 {
        0
    } else {
        (((seconds - 2.0) / 1.8).floor() as usize + 1).min(4)
    };
    for (i, s) in outputs.iter().take(count).enumerate() {
        c.text(146 + i as i32 * 8, 55, s, trace_color(0xb6f4cc));
    }
    c.text(144, 60, "i =", 0x7b9da6);
    c.text(
        148,
        60,
        if running {
            ["0", "1", "2", "3"][step as usize]
        } else if seconds >= 9.2 {
            "4"
        } else {
            "0"
        },
        trace_color(0xffc26f),
    );
    c.text(157, 60, "i * i =", 0x7b9da6);
    c.text(
        165,
        60,
        if running {
            outputs[step as usize]
        } else if seconds >= 9.2 {
            "done"
        } else {
            "--"
        },
        trace_color(0xd8e8d8),
    );
    c.line(140, 64, 224, 64, b'-', 0x223e49);
    c.line(9, 5, 31, 5, b'-', 0x57777a);
    c.line(9, 71, 231, 71, b'-', 0x26434b);
}
