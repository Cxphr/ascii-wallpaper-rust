<img src="assets/logo.png" alt="ASCII Wallpaper logo" width="92">

# ASCII Wallpaper

Animated ASCII art for Windows. The Rust player renders 22 scenes on a 240 × 77 character grid, including a reworked Starry Night, a C99 scene, and the original Bloom and Event Horizon.

![The new default wallpaper, Starry Night](docs/starry-night.png)

## Run

Download the Windows x64 ZIP from [Releases](https://github.com/Cxphr/ascii-wallpaper-rust/releases), extract it to a permanent folder, and open `AsciiWallpaperRust.exe`. The app opens on an animated Starry Night preview. Pick a scene from the library, click **Pause** to stop the preview, or click **Use as wallpaper** to start it on the desktop. Use the `--paused` flag to open a still preview.

- **Start with Windows** saves the selected scene for background playback at your next Windows sign-in. Choose the same switch to turn it off.
- **Diagnostics** shows presented frames per second, render time, and cache usage. Edit Target FPS (1–60), Speed (0.1–3×), or Cache Hz (1–30), then click **Apply**.
- **Space** toggles play and pause. **R** restarts the loop. **Esc** closes the controls. When desktop playback is active, use the tray icon to reopen the controls or quit.

## Wallpaper gallery

![Contact sheet of the previous 19-scene gallery](docs/gallery.jpg)

![C99 wallpaper with a large ASCII C and a squares program](docs/c99.png)

The latest source includes three separate 12-second nature loops: **Low Tide**, **Forest After Rain**, and **Sunny Prairie**. It also restores the original Rust Ink Koi, the rotating Wild Rose, the blue C in Creation of Adam, and the animated Starry Night. The C99 scene retains its source code and execution trace.

## Rendering

The player captures glyphs and colours as it visits sample points in a scene’s loop. It stores one scene at a time, using a base frame and sparse changes when that saves memory. Later visits reuse those samples. Unchanged cells keep their existing pixels, and identical frames skip rendering and repainting. The display uses one copy from a persistent offscreen buffer.

Rust implements the player, cache, renderer, exporter, and 17 scenes. Bloom, Event Horizon, Wild Rose, Creation of Adam, and Starry Night use their preserved C renderers. The included verification script compares their text and pixels with the previous C build when given a reference executable.

## Build from source

Install the Rust GNU toolchain in `rust-toolchain.toml` and put MinGW-w64’s `gcc`, `ar`, and `windres` on PATH. From PowerShell, run `.\build.ps1` to build into `bin`. Use `-TemporaryDirectory` to choose another drive for build files.

```powershell
.\build.ps1
.\bin\AsciiWallpaperRust.exe --preview --scene art-starry-night
.\bin\AsciiWallpaperRust.exe --snapshot --scene c99 --start 9 --output C99.bmp
node .\verify.cjs
```

The portable build targets Windows x64. Source and assets are kept in the repository. The executable is distributed in the release ZIP.
