use crate::canvas::{Canvas, Cell, COLS, ROWS};
use std::mem::{size_of, zeroed};
use windows_sys::Win32::Graphics::Gdi::*;

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
const TILE: usize = 8 * 14;
const CACHE: usize = 2048;

struct Tile {
    key: u64,
    pixels: [u32; TILE],
}
pub struct Raster {
    masks: Vec<[u8; TILE]>,
    bloom_masks: Vec<[u8; TILE]>,
    bloom: bool,
    tiles: Vec<Tile>,
    previous: Vec<Cell>,
    background: u32,
    pub pixels: Vec<u32>,
    pub changed_cells: usize,
}
impl Raster {
    pub fn set_bloom(&mut self, enabled: bool, masks: Option<&[u8]>) {
        self.bloom = enabled;
        if let Some(masks) = masks {
            for (glyph, tile) in self.bloom_masks.iter_mut().enumerate() {
                tile.copy_from_slice(&masks[glyph * TILE..(glyph + 1) * TILE]);
            }
        }
        self.invalidate();
    }
    pub fn invalidate(&mut self) {
        self.background = u32::MAX;
    }
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            masks: make_atlas()?,
            bloom_masks: vec![[0; TILE]; 127],
            bloom: false,
            tiles: (0..CACHE)
                .map(|_| Tile {
                    key: u64::MAX,
                    pixels: [0; TILE],
                })
                .collect(),
            previous: vec![
                Cell {
                    glyph: 255,
                    bg: 0,
                    ink: u32::MAX
                };
                COLS * ROWS
            ],
            background: u32::MAX,
            pixels: vec![0; WIDTH * HEIGHT],
            changed_cells: 0,
        })
    }
    pub fn draw(&mut self, canvas: &Canvas) {
        let scene_bg = canvas.background;
        if self.background != scene_bg {
            self.background = scene_bg;
            self.pixels.fill(0xff000000 | scene_bg);
            self.previous.fill(Cell {
                glyph: 255,
                bg: 0,
                    ink: u32::MAX,
            });
            for tile in &mut self.tiles {
                tile.key = u64::MAX;
            }
        }
        self.changed_cells = 0;
        let top = (HEIGHT - ROWS * 14) / 2;
        for (i, &cell) in canvas.cells.iter().enumerate() {
            if self.previous[i] == cell {
                continue;
            }
            self.previous[i] = cell;
            self.changed_cells += 1;
            let glyph = if (33..=126).contains(&cell.glyph) {
                cell.glyph
            } else {
                32
            };
            let ink = if glyph == 32 { 0 } else { cell.ink };
            let bg = cell.bg.checked_sub(1).unwrap_or(scene_bg);
            let key = ((bg as u64) << 32) | ((ink as u64) << 8) | glyph as u64;
            let slot = (key.wrapping_mul(0x9e3779b97f4a7c15) >> 53) as usize;
            let tile = &mut self.tiles[slot];
            if tile.key != key {
                tile.key = key;
                let masks = if self.bloom {
                    &self.bloom_masks[glyph as usize]
                } else {
                    &self.masks[glyph as usize]
                };
                for (out, &a) in tile.pixels.iter_mut().zip(masks) {
                    *out = if a == 0 {
                        0xff000000 | bg
                    } else if a == 255 {
                        0xff000000 | ink
                    } else {
                        let a = a as u32;
                        let channel = |s: u32| {
                            (((ink >> s) & 255u32) * a
                                + ((bg >> s) & 255u32) * (255 - a)
                                + if self.bloom { 0 } else { 127 })
                                / 255
                        };
                        0xff000000 | (channel(16) << 16) | (channel(8) << 8) | channel(0)
                    };
                }
            }
            let dest = (top + (i / COLS) * 14) * WIDTH + (i % COLS) * 8;
            for y in 0..14 {
                self.pixels[dest + y * WIDTH..dest + y * WIDTH + 8]
                    .copy_from_slice(&tile.pixels[y * 8..y * 8 + 8]);
            }
        }
    }
}

// The glyph atlas uses the same Windows font settings as the original player.
fn make_atlas() -> Result<Vec<[u8; TILE]>, String> {
    unsafe {
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        if dc.is_null() {
            return Err("Cannot create glyph DC".into());
        }
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = 8;
        info.bmiHeader.biHeight = -14;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(
            dc,
            &info,
            DIB_RGB_COLORS,
            &mut bits,
            std::ptr::null_mut(),
            0,
        );
        let name: Vec<u16> = "Consolas\0".encode_utf16().collect();
        let font = CreateFontW(
            -14,
            8,
            0,
            0,
            FW_BOLD as i32,
            0,
            0,
            0,
            ANSI_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            ANTIALIASED_QUALITY as u32,
            FIXED_PITCH as u32,
            name.as_ptr(),
        );
        if bitmap.is_null() || font.is_null() {
            if !bitmap.is_null() {
                DeleteObject(bitmap);
            }
            if !font.is_null() {
                DeleteObject(font);
            }
            DeleteDC(dc);
            return Err("Cannot allocate glyph atlas".into());
        }
        let old_bitmap = SelectObject(dc, bitmap);
        let old_font = SelectObject(dc, font);
        let mut metrics: TEXTMETRICW = zeroed();
        let mut masks = vec![[0u8; TILE]; 127];
        let result = if GetTextMetricsW(dc, &mut metrics) == 0 {
            Err("Cannot read Consolas metrics".into())
        } else {
            SetTextColor(dc, 0xffffff);
            SetBkColor(dc, 0);
            SetBkMode(dc, OPAQUE as i32);
            let rect = windows_sys::Win32::Foundation::RECT {
                left: 0,
                top: 0,
                right: 8,
                bottom: 14,
            };
            let mut success = true;
            for glyph in 33..=126u16 {
                if ExtTextOutW(
                    dc,
                    0,
                    (14 - metrics.tmHeight) / 2,
                    ETO_OPAQUE | ETO_CLIPPED,
                    &rect,
                    &glyph,
                    1,
                    std::ptr::null(),
                ) == 0
                {
                    success = false;
                    break;
                }
                GdiFlush();
                let pixels = std::slice::from_raw_parts(bits as *const u32, TILE);
                for (a, p) in masks[glyph as usize].iter_mut().zip(pixels) {
                    *a = *p as u8;
                }
            }
            if success {
                Ok(masks)
            } else {
                Err("Cannot rasterize glyphs".into())
            }
        };
        SelectObject(dc, old_font);
        SelectObject(dc, old_bitmap);
        DeleteObject(font);
        DeleteObject(bitmap);
        DeleteDC(dc);
        result
    }
}
