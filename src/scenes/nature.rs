//! Eleven original Rust scenes. Every time-dependent motion closes after twelve seconds.
use crate::canvas::{hash, mix, shade, Canvas, Cell};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

pub fn draw(index: usize, c: &mut Canvas, t: f32) {
    let a = t.rem_euclid(12.0) * TAU / 12.0;
    match index {
        0 => rose(c, a),
        1 => rain(c, a),
        2 => abyss(c, a),
        3 => desert(c, a),
        4 => signal(c, a),
        5 => cabin(c, a),
        6 => vinyl(c, a),
        7 => pollinator(c, a),
        8 => lighthouse(c, a),
        9 => orchard(c, a),
        _ => koi(c, a),
    }
}

fn stars(c: &mut Canvas, a: f32, ink: u32, max_y: i32) {
    for i in 0..45_u32 {
        let x = (hash(i * 13 + 9) * 238.) as i32;
        let y = (hash(i * 37 + 4) * max_y as f32) as i32;
        let b = 0.58 + 0.12 * (a + i as f32).sin();
        c.put(
            x,
            y,
            if i % 19 == 0 { b'+' } else { b'.' },
            mix(0x132338, ink, b),
        );
    }
}

fn polygon(c: &mut Canvas, p: &[(i32, i32)], ch: u8, ink: u32) {
    let min_y = p.iter().map(|p| p.1).min().unwrap_or(0).max(0);
    let max_y = p.iter().map(|p| p.1).max().unwrap_or(0).min(76);
    for y in min_y..=max_y {
        let mut crossings = [0_i32; 32];
        let mut count = 0;
        for i in 0..p.len() {
            let (x0, y0) = p[i];
            let (x1, y1) = p[(i + 1) % p.len()];
            if (y0 > y) != (y1 > y) && count < crossings.len() {
                crossings[count] = x0 + (x1 - x0) * (y - y0) / (y1 - y0);
                count += 1;
            }
        }
        crossings[..count].sort_unstable();
        for pair in crossings[..count].as_chunks::<2>().0 {
            for x in pair[0].max(0)..=pair[1].min(239) {
                c.put(x, y, ch, ink);
            }
        }
    }
}
fn path(c: &mut Canvas, samples: usize, ch: u8, ink: u32, f: impl Fn(f32) -> (f32, f32)) {
    let mut last = f(0.);
    for i in 1..=samples {
        let next = f(i as f32 / samples as f32);
        c.line(
            last.0 as i32,
            last.1 as i32,
            next.0 as i32,
            next.1 as i32,
            ch,
            ink,
        );
        last = next;
    }
}

fn rose(c: &mut Canvas, a: f32) {
    // Keep the petal silhouettes still. Only five dim pollen grains move.
    static ROSE: OnceLock<Vec<Cell>> = OnceLock::new();
    let base = ROSE.get_or_init(|| {
        let mut c = Canvas::new();
        c.clear(0x0b1319);
        path(&mut c, 48, b'|', 0x91ad84, |s| {
            (132. + 7. * (s * PI).sin(), 39. + 38. * s)
        });
        polygon(
            &mut c,
            &[(132, 66), (104, 53), (76, 51), (96, 64), (132, 69)],
            b':',
            0x54765b,
        );
        c.line(80, 53, 132, 67, b'/', 0xa5b583);
        for i in 0..7 {
            c.line(90 + i * 5, 56 + i, 95 + i * 5, 59 + i, b'/', 0x77976b);
        }
        polygon(
            &mut c,
            &[(138, 70), (161, 55), (192, 51), (176, 65), (141, 73)],
            b':',
            0x668368,
        );
        c.line(143, 69, 187, 53, b'/', 0xb2bd8d);
        polygon(
            &mut c,
            &[(117, 52), (133, 64), (151, 51), (135, 55)],
            b'/',
            0x8d9e70,
        );
        for y in 5..62 {
            for x in 73..196 {
                let dx = (x as f32 - 134.) * 0.50;
                let dy = y as f32 - 31.;
                let r = dx.hypot(dy);
                let angle = dy.atan2(dx);
                let edge = 26.7 + 2.0 * (5. * angle).cos() + 0.8 * (9. * angle + 1.).sin();
                if r > edge {
                    continue;
                }
                let spiral = (angle * 5. + r * 0.51).sin();
                let roll = (spiral * 0.5 + 0.5).powi(2);
                let light = (0.30 + 0.59 * roll) * (0.8 + 0.20 * (-angle - 1.1).cos());
                let ink = if r < 6.5 {
                    mix(0x6e304d, 0xf7aeaa, light)
                } else if r < 17. {
                    mix(0xa24966, 0xffd4bb, light)
                } else {
                    mix(0xc16a7b, 0xffe3c7, light)
                };
                c.put(x, y, shade(0.37 + light * 0.59), ink);
                if spiral > 0.86 {
                    c.put(x, y, b'~', mix(ink, 0xffe6cb, 0.45));
                }
            }
        }
        c.cells
    });
    c.background = 0x0b1319;
    c.cells.copy_from_slice(base);
    for i in 0..5_u32 {
        let x = 134. + 79. * (hash(i + 13) * TAU + a).sin();
        let y = 35. + 29. * (hash(i + 54) * TAU + a).cos();
        c.put(x as i32, y as i32, b'.', 0x6c7165);
    }
}

fn rain(c: &mut Canvas, a: f32) {
    c.clear(0x080e20);
    let p = a / TAU;
    // Fixed window seeds make rain, trains and reflections move without flicker.
    for i in 0..26_u32 {
        let x = i as i32 * 10 - 4;
        let top = 15 + (hash(i + 3) * 24.) as i32;
        c.rect(x, top, 9, 58 - top, b'|', 0x182b43);
        for y in (top + 3..56).step_by(4) {
            for j in [2, 5] {
                if hash(i * 91 + y as u32 + j as u32) > 0.47 {
                    let ink = if i % 5 == 0 { 0x66cbd6 } else { 0xe6b17e };
                    c.put(x + j, y, b'=', ink);
                    c.put(x + j + 1, y, b'=', ink);
                }
            }
        }
        c.line(x, top, x + 8, top, b'_', 0x49617a);
        for y in 61..77 {
            if (x + y) % 3 == 0 {
                let dx = (3.0 * (a + y as f32 * 0.7 + i as f32).sin()) as i32;
                c.put(
                    x + 4 + dx,
                    y,
                    b'~',
                    mix(
                        0x13283e,
                        if i % 5 == 0 { 0x54a3c2 } else { 0xa36763 },
                        (77 - y) as f32 / 21.,
                    ),
                );
            }
        }
    }
    c.rect(173, 27, 24, 11, b'#', 0x182237);
    c.line(0, 57, 239, 57, b'=', 0x708493);
    c.line(0, 60, 239, 60, b'_', 0x344b65);
    let tx = (p * 340.) as i32 - 95;
    c.rect(tx, 49, 92, 7, b'=', 0x397688);
    c.line(tx, 48, tx + 89, 48, b'_', 0x93b9b5);
    for j in 0..12 {
        c.rect(tx + 4 + j * 7, 50, 4, 3, b'#', 0xffd19b);
    }
    c.line(tx, 55, tx + 91, 55, b'=', 0x8fb2b9);
    for i in 0..75_u32 {
        let y = ((hash(i * 29 + 1) + p * 2.).fract() * 82.) as i32 - 4;
        let x = (hash(i * 23 + 4) * 268.) as i32 - y / 4;
        c.line(x, y, x - 1, y + 2, b'/', 0x2d435b);
    }
    for i in 0..22_u32 {
        let x = (hash(i + 712) * 240.) as i32;
        let y = 63 + (hash(i + 29) * 13.) as i32;
        let r = 1. + 2. * (a + i as f32).sin().abs();
        c.line(x - r as i32, y, x + r as i32, y, b'_', 0x477a95);
    }
}

fn abyss(c: &mut Canvas, a: f32) {
    c.clear(0x030d1c);
    // Marine snow rises gently behind three translucent, independently breathing bells.
    for i in 0..55_u32 {
        let y = (hash(i * 9 + 5) * 77. - a / TAU * 77.).rem_euclid(77.);
        let x = hash(i * 17 + 8) * 240. + 2. * (a + i as f32).sin();
        c.put(
            x as i32,
            y as i32,
            if i % 23 == 0 { b'o' } else { b'.' },
            mix(0x163147, 0x5e94a1, hash(i) * 0.4),
        );
    }
    for k in 0..3 {
        let offset = k as f32 * 2.1;
        let cx = 56. + k as f32 * 64. + 4. * (a + offset).sin();
        let cy = 28. + if k == 1 { 10. } else { 0. } + 3. * (a + offset).cos();
        let width = 24. + 2. * (a + offset).sin();
        let hue = [0xeaa4d6, 0x84eadc, 0xafa8ff][k];
        for y in -14..=1 {
            for x in -28..29 {
                let nx = x as f32 / width;
                let ny = y as f32 / 13.;
                if nx * nx + ny * ny < 1. && y <= 0 {
                    let light = (1. - nx * nx - ny * ny).sqrt();
                    let ribs = (nx * PI * 5.).cos().abs();
                    let l = 0.19 + 0.5 * light + 0.23 * ribs;
                    c.put(
                        (cx + x as f32) as i32,
                        (cy + y as f32) as i32,
                        shade(l),
                        mix(0x15354c, hue, l),
                    );
                }
            }
        }
        path(c, 55, b'~', hue, |s| {
            (
                cx - width + 2. * width * s,
                cy + 1.3 * (s * PI * 9. + a).sin(),
            )
        });
        for j in -4..=4 {
            let xx = cx + j as f32 * width / 5.;
            path(c, 32, b':', mix(hue, 0x153c53, 0.28), |s| {
                (
                    xx + 4.0 * s * (a * 2. + offset + s * 7. + j as f32).sin(),
                    cy + 2. + s * (25. + (j as f32).cos() * 3.),
                )
            });
        }
        c.ellipse(cx, cy - 4., 5., 2., b'*', mix(hue, 0xffffff, 0.25));
    }
}

struct RippleSample {
    index: usize,
    base: f32,
    sine: f32,
    cosine: f32,
}
struct DesertCache {
    cells: Vec<Cell>,
    ripples: Vec<RippleSample>,
}
fn desert_cache() -> &'static DesertCache {
    static CACHE: OnceLock<DesertCache> = OnceLock::new();
    CACHE.get_or_init(|| {
        let mut c = Canvas::new();
        c.clear(0x16172b);
        c.ellipse(181., 21., 16., 9., b'.', 0xe8c6a3);
        c.ellipse(186., 18., 14., 8., b'.', 0x16172b);
        let mut ripples = Vec::with_capacity(9000);
        // The dune geometry, shading and spatial frequencies never change.
        for y in 31..77 {
            for x in 0..240 {
                let xf = x as f32;
                let ridges = [
                    43. + 8. * (xf * 0.018 + 0.4).sin(),
                    54. + 8. * (xf * 0.024 + 2.).sin(),
                    65. + 7. * (xf * 0.02 + 4.).sin(),
                ];
                let mut k = None;
                for (i, r) in ridges.iter().enumerate() {
                    if y as f32 >= *r {
                        k = Some(i);
                    }
                }
                if let Some(i) = k {
                    let d = y as f32 - ridges[i];
                    let l = (0.62 - d * 0.014).clamp(0.15, 0.75);
                    let cols = [
                        (0x61465c, 0xc5959c),
                        (0x86585d, 0xe8b28d),
                        (0x9e6c64, 0xffd2a6),
                    ];
                    let ch = if d < 1.2 {
                        b'_'
                    } else {
                        shade(0.27 + l * 0.66)
                    };
                    c.put(x, y, ch, mix(cols[i].0, cols[i].1, l));
                    if d >= 1.2 {
                        let base = xf * 0.36 + y as f32 * 0.91;
                        let (sine, cosine) = base.sin_cos();
                        ripples.push(RippleSample {
                            index: y as usize * 240 + x as usize,
                            base,
                            sine,
                            cosine,
                        });
                    }
                }
            }
        }
        DesertCache {
            cells: c.cells,
            ripples,
        }
    })
}
fn desert(c: &mut Canvas, a: f32) {
    let cache = desert_cache();
    c.background = 0x16172b;
    c.cells.copy_from_slice(&cache.cells);
    stars(c, a, 0x897689, 33);
    // Stars precede the moon in the original layering.
    c.ellipse(181., 21., 16., 9., b'.', 0xe8c6a3);
    c.ellipse(186., 18., 14., 8., b'.', 0x16172b);
    let shift = 0.11 * a.sin();
    let (sn, cs) = shift.sin_cos();
    for p in &cache.ripples {
        let estimate = p.sine * cs + p.cosine * sn;
        // A conservative guard retains the original decision at float boundaries.
        let bright = if (estimate - 0.86).abs() < 0.0001 {
            (p.base + shift).sin() > 0.86
        } else {
            estimate > 0.86
        };
        if bright {
            c.cells[p.index].glyph = b'~';
        }
    }
    // Folded paper birds travel along closed, floating trajectories.
    for i in 0..5 {
        let cx = 80. + i as f32 * 19. + 5. * (a + i as f32).sin();
        let cy = 22. + i as f32 * 1.8 + 2. * (a + i as f32).cos();
        let wing = 4. + 2. * (a * 2. + i as f32).sin();
        c.line(
            cx as i32 - 7,
            (cy - wing) as i32,
            cx as i32,
            cy as i32,
            b'\\',
            0xe9cbb8,
        );
        c.line(
            cx as i32,
            cy as i32,
            cx as i32 + 7,
            (cy - wing) as i32,
            b'/',
            0xb994a3,
        );
    }
    // A large folded crane gives the layered landscape one readable focal point.
    polygon(
        c,
        &[(104, 43), (74, 25), (114, 35), (129, 43)],
        b':',
        0xcd9e9b,
    );
    polygon(c, &[(106, 41), (91, 30), (117, 37)], b'/', 0xffd4b5);
    polygon(
        c,
        &[(120, 43), (159, 22), (147, 43), (132, 48)],
        b'#',
        0xe9b69f,
    );
    polygon(c, &[(129, 43), (154, 27), (140, 44)], b'/', 0xffdfbd);
    polygon(
        c,
        &[(105, 43), (132, 42), (143, 47), (126, 53), (110, 49)],
        b':',
        0xe8baac,
    );
    polygon(
        c,
        &[
            (130, 43),
            (139, 32),
            (143, 31),
            (145, 35),
            (140, 35),
            (138, 47),
        ],
        b'#',
        0xf6d2b8,
    );
    polygon(c, &[(142, 31), (153, 34), (143, 34)], b'-', 0xd4a39b);
    c.line(108, 44, 130, 47, b'/', 0x8b6575);
    c.line(130, 47, 153, 28, b'/', 0xa7797a);
    c.line(125, 53, 132, 48, b'/', 0xa7797a);
}

fn signal(c: &mut Canvas, a: f32) {
    c.clear(0x08191e);
    // Asymmetrical botanical arrangement, with one tall copper-and-jade bloom.
    let plants = [
        (58., 45., 9., 0xe9b482),
        (112., 27., 17., 0x82d7be),
        (169., 43., 12., 0xa3c8dc),
        (191., 59., 6., 0xe1b89c),
    ];
    c.line(26, 72, 221, 72, b'_', 0x4e7168);
    c.line(30, 74, 217, 74, b'-', 0x274a48);
    for (k, &(cx, cy, r, hue)) in plants.iter().enumerate() {
        path(c, 30, b'|', 0x86a490, |s| {
            (cx + 5. * (s * PI).sin(), 72. - (72. - cy) * s)
        });
        for (dy, side) in [(17., -1.), (28., 1.)] {
            let y = (cy + dy).min(65.);
            polygon(
                c,
                &[
                    (cx as i32, y as i32),
                    ((cx + side * 17.) as i32, (y - 8.) as i32),
                    ((cx + side * 13.) as i32, (y - 1.) as i32),
                ],
                b':',
                0x456f61,
            );
            c.line(
                cx as i32,
                y as i32,
                (cx + side * 16.) as i32,
                (y - 7.) as i32,
                b'/',
                0xa0b18c,
            );
        }
        for j in 0..8 {
            let z = j as f32 * TAU / 8.;
            c.ellipse(
                cx + r * 0.62 * z.cos(),
                cy + r * 0.34 * z.sin(),
                r * 0.42,
                r * 0.22,
                b':',
                mix(0x376c64, hue, 0.72),
            );
            c.ellipse(
                cx + r * 0.75 * z.cos(),
                cy + r * 0.4 * z.sin(),
                r * 0.19,
                r * 0.08,
                b'-',
                mix(hue, 0xffdfb3, 0.32),
            );
        }
        c.ellipse(cx, cy, r * 0.30, r * 0.16, b'#', 0xc5b77e);
        c.ellipse(cx, cy, r * 0.16, r * 0.09, b'@', 0xf1e0b5);
        // Only one dim signal travels around each fixed halo.
        let radius = r * 1.6;
        for j in 0..72 {
            let z = j as f32 * TAU / 72.;
            if j % 3 == 0 {
                c.put(
                    (cx + radius * z.cos()) as i32,
                    (cy + radius * 0.53 * z.sin()) as i32,
                    b'.',
                    0x325653,
                );
            }
        }
        let z = a + k as f32 * 1.7;
        c.put(
            (cx + radius * z.cos()) as i32,
            (cy + radius * 0.53 * z.sin()) as i32,
            b'o',
            0x9abf9d,
        );
    }
}

fn cabin(c: &mut Canvas, a: f32) {
    c.clear(0x0c1729);
    stars(c, a, 0x7a93ac, 36);
    c.ellipse(186., 16., 8., 4.5, b'.', 0xb6c7d3);
    // Layered fir trees provide depth before the shelter and its warm window.
    for i in 0..19_u32 {
        let x = (hash(i + 41) * 260.) as i32 - 10;
        let y = 27 + (hash(i + 30) * 12.) as i32;
        let h = 18 + (hash(i + 17) * 18.) as i32;
        let color = if i % 2 == 0 { 0x263f54 } else { 0x1b3046 };
        for j in 0..3 {
            let top = y + j * h / 5;
            let span = 9 + j * 4;
            polygon(
                c,
                &[
                    (x, top),
                    (x - span, top + h * 2 / 3),
                    (x + span, top + h * 2 / 3),
                ],
                b'/',
                color,
            );
            c.line(x, top, x - span, top + h * 2 / 3, b'/', 0x557385);
        }
    }
    for y in 57..77 {
        for x in 0..240 {
            c.put(
                x,
                y,
                if (x + 3 * y) % 13 == 0 { b'~' } else { b'.' },
                mix(0x344b61, 0x7891a3, (y - 55) as f32 / 50.),
            );
        }
    }
    c.rect(83, 43, 69, 22, b'=', 0x735552);
    c.rect(88, 46, 57, 17, b'=', 0x4c4145);
    polygon(c, &[(74, 44), (116, 26), (163, 44)], b'/', 0x728395);
    polygon(
        c,
        &[
            (78, 42),
            (116, 27),
            (158, 42),
            (144, 39),
            (118, 31),
            (94, 41),
        ],
        b'_',
        0xb8c7cf,
    );
    c.line(77, 44, 162, 44, b'_', 0xced3d2);
    c.rect(136, 27, 7, 12, b'#', 0x594d51);
    c.rect(100, 48, 24, 10, b'#', 0xb56b3c);
    let glow = 0.86 + 0.035 * a.sin();
    c.rect(102, 49, 20, 8, b'@', mix(0xa65332, 0xffd996, glow));
    c.line(112, 49, 112, 56, b'|', 0x704b3d);
    c.line(102, 53, 121, 53, b'-', 0x704b3d);
    c.rect(130, 49, 11, 15, b'|', 0x332d36);
    c.put(138, 57, b'o', 0xb0a184);
    for i in 0..20 {
        let s = i as f32 / 20.;
        let x = 139. + s * 10. + 4. * (a + s * 4.).sin();
        c.ellipse(
            x,
            26. - s * 20.,
            2. + s * 4.,
            1.,
            b'.',
            mix(0x728494, 0x172337, s),
        );
    }
    for i in 0..65_u32 {
        let p = a / TAU;
        let y = (hash(i * 23 + 1) * 82. + p * 82.).rem_euclid(82.) - 3.;
        let x = hash(i * 7 + 5) * 240. + 3. * (a + i as f32).sin();
        c.put(
            x as i32,
            y as i32,
            if i % 11 == 0 { b'*' } else { b'.' },
            if i % 3 == 0 { 0xb3c6d0 } else { 0x748da1 },
        );
    }
}

fn vinyl(c: &mut Canvas, a: f32) {
    c.clear(0x13131c);
    c.rect(39, 17, 164, 48, b'.', 0x342c35);
    c.rect(44, 20, 154, 42, b':', 0x584249);
    c.rect(48, 22, 146, 38, b'.', 0x302b34);
    let cx = 109.;
    let cy = 40.;
    for y in 20..62 {
        for x in 55..166 {
            let dx = (x as f32 - cx) * 0.53;
            let dy = y as f32 - cy;
            let r = dx.hypot(dy);
            let z = dy.atan2(dx);
            if r < 20. {
                let sheen = (z - a).cos().max(0.).powi(8) * 0.34;
                let grooves = (r * 5.).cos().max(0.) * 0.15;
                let col = mix(0x151925, 0xa1a2ad, sheen + grooves);
                c.put(x, y, if grooves > 0.1 { b':' } else { b'.' }, col);
                if r < 6.8 {
                    c.put(
                        x,
                        y,
                        shade(0.45 + 0.3 * (z - a * 2.).sin()),
                        mix(0x86485f, 0xf1bb91, (0.5 + 0.5 * (z - a * 2.).cos()) * 0.7),
                    );
                }
                if r < 1.2 {
                    c.put(x, y, b'@', 0xe5d9c5);
                }
            }
        }
    }
    c.ellipse(173., 27., 6., 3., b'@', 0xa3a2a9);
    c.line(173, 27, 166, 44, b'/', 0xd3c9c1);
    c.line(174, 27, 167, 44, b'/', 0x8c8790);
    c.line(166, 44, 146, 50, b'_', 0xd3c9c1);
    c.rect(139, 48, 10, 3, b'#', 0xe4c0aa);
    c.rect(172, 52, 12, 4, b'=', 0x9c7777);
    c.put(180, 54, b'o', 0xf2b173);
    // A continuous equalizer gives the music a visible pulse without random flicker.
    for j in 0..24 {
        let h = 2.
            + 5. * (0.5 + 0.5 * (a * 2. + j as f32 * 0.6).sin())
                * (0.5 + 0.5 * (a * 3. - j as f32 * 0.41).cos());
        for y in 0..h as i32 {
            c.put(
                61 + j * 5,
                72 - y,
                b'=',
                mix(0x64515c, 0xf2bc91, y as f32 / 8.),
            );
        }
    }
}

fn pollinator(c: &mut Canvas, a: f32) {
    c.clear(0x101b20);
    for y in (15..71).step_by(6) {
        for x in (3..239).step_by(9) {
            c.put(x, y, b'+', 0x203c40);
        }
    }
    // Botanical specimen on the left, microscope silhouettes on the right.
    for k in 0..4 {
        let cx = 39. + k as f32 * 22.;
        let cy = 40. + 8. * (k as f32 * 2.).sin();
        path(c, 35, b'|', 0x6f967a, |s| {
            (cx + 2. * (a + k as f32).sin() * s * s, 71. - (71. - cy) * s)
        });
        for j in 0..6 {
            let z = j as f32 * TAU / 6.;
            c.ellipse(
                cx + 7. * z.cos(),
                cy + 3.5 * z.sin(),
                4.5,
                2.6,
                b':',
                if k % 2 == 0 { 0xdfb49b } else { 0xafa6cf },
            );
        }
        c.ellipse(cx, cy, 3.5, 2., b'#', 0xddbd65);
        c.line(cx as i32, 60, cx as i32 + 9, 56, b'/', 0x8baf87);
    }
    let bx = 102. + 30. * a.cos();
    let by = 27. + 7. * (a * 2.).sin();
    let wing = 3. + 1.3 * (a * 12.).sin();
    c.ellipse(bx - 2., by - wing, 5., 2., b':', 0xa8d9da);
    c.ellipse(bx + 3., by - wing, 5., 2., b':', 0xc2e7df);
    c.ellipse(bx, by, 7., 3., b'#', 0xe5c16b);
    c.line(
        bx as i32 - 2,
        by as i32 - 2,
        bx as i32 - 2,
        by as i32 + 2,
        b'|',
        0x4c4234,
    );
    c.line(
        bx as i32 + 2,
        by as i32 - 2,
        bx as i32 + 2,
        by as i32 + 2,
        b'|',
        0x4c4234,
    );
    c.ellipse(bx + 7., by, 2., 1.7, b'@', 0x443e34);
    c.rect(159, 67, 62, 4, b'=', 0x667d7b);
    c.rect(178, 55, 12, 12, b'#', 0x415859);
    path(c, 45, b'#', 0x789a98, |s| {
        let z = -1.3 + s * 2.4;
        (183. + 27. * z.cos(), 43. + 17. * z.sin())
    });
    c.line(193, 29, 177, 46, b'/', 0xa1b9b1);
    c.line(191, 28, 176, 44, b'/', 0x547777);
    c.rect(169, 46, 21, 2, b'=', 0xc0c6b1);
    c.ellipse(187., 60., 5., 2., b'O', 0xb4c8b5);
}

struct BeamSample {
    index: usize,
    angle: f32,
    sine: f32,
    cosine: f32,
    falloff: f32,
}
struct SeaSample {
    index: usize,
    base: f32,
    sine: f32,
    cosine: f32,
    height: f32,
}
struct LighthouseCache {
    beam: Vec<BeamSample>,
    sea: Vec<SeaSample>,
    overlay: Vec<(usize, Cell)>,
}
fn lighthouse_cache() -> &'static LighthouseCache {
    static CACHE: OnceLock<LighthouseCache> = OnceLock::new();
    CACHE.get_or_init(|| {
        let mut beam = Vec::with_capacity(6000);
        for y in 15..49 {
            for x in 0..172 {
                let dx = x as f32 - 172.;
                let dy = (y as f32 - 29.) * 2.;
                let angle = dy.atan2(dx);
                let (sine, cosine) = angle.sin_cos();
                beam.push(BeamSample {
                    index: y * 240 + x,
                    angle,
                    sine,
                    cosine,
                    falloff: 1. - dx.abs() / 210.,
                });
            }
        }
        let mut sea = Vec::with_capacity(28 * 240);
        for y in 49..77 {
            for x in 0..240 {
                let base = x as f32 * 0.12 + y as f32 * 0.6;
                let (sine, cosine) = base.sin_cos();
                sea.push(SeaSample {
                    index: y * 240 + x,
                    base,
                    sine,
                    cosine,
                    height: (y - 43) as f32,
                });
            }
        }
        let mut layer = Canvas::new();
        let c = &mut layer;
        polygon(
            c,
            &[
                (138, 68),
                (152, 55),
                (170, 54),
                (183, 58),
                (206, 63),
                (239, 68),
                (239, 76),
                (126, 76),
            ],
            b'#',
            0x253541,
        );
        polygon(
            c,
            &[(157, 57), (163, 31), (181, 31), (188, 59)],
            b'#',
            0xb1afa1,
        );
        polygon(
            c,
            &[(173, 32), (181, 31), (188, 59), (176, 59)],
            b'|',
            0x657887,
        );
        c.rect(160, 30, 24, 2, b'=', 0x334b58);
        c.rect(161, 24, 22, 6, b'|', 0x678a92);
        c.rect(165, 25, 14, 4, b'@', 0xffe3a1);
        c.line(172, 24, 172, 29, b'|', 0x526273);
        polygon(c, &[(156, 24), (172, 18), (188, 24)], b'^', 0x9c665c);
        c.rect(168, 49, 6, 10, b'|', 0x354956);
        let overlay = layer
            .cells
            .into_iter()
            .enumerate()
            .filter(|(_, cell)| cell.glyph != 0)
            .collect();
        LighthouseCache { beam, sea, overlay }
    })
}
fn lighthouse(c: &mut Canvas, a: f32) {
    c.clear(0x0b1825);
    let cache = lighthouse_cache();
    let beam_x = 100. + 100. * a.sin();
    let target = (-5_f32).atan2(beam_x - 172.);
    let (sn, cs) = target.sin_cos();
    for p in &cache.beam {
        let estimate = (p.sine * cs - p.cosine * sn).abs();
        if estimate < 0.2001 {
            let d = (p.angle - target).sin().abs();
            if d < 0.2 {
                let l = (1. - d / 0.2) * p.falloff;
                c.cells[p.index] = Cell {
                    bg: 0,
                    glyph: shade(0.15 + l * 0.35),
                    ink: mix(0x1a2d3c, 0xc2bfa4, l * 0.6),
                };
            }
        }
    }
    let phase = a * 2.;
    let (sn, cs) = phase.sin_cos();
    for p in &cache.sea {
        if p.sine * cs + p.cosine * sn > 0.3999 {
            // Keep the original sine for all visible colors.
            let s = (p.base + phase).sin();
            if s > 0.4 {
                c.cells[p.index] = Cell {
                    bg: 0,
                    glyph: if s > 0.9 { b'~' } else { b'-' },
                    ink: mix(0x18374b, 0x6e919a, (s * 0.5 + 0.5) * p.height / 40.),
                };
            }
        }
    }
    for &(index, cell) in &cache.overlay {
        c.cells[index] = cell;
    }
    // Drifting fog stays translucent through sparse glyphs.
    for y in [43, 46, 50, 61] {
        for x in 0..240 {
            let v = (x as f32 * 0.04 + a + y as f32).sin();
            if v > 0.35 && x % 3 == 0 {
                c.put(x, y, b'~', 0x647d89);
            }
        }
    }
}

fn gear(c: &mut Canvas, cx: f32, cy: f32, r: f32, a: f32, ink: u32) {
    for j in 0..110 {
        let z = j as f32 * TAU / 110.;
        let edge = r + if (z * 8.).sin() > 0.15 { 1.4 } else { 0. };
        c.put(
            (cx + edge * 1.8 * z.cos()) as i32,
            (cy + edge * z.sin()) as i32,
            b'#',
            ink,
        );
    }
    for k in 0..5 {
        let z = a + k as f32 * TAU / 5.;
        c.line(
            cx as i32,
            cy as i32,
            (cx + r * 1.6 * z.cos()) as i32,
            (cy + r * 0.9 * z.sin()) as i32,
            b'+',
            mix(ink, 0x2b2432, 0.35),
        );
    }
    c.ellipse(cx, cy, 2.5, 1.5, b'@', mix(ink, 0xf3dfb6, 0.5));
}
fn orchard(c: &mut Canvas, a: f32) {
    c.clear(0x15151d);
    for i in 0..100_u32 {
        c.put(
            (hash(i * 9 + 1) * 240.) as i32,
            (hash(i * 7 + 2) * 77.) as i32,
            b'.',
            0x3b343b,
        );
    }
    c.line(8, 71, 232, 71, b'_', 0x78644c);
    polygon(
        c,
        &[(112, 70), (115, 34), (111, 24), (120, 27), (128, 70)],
        b'|',
        0x857052,
    );
    c.line(119, 43, 71, 29, b'/', 0xae9062);
    c.line(119, 44, 166, 23, b'/', 0xae9062);
    c.line(96, 35, 75, 18, b'/', 0x756349);
    c.line(142, 33, 151, 16, b'/', 0x756349);
    c.line(112, 32, 97, 17, b'/', 0x8c7752);
    c.line(127, 38, 186, 36, b'_', 0x8c7752);
    for (i, (x, y, r)) in [
        (66., 30., 8.),
        (91., 19., 6.),
        (151., 20., 9.),
        (185., 38., 7.),
        (122., 46., 7.),
    ]
    .iter()
    .enumerate()
    {
        let rot = if i % 2 == 0 { a } else { -a };
        gear(
            c,
            *x,
            *y,
            *r,
            rot,
            if i % 2 == 0 { 0xc59c64 } else { 0x8e9e91 },
        );
    }
    for i in 0..8 {
        let z = i as f32 * 2.39;
        let x = 122. + 81. * z.cos();
        let y = 37. + 25. * z.sin();
        c.ellipse(
            x,
            y,
            5.,
            2.3,
            b':',
            if i % 2 == 0 { 0x6f856b } else { 0x9d7e57 },
        );
        c.line(
            x as i32 - 4,
            y as i32,
            x as i32 + 4,
            y as i32,
            b'-',
            0xbea477,
        );
    }
}

struct KoiWave {
    b0: f32,
    b1: f32,
    s0: f32,
    c0: f32,
    s1: f32,
    c1: f32,
}
struct KoiCache {
    waves: Vec<KoiWave>,
    pads: Vec<(usize, Cell)>,
}
fn koi_cache() -> &'static KoiCache {
    static CACHE: OnceLock<KoiCache> = OnceLock::new();
    CACHE.get_or_init(|| {
        let mut waves = Vec::with_capacity(240 * 77);
        for y in 0..77 {
            for x in 0..240 {
                let b0 = x as f32 * 0.05 + y as f32 * 0.19;
                let b1 = x as f32 * 0.09 - y as f32 * 0.1;
                let (s0, c0) = b0.sin_cos();
                let (s1, c1) = b1.sin_cos();
                waves.push(KoiWave {
                    b0,
                    b1,
                    s0,
                    c0,
                    s1,
                    c1,
                });
            }
        }
        let mut layer = Canvas::new();
        let c = &mut layer;
        for (x, y, r) in [
            (27., 54., 11.),
            (45., 61., 8.),
            (205., 17., 12.),
            (218., 27., 7.),
        ] {
            for yy in -9..10 {
                for xx in -25..26 {
                    let dx = xx as f32 * 0.56;
                    let dy = yy as f32;
                    if dx * dx + dy * dy < r * r * 0.5 && !(dx > 0. && dy.abs() < dx * 0.4) {
                        c.put(
                            (x + xx as f32) as i32,
                            (y + yy as f32) as i32,
                            if (dx + dy).abs() < 0.8 { b'/' } else { b':' },
                            mix(0x2e5146, 0x64876a, (1. - dy / r) * 0.4),
                        );
                    }
                }
            }
        }
        let pads = layer
            .cells
            .into_iter()
            .enumerate()
            .filter(|(_, cell)| cell.glyph != 0)
            .collect();
        KoiCache { waves, pads }
    })
}
fn koi(c: &mut Canvas, a: f32) {
    c.clear(0x101f23);
    let cache = koi_cache();
    let (sa, ca) = a.sin_cos();
    let twice = a * 2.;
    let (s2, c2) = twice.sin_cos();
    for (i, p) in cache.waves.iter().enumerate() {
        let estimate = p.s0 * ca + p.c0 * sa + p.s1 * c2 - p.c1 * s2;
        let visible = if (estimate - 1.55).abs() < 0.0001 {
            (p.b0 + a).sin() + (p.b1 - twice).sin() > 1.55
        } else {
            estimate > 1.55
        };
        if visible {
            c.cells[i] = Cell {
                bg: 0,
                glyph: b'~',
                ink: 0x29474a,
            };
        }
    }
    for k in 0..3 {
        let z = a + k as f32 * TAU / 3.;
        let cx = 122. + 63. * z.cos();
        let cy = 39. + 21. * z.sin();
        // Tangent to the elliptical path. Local coordinates follow each fish.
        let heading = (21. * z.cos()).atan2(-63. * z.sin() * 0.56);
        let (sn, cs) = heading.sin_cos();
        for y in -13..14 {
            for x in -26..27 {
                let dx = x as f32 * 0.56;
                let dy = y as f32;
                let u = dx * cs + dy * sn;
                let v = -dx * sn + dy * cs;
                let body = (u / 12.).powi(2) + (v / 4.1).powi(2);
                let tail = u < -8. && u > -17. && v.abs() < (-u - 8.) * 0.48;
                if body < 1. || tail {
                    let patch =
                        (u * 0.43 + v * 0.8 + k as f32 * 2.).sin() + (v * 1.3 - u * 0.21).cos();
                    let color = if tail {
                        0xa5b6ae
                    } else if patch > 0.55 {
                        0xc65f45
                    } else if patch < -1.1 {
                        0x24353a
                    } else {
                        0xe0d5bc
                    };
                    c.put(
                        (cx + x as f32) as i32,
                        (cy + y as f32) as i32,
                        if tail {
                            b'/'
                        } else {
                            shade(0.55 + 0.35 * (1. - body.max(0.)))
                        },
                        color,
                    );
                    if u > 8. && v.abs() > 1.8 && v.abs() < 2.8 {
                        c.put(
                            (cx + x as f32) as i32,
                            (cy + y as f32) as i32,
                            b'@',
                            0x253035,
                        );
                    }
                }
            }
        }
        for j in 0..3 {
            let r = 10. + j as f32 * 6. + 1.2 * a.sin();
            for i in 0..45 {
                let q = i as f32 * TAU / 45.;
                if (q - z).cos() < 0.2 {
                    c.put(
                        (cx + r * 1.8 * q.cos()) as i32,
                        (cy + r * 0.6 * q.sin()) as i32,
                        b'.',
                        0x41625e,
                    );
                }
            }
        }
    }
    for &(index, cell) in &cache.pads {
        c.cells[index] = cell;
    }
}
