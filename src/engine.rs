use crate::cache::LoopCache;
use crate::{
    canvas::{Canvas, COLS, ROWS},
    raster::Raster,
    scenes,
};
use std::sync::Mutex;

pub struct Scene {
    pub id: &'static str,
    pub title: &'static str,
    pub period: f64,
    pub background: u32,
}
macro_rules! scene {
    ($id:expr,$title:expr,$period:expr,$bg:expr) => {
        Scene {
            id: $id,
            title: $title,
            period: $period,
            background: $bg,
        }
    };
}
pub static SCENES: &[Scene] = &[
    scene!("horizon", "Event Horizon · Original", 18.0, 0x070610),
    scene!("bloom", "Bloom · Original", 16.0, 0x04030a),
    scene!("rose", "Wild Rose", 12.0, 0x060d1b),
    scene!("rain-district", "Rain District", 12.0, 0x060d1b),
    scene!("abyssal-ballet", "Abyssal Ballet", 12.0, 0x060d1b),
    scene!("paper-desert", "Paper Desert", 12.0, 0x060d1b),
    scene!("signal-garden", "Signal Garden", 12.0, 0x060d1b),
    scene!("snowbound-cabin", "Snowbound Cabin", 12.0, 0x060d1b),
    scene!("midnight-vinyl", "Midnight Vinyl", 12.0, 0x060d1b),
    scene!("pollinator-lab", "Pollinator Lab", 12.0, 0x060d1b),
    scene!("lighthouse-fog", "Lighthouse Fog", 12.0, 0x060d1b),
    scene!("clockwork-orchard", "Clockwork Orchard", 12.0, 0x060d1b),
    scene!("ink-koi", "Ink Koi", 12.0, 0x060d1b),
    scene!("art-creation-of-adam", "Creation of Adam", 12.0, 0x060d1b),
    scene!("art-great-wave", "The Great Wave", 12.0, 0x060d1b),
    scene!(
        "art-pearl-earring",
        "Girl with a Pearl Earring",
        12.0,
        0x060d1b
    ),
    scene!("art-scream", "The Scream", 12.0, 0x060d1b),
    scene!("art-starry-night", "Starry Night", 12.0, 0x060d1b),
    scene!("c99", "C99 · The Shape of a Program", 12.0, 0x060d1b),
];
static PRESERVED: Mutex<()> = Mutex::new(());
extern "C" {
    fn preserved_initialize(id: i32) -> i32;
    fn preserved_render(id: i32, time: f64) -> *const u32;
    fn preserved_capture_cells(id: i32, out: *mut u32);
    fn preserved_bloom_masks(out: *mut u8);
}
pub struct Engine {
    pub scene: usize,
    pub canvas: Canvas,
    raster: Raster,
    packed: Vec<u32>,
    cache: Option<LoopCache>,
    cache_rate: usize,
    last_sample: Option<usize>,
}
impl Engine {
    pub fn new(scene: usize) -> Result<Self, String> {
        let mut engine = Self {
            scene: usize::MAX,
            canvas: Canvas::new(),
            raster: Raster::new()?,
            packed: vec![32; COLS * ROWS],
            cache: None,
            cache_rate: 0,
            last_sample: None,
        };
        engine.set_scene(scene)?;
        Ok(engine)
    }
    pub fn set_scene(&mut self, scene: usize) -> Result<(), String> {
        if scene >= SCENES.len() {
            return Err("Unknown scene".into());
        }
        if scene < 2 {
            let _guard = PRESERVED
                .lock()
                .map_err(|_| "Preserved renderer lock poisoned")?;
            if unsafe { preserved_initialize(scene as i32) } == 0 {
                return Err("Original renderer initialization failed".into());
            }
            if scene == 1 {
                let mut masks = [0u8; 128 * 112];
                unsafe {
                    preserved_bloom_masks(masks.as_mut_ptr());
                }
                self.raster.set_bloom(true, Some(&masks));
            }
        }
        if scene != 1 {
            self.raster.set_bloom(false, None);
        }
        self.scene = scene;
        self.last_sample = None;
        self.raster.invalidate();
        self.canvas.clear(SCENES[scene].background);
        self.cache = if self.cache_rate > 0 {
            LoopCache::new(SCENES[scene].period, self.cache_rate)
        } else {
            None
        };
        Ok(())
    }
    pub fn render(&mut self, seconds: f64) -> &[u32] {
        assert!(seconds.is_finite(), "Animation time must be finite");
        let mut time = seconds.rem_euclid(SCENES[self.scene].period);
        let mut capture_index = None;
        if let Some(cache) = &self.cache {
            let index = cache.index(time);
            if self.last_sample == Some(index) {
                self.raster.changed_cells = 0;
                return &self.raster.pixels;
            }
            self.last_sample = Some(index);
            if cache.restore(index, &mut self.canvas) {
                self.raster.draw(&self.canvas);
                return &self.raster.pixels;
            }
            time = index as f64 / cache.rate as f64;
            capture_index = Some(index);
        }
        if self.scene < 2 {
            // Hold the lock through rendering and copying the original global buffers.
            let _guard = PRESERVED.lock().unwrap_or_else(|p| p.into_inner());
            unsafe {
                let pixels = preserved_render(self.scene as i32, time);
                self.raster
                    .pixels
                    .copy_from_slice(std::slice::from_raw_parts(pixels, 1920 * 1080));
                preserved_capture_cells(self.scene as i32, self.packed.as_mut_ptr());
                for (c, &packed) in self.canvas.cells.iter_mut().zip(&self.packed) {
                    c.glyph = packed as u8;
                    c.ink = packed >> 8;
                }
            }
            self.raster.invalidate();
            self.raster.changed_cells = COLS * ROWS;
        } else {
            if self.scene < 13 {
                scenes::nature::draw(self.scene - 2, &mut self.canvas, time as f32);
            } else {
                scenes::art::draw(self.scene - 13, &mut self.canvas, time as f32);
            }
            self.raster.draw(&self.canvas);
        }
        if let Some(index) = capture_index {
            if !self.cache.as_mut().unwrap().capture(index, &self.canvas) {
                self.cache = None;
            }
        }
        &self.raster.pixels
    }
    /// Cache sample times visited during playback. Misses use live rendering.
    /// A skipped sample is captured when first visited, without a startup stall.
    pub fn enable_loop_cache(&mut self, rate: usize) {
        self.last_sample = None;
        self.cache_rate = rate.clamp(1, 60);
        self.cache = LoopCache::new(SCENES[self.scene].period, self.cache_rate);
    }
    pub fn cache_info(&self) -> (usize, usize, usize) {
        self.cache
            .as_ref()
            .map(|c| (c.captured, c.count(), c.bytes))
            .unwrap_or((0, 0, 0))
    }
    pub fn pixels(&self) -> &[u32] {
        &self.raster.pixels
    }
    pub fn changed_cells(&self) -> usize {
        self.raster.changed_cells
    }
    pub fn text_frame(&self) -> Vec<u8> {
        let mut text = Vec::with_capacity(ROWS * (COLS + 1));
        for row in 0..ROWS {
            {
                text.extend(
                    self.canvas.cells[row * COLS..(row + 1) * COLS]
                        .iter()
                        .map(|c| {
                            if c.glyph >= 32 && c.glyph <= 126 {
                                c.glyph
                            } else {
                                b' '
                            }
                        }),
                );
            }
            text.push(b'\n');
        }
        text
    }
}
