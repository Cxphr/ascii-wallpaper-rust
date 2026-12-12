#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod cache;
mod canvas;
mod engine;
mod raster;
mod scenes;
mod startup;
mod window;

use engine::{Engine, SCENES};
use std::{
    fs::File,
    io::{self, BufWriter, Write},
    path::Path,
    time::Instant,
};

fn scene_id(s: &str) -> Result<usize, String> {
    SCENES
        .iter()
        .position(|x| x.id == s.trim_start_matches("--"))
        .ok_or_else(|| format!("Unknown scene {s}. Use --list."))
}
fn number<T: std::str::FromStr>(s: &str, name: &str) -> Result<T, String> {
    s.parse().map_err(|_| format!("Invalid {name}"))
}
fn bytes(pixels: &[u32]) -> &[u8] {
    // The supported Windows target is little endian. Pixels live through write_all.
    unsafe {
        std::slice::from_raw_parts(pixels.as_ptr().cast::<u8>(), std::mem::size_of_val(pixels))
    }
}
fn bmp(path: &Path, pixels: &[u32]) -> Result<(), String> {
    let mut f = BufWriter::new(File::create(path).map_err(|e| e.to_string())?);
    let data = bytes(pixels);
    let mut header = vec![0u8; 54];
    header[0..2].copy_from_slice(b"BM");
    header[2..6].copy_from_slice(&(54u32 + data.len() as u32).to_le_bytes());
    header[10..14].copy_from_slice(&54u32.to_le_bytes());
    header[14..18].copy_from_slice(&40u32.to_le_bytes());
    header[18..22].copy_from_slice(&1920i32.to_le_bytes());
    header[22..26].copy_from_slice(&(-1080i32).to_le_bytes());
    header[26..28].copy_from_slice(&1u16.to_le_bytes());
    header[28..30].copy_from_slice(&32u16.to_le_bytes());
    header[34..38].copy_from_slice(&(data.len() as u32).to_le_bytes());
    f.write_all(&header)
        .and_then(|_| f.write_all(data))
        .and_then(|_| f.flush())
        .map_err(|e| e.to_string())
}
fn benchmark(frames: usize, cached: bool) -> Result<(), String> {
    let mut e = Engine::new(0)?;
    println!("scene,frames,mean_ms,p50_ms,p95_ms,mean_changed_cells,checksum,cache_mib,capture_ms");
    for (id, s) in SCENES.iter().enumerate() {
        e.set_scene(id)?;
        let preparation = Instant::now();
        if cached {
            e.enable_loop_cache(30);
            for j in 0..(s.period * 30.0) as usize {
                e.render(j as f64 / 30.0);
            }
        }
        let capture_ms = if cached {
            preparation.elapsed().as_secs_f64() * 1000.0
        } else {
            0.0
        };
        for j in 0..10 {
            e.render(j as f64 / 30.0);
        }
        let mut samples = Vec::with_capacity(frames);
        let mut checksum = 0u32;
        let mut cells = 0;
        for j in 0..frames {
            let now = Instant::now();
            let frame = e.render(j as f64 / 30.0);
            samples.push(now.elapsed().as_secs_f64() * 1000.0);
            checksum = checksum.wrapping_add(frame[(j * 7919) % frame.len()]);
            cells += e.changed_cells();
        }
        samples.sort_by(f64::total_cmp);
        println!(
            "{},{},{:.4},{:.4},{:.4},{:.1},{:08x},{:.3},{:.1}",
            s.id,
            frames,
            samples.iter().sum::<f64>() / frames as f64,
            samples[frames / 2],
            samples[(frames * 95 / 100).min(frames - 1)],
            cells as f64 / frames as f64,
            checksum,
            e.cache_info().2 as f64 / (1024.0 * 1024.0),
            capture_ms
        );
    }
    Ok(())
}
fn cache_test() -> Result<(), String> {
    let mut cached = Engine::new(0)?;
    let mut direct = Engine::new(0)?;
    for (id, s) in SCENES.iter().enumerate() {
        cached.set_scene(id)?;
        cached.enable_loop_cache(30);
        direct.set_scene(id)?;
        let count = (s.period * 30.0) as usize;
        for j in 0..count {
            cached.render(j as f64 / 30.0);
        }
        for j in [count - 1, 0, count / 2, 1, count / 3, 2 * count / 3] {
            let time = j as f64 / 30.0;
            if cached.render(time) != direct.render(time) {
                return Err(format!("Cached pixel mismatch {} sample {}", s.id, j));
            }
            if cached.text_frame() != direct.text_frame() {
                return Err(format!("Cached ASCII mismatch {}", s.id));
            }
        }
        let (captured, total, bytes) = cached.cache_info();
        cached.render((2 * count / 3) as f64 / 30.0);
        if cached.changed_cells() != 0 {
            return Err(format!("Identical sample repainted {}", s.id));
        }
        if captured != total || total != count {
            return Err(format!("Incomplete loop cache {}", s.id));
        }
        println!(
            "PASS {} {}/{} samples {:.3} MiB / pixel-exact random access",
            s.id,
            captured,
            total,
            bytes as f64 / 1048576.0
        );
    }
    Ok(())
}
fn self_test() -> Result<(), String> {
    let mut e = Engine::new(0)?;
    for (id, s) in SCENES.iter().enumerate() {
        e.set_scene(id)?;
        let first = e.render(0.0).to_vec();
        let text = e.text_frame();
        if text.len() != 77 * 241
            || !text
                .as_chunks::<241>()
                .0
                .iter()
                .all(|r| r[240] == b'\n' && r[..240].iter().all(|c| (32..=126).contains(c)))
        {
            return Err(format!("Invalid ASCII {}", s.id));
        }
        if !text.iter().any(|&b| b > b' ') {
            return Err(format!("Empty scene {}", s.id));
        }
        let mut animated = false;
        for j in [1.0, 3.0, 6.0, 9.0, 11.0] {
            if e.render(j) != first {
                animated = true;
            }
        }
        if !animated {
            return Err(format!("Static scene {}", s.id));
        }
        if e.render(s.period) != first {
            return Err(format!("Period mismatch {}", s.id));
        }
        // Also checks that previous-cell state cannot leak across scene switches.
        println!("PASS {} ASCII / BGRA / animation / exact-period", s.id);
    }
    e.set_scene(18)?;
    let before = e.render(0.0).to_vec();
    e.set_scene(1)?;
    e.render(3.0);
    e.set_scene(18)?;
    if before != e.render(0.0) {
        return Err("Scene-switch corruption".into());
    }
    println!("PASS scene switching after a preserved renderer");
    Ok(())
}
fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut scene = None;
    let mut fps = 30.0f64;
    let mut start = 0.0f64;
    let mut frames = 1usize;
    let mut desktop = false;
    let mut background = false;
    let mut paused = None;
    let mut mode = "gui";
    let mut format = "bgra".to_string();
    let mut output = None;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let value = |i: usize| {
            args.get(i + 1)
                .cloned()
                .ok_or_else(|| format!("Missing value after {}", args[i]))
        };
        match a.as_str() {
            "--list" => {
                for s in SCENES {
                    println!("{}\t{}\t{}s", s.id, s.title, s.period);
                }
                return Ok(());
            }
            "--help" | "-h" => {
                println!("AsciiWallpaperRust\n  --preview [--scene art-starry-night] [--play]\n  --desktop [--scene rain-district] [--paused]\n  --background [--scene art-starry-night]\n  --enable-startup [--scene art-starry-night]\n  --disable-startup\n  --list\n  --export --scene c99 --fps 30 --start 0 --frames 1 --format bgra|text [--output file]\n  --snapshot --scene c99 --start 9 --output C99.bmp\n  --bench --frames 120\n  --bench-cache --frames 120\n  --self-test\n  --cache-test");
                return Ok(());
            }
            "--preview" => {
                desktop = false;
                background = false;
            }
            "--desktop" => desktop = true,
            "--background" => {
                desktop = true;
                background = true;
            }
            "--paused" => paused = Some(true),
            "--play" => paused = Some(false),
            "--enable-startup" => mode = "enable-startup",
            "--disable-startup" => mode = "disable-startup",
            "--scene" => {
                scene = Some(scene_id(&value(i)?)?);
                i += 1;
            }
            "--fps" => {
                fps = number(&value(i)?, "FPS")?;
                i += 1;
            }
            "--start" => {
                start = number(&value(i)?, "start time")?;
                i += 1;
            }
            "--frames" => {
                frames = number(&value(i)?, "frame count")?;
                i += 1;
            }
            "--format" => {
                format = value(i)?;
                i += 1;
            }
            "--output" => {
                output = Some(value(i)?);
                i += 1;
            }
            "--export" => mode = "export",
            "--snapshot" => mode = "snapshot",
            "--bench" => mode = "bench",
            "--bench-cache" => mode = "bench-cache",
            "--cache-test" => mode = "cache-test",
            "--self-test" => mode = "test",
            _ => scene = Some(scene_id(a)?),
        }
        i += 1;
    }
    if !fps.is_finite()
        || fps <= 0.0
        || fps > 1000.0
        || !start.is_finite()
        || frames == 0
        || frames > 1_000_000
    {
        return Err("Expected finite time, FPS between 0 and 1000 and 1..1000000 frames".into());
    }
    let scene = match scene {
        Some(scene) => scene,
        None if matches!(mode, "gui" | "enable-startup") => scene_id("art-starry-night")?,
        None => scene_id("c99")?,
    };
    match mode {
        "gui" => window::run(scene, desktop, background, paused.unwrap_or(!desktop)),
        "enable-startup" => startup::set(true, SCENES[scene].id),
        "disable-startup" => startup::set(false, SCENES[scene].id),
        "test" => self_test(),
        "bench" => benchmark(frames, false),
        "bench-cache" => benchmark(frames, true),
        "cache-test" => cache_test(),
        "snapshot" => {
            let path = output.ok_or("Snapshot requires --output filename.bmp")?;
            let mut e = Engine::new(scene)?;
            bmp(Path::new(&path), e.render(start))
        }
        "export" => {
            if format != "bgra" && format != "text" {
                return Err("Export format must be bgra or text".into());
            }
            let mut e = Engine::new(scene)?;
            let mut writer: Box<dyn Write> = if let Some(path) = output {
                Box::new(BufWriter::new(
                    File::create(path).map_err(|e| e.to_string())?,
                ))
            } else {
                Box::new(BufWriter::new(io::stdout().lock()))
            };
            for j in 0..frames {
                let pixels = e.render(start + j as f64 / fps);
                if format == "text" {
                    writer.write_all(&e.text_frame())
                } else {
                    writer.write_all(bytes(pixels))
                }
                .map_err(|e| e.to_string())?;
            }
            writer.flush().map_err(|e| e.to_string())
        }
        _ => unreachable!(),
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        if std::env::args().len() == 1 {
            unsafe {
                use windows_sys::Win32::UI::WindowsAndMessaging::*;
                let message: Vec<u16> = format!("{e}\0").encode_utf16().collect();
                let title: Vec<u16> = "ASCII Wallpaper Rust\0".encode_utf16().collect();
                MessageBoxW(
                    std::ptr::null_mut(),
                    message.as_ptr(),
                    title.as_ptr(),
                    MB_ICONERROR,
                );
            }
        }
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_unique() {
        assert_eq!(SCENES.len(), 19);
        for (i, s) in SCENES.iter().enumerate() {
            assert!(!SCENES[..i].iter().any(|p| p.id == s.id));
            assert!(s.period > 0.0);
        }
    }
    #[test]
    fn clipped_canvas() {
        let mut c = canvas::Canvas::new();
        c.put(-1, 0, b'@', 0xff0000);
        c.put(240, 76, b'@', 0xff0000);
        assert!(c.cells.iter().all(|x| *x == canvas::Cell::default()));
        c.ellipse(239., 76., 5., 3., b'@', 0xff0000);
        assert_eq!(c.cells.len(), 18480);
    }
    #[test]
    fn colour_endpoints() {
        assert_eq!(canvas::mix(0x123456, 0xabcdef, 0.), 0x123456);
        assert_eq!(canvas::mix(0x123456, 0xabcdef, 1.), 0xabcdef);
    }
}
