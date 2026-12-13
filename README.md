<img src="assets/logo.png" alt="ASCII Wallpaper logo" width="84">

# ASCII Wallpaper

Animated ASCII art for the Windows desktop. Preview a scene first, then set it as your wallpaper from the same window.

![Animated Starry Night rendered as ASCII art](docs/starry-night.png)

## Get it running

- **Try the packaged build:** download the Windows x64 ZIP from [Releases](https://github.com/Cxphr/ascii-wallpaper-rust/releases), extract it to a permanent folder, and open `AsciiWallpaperRust.exe`.
- **Try the latest scenes:** build from source below. The published ZIP may lag behind the scene library on `main`.

Pick a scene in the library. Use **Pause** to stop the preview or **Use as wallpaper** to start desktop playback. The tray icon reopens the controls while desktop playback is active. **Start with Windows** is optional.

| Shortcut | Action |
| --- | --- |
| Space | Play or pause |
| R | Restart the loop |
| Esc | Close the controls |

## Scenes

The current source has 22 scenes on a 240 × 77 character grid. It includes the original Rust Ink Koi, the rotating Wild Rose, Starry Night, and Creation of Adam with a blue C between the hands. The C99 scene shows code alongside its execution trace.

**Low Tide**, **Forest After Rain**, and **Sunny Prairie** are three separate 12-second loops. The contact sheet below shows the earlier 19-scene library.

![Contact sheet of the earlier 19-scene library](docs/gallery.jpg)

![The C99 scene showing a large ASCII C and a squares program](docs/c99.png)

## Build from source

Use the Rust GNU toolchain pinned in [rust-toolchain.toml](rust-toolchain.toml), with MinGW-w64's `gcc`, `ar`, and `windres` on PATH. In PowerShell:

```powershell
.\build.ps1
.\bin\AsciiWallpaperRust.exe --preview --scene art-starry-night --paused
```

The build writes to `bin`. Pass `-TemporaryDirectory` to the build script if you want to put its temporary files on another drive.

## Rendering and diagnostics

The player caches samples from the current scene. When it saves memory, the cache stores a base frame and only the cells that change. The renderer updates changed cells in a persistent offscreen buffer and skips identical frames. **Diagnostics** shows presented FPS, render time, and cache usage; it also controls target FPS, playback speed, and cache sampling rate.

The player and renderer are in [`src/`](src/). Five scenes use their preserved C renderers in [`legacy/`](legacy/). Run `node .\verify.cjs` from the project root after building. To compare the preserved scenes with an older C build, pass the folder containing `AsciiExport.exe` as the script's first argument.
