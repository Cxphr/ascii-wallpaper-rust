//! Native Win32 host. The render loop sleeps in GetMessage between requested frames.
//! State is confined to the UI thread. try_borrow_mut prevents reentrant Win32 calls
//! from creating two mutable Rust references to the same application.
use crate::{
    engine::{Engine, SCENES},
    startup,
};
use std::{
    cell::RefCell,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE},
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Controls::{DRAWITEMSTRUCT, EM_SETLIMITTEXT, ODS_FOCUS, ODS_SELECTED},
        HiDpi::*,
        Shell::*,
        WindowsAndMessaging::*,
    },
};

const FRAME: usize = 1;
const SHELL: usize = 2;
const TRAY: u32 = WM_APP + 1;
const SCENE: usize = 101;
const SPEED: usize = 102;
const FPS: usize = 103;
const PAUSE: usize = 104;
const RESTART: usize = 105;
const DESKTOP: usize = 106;
const SHOW: usize = 107;
const QUIT: usize = 108;
const STARTUP: usize = 109;
const APPLY: usize = 110;
const DEBUG: usize = 111;
const CACHE: usize = 112;
const SCENE_MENU: usize = 500;
const CONTROL_CLASS: &str = "AsciiWallpaper.Rust.Library";
const BG: u32 = 0x00231e19;
const PANEL: u32 = 0x002e2721;
const FIELD: u32 = 0x003c342c;
const TEXT: u32 = 0x00eee9e1;
const MUTED: u32 = 0x00bdb2a2;
const MINT: u32 = 0x00b9e8ac;
thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

struct App {
    engine: Engine,
    scene: usize,
    hwnd: HWND,
    preview: HWND,
    desktop: HWND,
    scene_box: HWND,
    speed_box: HWND,
    fps_box: HWND,
    cache_box: HWND,
    startup_button: HWND,
    pause: HWND,
    desktop_button: HWND,
    font: HFONT,
    heading: HFONT,
    brush: HBRUSH,
    field_brush: HBRUSH,
    icon: HICON,
    dpi: f64,
    speed: f64,
    fps: u32,
    elapsed: f64,
    last_tick: Instant,
    paused: bool,
    want_desktop: bool,
    tray: bool,
    shell_probed: HWND,
    taskbar_created: u32,
    frame_ms: f64,
    rendered: usize,
    frame_id: u64,
    last_presented: Option<u64>,
    samples_since: Instant,
    measured_fps: f64,
    cache_rate: usize,
    diagnostics: bool,
    preview_buffer: Presentation,
    desktop_buffer: Presentation,
}

impl Drop for App {
    fn drop(&mut self) {
        unsafe {
            if self.tray {
                let mut data: NOTIFYICONDATAW = zeroed();
                data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
                data.hWnd = self.hwnd;
                data.uID = 1;
                Shell_NotifyIconW(NIM_DELETE, &data);
            }
            if IsWindow(self.desktop) != 0 {
                DestroyWindow(self.desktop);
            }
            DeleteObject(self.font as _);
            DeleteObject(self.heading as _);
            DeleteObject(self.brush as _);
            DeleteObject(self.field_brush as _);
        }
    }
}

impl App {
    fn px(&self, n: i32) -> i32 {
        (n as f64 * self.dpi).round() as i32
    }
    fn tick(&mut self) {
        let now = Instant::now();
        if !self.paused {
            self.elapsed = (self.elapsed + (now - self.last_tick).as_secs_f64() * self.speed)
                .rem_euclid(SCENES[self.scene].period);
        }
        self.last_tick = now;
    }
    unsafe fn render(&mut self) {
        let start = Instant::now();
        self.engine.render(self.elapsed);
        self.frame_ms = start.elapsed().as_secs_f64() * 1000.;
        // If no cell changed, leave both the image buffer and the window alone.
        if self.engine.changed_cells() == 0 {
            return;
        }
        self.frame_id = self.frame_id.wrapping_add(1);
        InvalidateRect(self.preview, null(), 0);
        if IsWindow(self.desktop) != 0 {
            InvalidateRect(self.desktop, null(), 0);
        }
    }
    unsafe fn button(&self, label: &str, id: usize) -> HWND {
        self.child("BUTTON", label, WS_TABSTOP | BS_OWNERDRAW as u32, id)
    }

    unsafe fn edit(&self, value: &str, id: usize) -> HWND {
        let edit = self.child(
            "EDIT",
            value,
            WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32,
            id,
        );
        SendMessageW(edit, EM_SETLIMITTEXT, 8, 0);
        edit
    }

    unsafe fn label_startup(&self) {
        SetWindowTextW(
            self.startup_button,
            wide(if startup::enabled() {
                "Start with Windows   On"
            } else {
                "Start with Windows   Off"
            })
            .as_ptr(),
        );
    }
    unsafe fn timer(&self) -> Result<(), String> {
        KillTimer(self.hwnd, FRAME);
        if !self.paused && SetTimer(self.hwnd, FRAME, (1000 + self.fps / 2) / self.fps, None) == 0 {
            return Err("Windows could not create the playback timer".into());
        }
        Ok(())
    }
    unsafe fn child(&self, class: &str, text: &str, style: u32, id: usize) -> HWND {
        let h = CreateWindowExW(
            0,
            wide(class).as_ptr(),
            wide(text).as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            0,
            0,
            1,
            1,
            self.hwnd,
            id as HMENU,
            GetModuleHandleW(null()),
            null(),
        );
        if !h.is_null() {
            SendMessageW(h, WM_SETFONT, self.font as usize, 1);
        }
        h
    }
    unsafe fn setup(&mut self) -> Result<(), String> {
        self.dpi = GetDpiForWindow(self.hwnd) as f64 / 96.;
        self.font = CreateFontW(
            -self.px(16),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            CLEARTYPE_QUALITY as u32,
            DEFAULT_PITCH as u32,
            wide("Segoe UI").as_ptr(),
        );
        self.heading = CreateFontW(
            -self.px(30),
            0,
            0,
            0,
            600,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            CLEARTYPE_QUALITY as u32,
            DEFAULT_PITCH as u32,
            wide("Segoe UI").as_ptr(),
        );
        self.scene_box = self.child(
            "LISTBOX",
            "",
            WS_TABSTOP
                | WS_VSCROLL
                | (LBS_NOTIFY | LBS_OWNERDRAWFIXED | LBS_HASSTRINGS | LBS_NOINTEGRALHEIGHT) as u32,
            SCENE,
        );
        self.speed_box = self.edit("1.0", SPEED);
        self.fps_box = self.edit("15", FPS);
        self.cache_box = self.edit("30", CACHE);
        for scene in SCENES {
            SendMessageW(
                self.scene_box,
                LB_ADDSTRING,
                0,
                wide(scene.title).as_ptr() as isize,
            );
        }
        SendMessageW(self.scene_box, LB_SETITEMHEIGHT, 0, self.px(29) as isize);
        SendMessageW(self.scene_box, LB_SETCURSEL, self.scene, 0);
        self.pause = self.button(if self.paused { "Play" } else { "Pause" }, PAUSE);
        self.button("Restart", RESTART);
        self.desktop_button = self.button(
            if self.want_desktop {
                "Stop wallpaper"
            } else {
                "Use as wallpaper"
            },
            DESKTOP,
        );
        self.startup_button = self.button("", STARTUP);
        self.label_startup();
        self.button("Diagnostics", DEBUG);
        self.button("Apply", APPLY);
        self.preview = CreateWindowExW(
            0,
            wide("AsciiWallpaper.Rust.Surface").as_ptr(),
            wide("Live preview").as_ptr(),
            WS_CHILD | WS_VISIBLE,
            0,
            0,
            1,
            1,
            self.hwnd,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if self.scene_box.is_null()
            || self.speed_box.is_null()
            || self.fps_box.is_null()
            || self.pause.is_null()
            || self.desktop_button.is_null()
            || self.preview.is_null()
        {
            return Err("Windows could not create the player controls".into());
        }
        self.layout();
        self.add_tray();
        self.timer()?;
        if SetTimer(self.hwnd, SHELL, 1000, None) == 0 {
            return Err("Windows could not create the desktop monitor".into());
        }
        if self.want_desktop {
            self.attach();
        }
        self.render();
        Ok(())
    }
    unsafe fn layout(&self) {
        let mut r: RECT = zeroed();
        GetClientRect(self.hwnd, &mut r);
        for (id, x, y, w, h) in [
            (SCENE, 24, 106, 278, 242),
            (PAUSE, 24, 366, 133, 38),
            (RESTART, 169, 366, 133, 38),
            (DESKTOP, 24, 418, 278, 40),
            (STARTUP, 24, 466, 278, 35),
            (DEBUG, 24, 509, 278, 35),
            (FPS, 24, 581, 72, 30),
            (SPEED, 113, 581, 72, 30),
            (CACHE, 202, 581, 100, 30),
            (APPLY, 24, 622, 278, 32),
        ] {
            let control = GetDlgItem(self.hwnd, id as i32);
            MoveWindow(control, self.px(x), self.px(y), self.px(w), self.px(h), 0);
            if matches!(id, FPS | SPEED | CACHE | APPLY) {
                ShowWindow(control, if self.diagnostics { SW_SHOW } else { SW_HIDE });
            }
            InvalidateRect(control, null(), 0);
        }
        MoveWindow(
            self.preview,
            self.px(351),
            self.px(82),
            (r.right - self.px(377)).max(1),
            (r.bottom - self.px(140)).max(1),
            0,
        );
        InvalidateRect(self.preview, null(), 0);
        InvalidateRect(self.hwnd, null(), 0);
    }
    #[allow(clippy::too_many_arguments)] // Drawing helper uses explicit rectangle coordinates.
    unsafe fn title(&self, dc: HDC, text: &str, x: i32, y: i32, w: i32, h: i32, color: u32) {
        SetTextColor(dc, color);
        let mut r = RECT {
            left: self.px(x),
            top: self.px(y),
            right: self.px(x + w),
            bottom: self.px(y + h),
        };
        DrawTextW(
            dc,
            wide(text).as_ptr(),
            -1,
            &mut r,
            DT_LEFT | DT_NOPREFIX | DT_WORDBREAK,
        );
    }
    unsafe fn fill(dc: HDC, rect: &RECT, color: u32) {
        let brush = CreateSolidBrush(color);
        if !brush.is_null() {
            FillRect(dc, rect, brush);
            DeleteObject(brush);
        }
    }
    unsafe fn paint_controls(&self, dc: HDC) {
        let mut r: RECT = zeroed();
        GetClientRect(self.hwnd, &mut r);
        FillRect(dc, &r, self.brush);
        let panel = RECT {
            right: self.px(327),
            ..r
        };
        Self::fill(dc, &panel, PANEL);
        let border = RECT {
            left: self.px(327),
            right: self.px(328),
            ..r
        };
        Self::fill(dc, &border, FIELD);
        let old = SelectObject(dc, self.font as _);
        SetBkMode(dc, TRANSPARENT as i32);
        DrawIconEx(
            dc,
            self.px(24),
            self.px(26),
            self.icon,
            self.px(34),
            self.px(34),
            0,
            null_mut(),
            DI_NORMAL,
        );
        self.title(dc, "ASCII Wallpaper", 70, 33, 230, 26, TEXT);
        self.title(dc, "Wallpapers", 24, 79, 278, 26, MUTED);
        SelectObject(dc, self.heading as _);
        self.title(dc, SCENES[self.scene].title, 351, 21, 780, 52, TEXT);
        SelectObject(dc, self.font as _);
        let status = if IsWindow(self.desktop) != 0 {
            "Desktop"
        } else if self.want_desktop {
            "Waiting for desktop"
        } else {
            "Preview"
        };
        let bottom = (r.bottom as f64 / self.dpi) as i32;
        self.title(
            dc,
            &format!(
                "{status}    /    {} s loop    /    {}",
                SCENES[self.scene].period,
                if self.paused { "Paused" } else { "Playing" }
            ),
            351,
            bottom - 42,
            620,
            26,
            MUTED,
        );
        if self.diagnostics {
            self.title(dc, "Target FPS", 24, 555, 85, 24, MUTED);
            self.title(dc, "Speed ×", 113, 555, 85, 24, MUTED);
            self.title(dc, "Cache Hz", 202, 555, 100, 24, MUTED);
            let (captured, total, bytes) = self.engine.cache_info();
            self.title(
                dc,
                &format!(
                    "{:.1} FPS  ·  {:.2} ms render",
                    self.measured_fps, self.frame_ms
                ),
                24,
                665,
                278,
                23,
                MINT,
            );
            self.title(
                dc,
                &format!(
                    "Cache {captured}/{total}  ·  {:.2} MiB",
                    bytes as f64 / 1048576.0
                ),
                24,
                688,
                278,
                23,
                MUTED,
            );
        }
        SelectObject(dc, old);
    }
    unsafe fn draw_control(&self, item: &DRAWITEMSTRUCT) {
        let dc = item.hDC;
        let mut rect = item.rcItem;
        let selected = item.itemState & ODS_SELECTED != 0;
        let focused = item.itemState & ODS_FOCUS != 0;
        let list = item.CtlID as usize == SCENE;
        let primary = item.CtlID as usize == DESKTOP;
        let background = if list {
            if selected {
                0x004c4333
            } else {
                BG
            }
        } else if primary {
            if selected {
                0x0096c990
            } else {
                MINT
            }
        } else if selected {
            0x00554b3e
        } else {
            FIELD
        };
        Self::fill(dc, &rect, background);
        let mut caption = [0u16; 128];
        let label = if list {
            let Some(scene) = SCENES.get(item.itemID as usize) else {
                return;
            };
            rect.left += self.px(12);
            wide(scene.title)
        } else {
            let len = GetWindowTextW(item.hwndItem, caption.as_mut_ptr(), caption.len() as i32);
            caption[..len.max(0) as usize].to_vec()
        };
        let old = SelectObject(dc, self.font as _);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(
            dc,
            if primary {
                BG
            } else if list && selected {
                MINT
            } else {
                TEXT
            },
        );
        let alignment = if list {
            DT_LEFT | DT_END_ELLIPSIS
        } else {
            DT_CENTER
        };
        DrawTextW(
            dc,
            label.as_ptr(),
            label.len() as i32,
            &mut rect,
            alignment | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        if focused {
            let mut outline = item.rcItem;
            InflateRect(&mut outline, -2, -2);
            DrawFocusRect(dc, &outline);
        }
        SelectObject(dc, old);
    }
    unsafe fn apply_diagnostics(&mut self) -> Result<(), String> {
        let read = |edit: HWND| {
            let mut text = [0u16; 16];
            let length = GetWindowTextW(edit, text.as_mut_ptr(), text.len() as i32);
            String::from_utf16_lossy(&text[..length as usize])
                .trim()
                .replace(',', ".")
        };
        let fps: u32 = read(self.fps_box)
            .parse()
            .ok()
            .filter(|n| (1..=60).contains(n))
            .ok_or("Target FPS must be a whole number from 1 to 60.")?;
        let speed: f64 = read(self.speed_box)
            .parse()
            .ok()
            .filter(|n| (0.1..=3.0).contains(n))
            .ok_or("Speed must be between 0.1 and 3.0.")?;
        let rate: usize = read(self.cache_box)
            .parse()
            .ok()
            .filter(|n| (1..=30).contains(n))
            .ok_or("Cache Hz must be a whole number from 1 to 30.")?;

        self.tick();
        self.speed = speed;
        self.fps = fps;
        self.measured_fps = 0.0;
        self.samples_since = Instant::now();
        self.rendered = 0;
        if self.cache_rate != rate {
            self.cache_rate = rate;
            self.engine.enable_loop_cache(rate);
            self.render();
        }
        self.timer()?;
        InvalidateRect(self.hwnd, null(), 0);
        Ok(())
    }
    unsafe fn paint_surface(&mut self, hwnd: HWND, dc: HDC) {
        let mut r: RECT = zeroed();
        if GetClientRect(hwnd, &mut r) == 0 {
            return;
        }
        let cover = hwnd == self.desktop;
        let buffer = if cover {
            &mut self.desktop_buffer
        } else {
            &mut self.preview_buffer
        };
        // Build the complete surface offscreen, including its black margins. Only
        // one BitBlt reaches the visible DC, so no black intermediate frame appears.
        if buffer.present(
            dc,
            r.right,
            r.bottom,
            self.engine.pixels(),
            cover,
            self.frame_id,
        ) && self.last_presented != Some(self.frame_id)
        {
            self.last_presented = Some(self.frame_id);
            self.rendered += 1;
        }
    }
    unsafe fn set_scene(&mut self, index: usize) {
        if self.scene == index {
            return;
        }
        self.tick();
        if let Err(error) = self.engine.set_scene(index) {
            show_error(self.hwnd, &error);
            return;
        }
        self.scene = index;
        self.elapsed = 0.;
        self.last_tick = Instant::now();
        SendMessageW(self.scene_box, LB_SETCURSEL, index, 0);
        self.render();
        InvalidateRect(self.hwnd, null(), 0);
    }
    unsafe fn command(&mut self, id: usize, notification: usize) {
        match id {
            SCENE if notification == LBN_SELCHANGE as usize => {
                let index = SendMessageW(self.scene_box, LB_GETCURSEL, 0, 0);
                if index >= 0 && (index as usize) < SCENES.len() {
                    self.set_scene(index as usize);
                }
            }
            APPLY => {
                if let Err(err) = self.apply_diagnostics() {
                    show_error(self.hwnd, &err);
                }
            }
            DEBUG => {
                self.diagnostics = !self.diagnostics;
                self.layout();
            }
            STARTUP => {
                if let Err(err) = startup::set(!startup::enabled(), SCENES[self.scene].id) {
                    show_error(self.hwnd, &err);
                }
                self.label_startup();
            }
            PAUSE => {
                self.tick();
                self.paused = !self.paused;
                SetWindowTextW(
                    self.pause,
                    wide(if self.paused { "Play" } else { "Pause" }).as_ptr(),
                );
                if let Err(e) = self.timer() {
                    show_error(self.hwnd, &e);
                }
                InvalidateRect(self.hwnd, null(), 0);
            }
            RESTART => {
                self.elapsed = 0.;
                self.last_tick = Instant::now();
                self.render();
            }
            DESKTOP => {
                self.want_desktop = !self.want_desktop;
                if self.want_desktop {
                    if self.paused {
                        self.command(PAUSE, 0);
                    }
                    self.attach();
                } else if IsWindow(self.desktop) != 0 {
                    DestroyWindow(self.desktop);
                    self.desktop = null_mut();
                }
                SetWindowTextW(
                    self.desktop_button,
                    wide(if self.want_desktop {
                        "Stop wallpaper"
                    } else {
                        "Use as wallpaper"
                    })
                    .as_ptr(),
                );
                InvalidateRect(self.hwnd, null(), 0);
            }
            SHOW => {
                ShowWindow(self.hwnd, SW_RESTORE);
                SetForegroundWindow(self.hwnd);
            }
            QUIT => {
                DestroyWindow(self.hwnd);
            }
            n if n >= SCENE_MENU && n < SCENE_MENU + SCENES.len() => self.set_scene(n - SCENE_MENU),
            _ => {}
        }
    }
    unsafe fn add_tray(&mut self) {
        let mut d: NOTIFYICONDATAW = zeroed();
        d.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        d.hWnd = self.hwnd;
        d.uID = 1;
        d.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        d.uCallbackMessage = TRAY;
        d.hIcon = self.icon;
        let tip = wide("ASCII Wallpaper / Rust");
        d.szTip[..tip.len()].copy_from_slice(&tip);
        self.tray = Shell_NotifyIconW(NIM_ADD, &d) != 0;
    }
    unsafe fn tray_menu(&mut self) {
        let menu = CreatePopupMenu();
        let scenes = CreatePopupMenu();
        if menu.is_null() || scenes.is_null() {
            if !menu.is_null() {
                DestroyMenu(menu);
            }
            if !scenes.is_null() {
                DestroyMenu(scenes);
            }
            return;
        }
        AppendMenuW(menu, MF_STRING, SHOW, wide("Open controls").as_ptr());
        AppendMenuW(
            menu,
            MF_STRING,
            PAUSE,
            wide(if self.paused { "Resume" } else { "Pause" }).as_ptr(),
        );
        AppendMenuW(menu, MF_STRING, RESTART, wide("Restart").as_ptr());
        AppendMenuW(
            menu,
            MF_STRING,
            DESKTOP,
            wide(if self.want_desktop {
                "Stop wallpaper"
            } else {
                "Use as wallpaper"
            })
            .as_ptr(),
        );
        for (i, scene) in SCENES.iter().enumerate() {
            AppendMenuW(
                scenes,
                MF_STRING | if i == self.scene { MF_CHECKED } else { 0 },
                SCENE_MENU + i,
                wide(scene.title).as_ptr(),
            );
        }
        AppendMenuW(menu, MF_POPUP, scenes as usize, wide("Scenes").as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, QUIT, wide("Quit").as_ptr());
        let mut p: POINT = zeroed();
        GetCursorPos(&mut p);
        SetForegroundWindow(self.hwnd);
        let id = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            0,
            self.hwnd,
            null(),
        );
        PostMessageW(self.hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        if id > 0 {
            self.command(id as usize, 0);
        }
    }
    unsafe fn attach(&mut self) {
        let desktop = find_desktop(&mut self.shell_probed);
        if desktop.parent.is_null() {
            if IsWindow(self.desktop) != 0 {
                DestroyWindow(self.desktop);
            }
            self.desktop = null_mut();
            return;
        }
        if IsWindow(self.desktop) != 0 && GetAncestor(self.desktop, GA_PARENT) != desktop.parent {
            DestroyWindow(self.desktop);
            self.desktop = null_mut();
        }
        if IsWindow(self.desktop) == 0 {
            self.desktop = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE,
                wide("AsciiWallpaper.Rust.Surface").as_ptr(),
                wide("ASCII Rust Desktop").as_ptr(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            if self.desktop.is_null() {
                return;
            }
            SetWindowLongPtrW(self.desktop, GWL_STYLE, WS_CHILD as isize);
            SetParent(self.desktop, desktop.parent);
            if GetAncestor(self.desktop, GA_PARENT) != desktop.parent
                || SetLayeredWindowAttributes(self.desktop, 0, 255, LWA_ALPHA) == 0
            {
                DestroyWindow(self.desktop);
                self.desktop = null_mut();
                return;
            }
        }
        let mut r = RECT {
            left: GetSystemMetrics(SM_XVIRTUALSCREEN),
            top: GetSystemMetrics(SM_YVIRTUALSCREEN),
            right: 0,
            bottom: 0,
        };
        r.right = r.left + GetSystemMetrics(SM_CXVIRTUALSCREEN);
        r.bottom = r.top + GetSystemMetrics(SM_CYVIRTUALSCREEN);
        MapWindowPoints(
            null_mut(),
            desktop.parent,
            &mut r as *mut RECT as *mut POINT,
            2,
        );
        let after = if desktop.icons.is_null() {
            HWND_TOP
        } else {
            desktop.icons
        };
        SetWindowPos(
            self.desktop,
            after,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        SetWindowTextW(self.desktop_button, wide("Stop wallpaper").as_ptr());
    }
}

/// A persistent back buffer. GDI composition never touches a visible window until
/// the complete image is copied with one BitBlt. Storage changes only on resize.
struct Presentation {
    dc: HDC,
    bitmap: HBITMAP,
    original: HGDIOBJ,
    width: i32,
    height: i32,
    frame: Option<(u64, bool)>,
}
impl Presentation {
    fn new() -> Self {
        Self {
            dc: null_mut(),
            bitmap: null_mut(),
            original: null_mut(),
            width: 0,
            height: 0,
            frame: None,
        }
    }
    unsafe fn ensure(&mut self, width: i32, height: i32) -> bool {
        if width <= 0 || height <= 0 {
            return false;
        }
        if self.width == width && self.height == height && !self.bitmap.is_null() {
            return true;
        }
        let Some(bytes) = (width as usize)
            .checked_mul(height as usize)
            .and_then(|n| n.checked_mul(4))
        else {
            return false;
        };
        if self.dc.is_null() {
            self.dc = CreateCompatibleDC(null_mut());
        }
        if self.dc.is_null() {
            return false;
        }
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width;
        info.bmiHeader.biHeight = -height;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut bits = null_mut();
        let next = CreateDIBSection(self.dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if next.is_null() || bits.is_null() {
            if !next.is_null() {
                DeleteObject(next as _);
            }
            return false;
        }
        let previous = SelectObject(self.dc, next as _);
        if previous.is_null() || previous as isize == -1 {
            DeleteObject(next as _);
            return false;
        }
        if self.bitmap.is_null() {
            self.original = previous;
        } else {
            DeleteObject(self.bitmap as _);
        }
        self.bitmap = next;
        self.width = width;
        self.height = height;
        self.frame = None;
        // Margins remain black between frames; only the image area is overwritten.
        std::ptr::write_bytes(bits as *mut u8, 0, bytes);
        true
    }
    unsafe fn present(
        &mut self,
        target: HDC,
        width: i32,
        height: i32,
        pixels: &[u32],
        cover: bool,
        frame_id: u64,
    ) -> bool {
        if target.is_null() || !self.ensure(width, height) {
            return false;
        }
        if self.frame != Some((frame_id, cover)) {
            if present_pixels(self.dc, width, height, pixels, cover) <= 0 {
                return false;
            }
            self.frame = Some((frame_id, cover));
        }
        BitBlt(target, 0, 0, width, height, self.dc, 0, 0, SRCCOPY) != 0
    }
}
impl Drop for Presentation {
    fn drop(&mut self) {
        unsafe {
            if !self.dc.is_null() {
                if !self.original.is_null() {
                    SelectObject(self.dc, self.original);
                }
                if !self.bitmap.is_null() {
                    DeleteObject(self.bitmap as _);
                }
                DeleteDC(self.dc);
            }
        }
    }
}

// Presenting is separate from window lookup so its exact GDI path can be tested
// in a memory device context without opening or touching any application window.
unsafe fn present_pixels(dc: HDC, width: i32, height: i32, pixels: &[u32], cover: bool) -> i32 {
    if pixels.len() < 1920 * 1080 || width <= 0 || height <= 0 || dc.is_null() {
        return 0;
    }
    let sx = width as f64 / 1920.;
    let sy = height as f64 / 1080.;
    let scale = if cover { sx.max(sy) } else { sx.min(sy) };
    let w = (1920. * scale).round() as i32;
    let h = (1080. * scale).round() as i32;
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = 1920;
    info.bmiHeader.biHeight = -1080;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;
    SetStretchBltMode(dc, COLORONCOLOR);
    StretchDIBits(
        dc,
        (width - w) / 2,
        (height - h) / 2,
        w,
        h,
        0,
        0,
        1920,
        1080,
        pixels.as_ptr() as _,
        &info,
        DIB_RGB_COLORS,
        SRCCOPY,
    )
}

struct Desktop {
    parent: HWND,
    icons: HWND,
    pid: u32,
}
unsafe extern "system" fn find_worker(window: HWND, param: LPARAM) -> i32 {
    let desktop = &mut *(param as *mut Desktop);
    let mut pid = 0;
    GetWindowThreadProcessId(window, &mut pid);
    if pid != desktop.pid
        || FindWindowExW(
            window,
            null_mut(),
            wide("SHELLDLL_DefView").as_ptr(),
            null(),
        )
        .is_null()
    {
        return 1;
    }
    let mut worker = window;
    loop {
        worker = FindWindowExW(null_mut(), worker, wide("WorkerW").as_ptr(), null());
        if worker.is_null() {
            break;
        }
        GetWindowThreadProcessId(worker, &mut pid);
        if pid == desktop.pid
            && IsWindowVisible(worker) != 0
            && FindWindowExW(
                worker,
                null_mut(),
                wide("SHELLDLL_DefView").as_ptr(),
                null(),
            )
            .is_null()
        {
            let mut r: RECT = zeroed();
            if GetClientRect(worker, &mut r) != 0 && r.right > 0 && r.bottom > 0 {
                desktop.parent = worker;
                return 0;
            }
        }
    }
    1
}
unsafe fn find_desktop(probed: &mut HWND) -> Desktop {
    let mut desktop = Desktop {
        parent: null_mut(),
        icons: null_mut(),
        pid: 0,
    };
    let progman = FindWindowW(wide("Progman").as_ptr(), null());
    if progman.is_null() {
        *probed = null_mut();
        return desktop;
    }
    let raised = GetWindowLongPtrW(progman, GWL_EXSTYLE) & WS_EX_NOREDIRECTIONBITMAP as isize != 0;
    if *probed != progman {
        let mut ignored = 0;
        if SendMessageTimeoutW(
            progman,
            0x052c,
            if raised { 0xd } else { 0 },
            if raised { 1 } else { 0 },
            SMTO_ABORTIFHUNG,
            500,
            &mut ignored,
        ) != 0
        {
            *probed = progman;
        }
    }
    if raised {
        desktop.icons = FindWindowExW(
            progman,
            null_mut(),
            wide("SHELLDLL_DefView").as_ptr(),
            null(),
        );
        if !desktop.icons.is_null() {
            desktop.parent = progman;
        }
    } else {
        GetWindowThreadProcessId(progman, &mut desktop.pid);
        EnumWindows(Some(find_worker), &mut desktop as *mut Desktop as LPARAM);
    }
    desktop
}
unsafe fn show_error(hwnd: HWND, text: &str) {
    MessageBoxW(
        hwnd,
        wide(text).as_ptr(),
        wide("ASCII Wallpaper / Rust").as_ptr(),
        MB_OK | MB_ICONERROR,
    );
}

unsafe extern "system" fn procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_DESTROY {
        let main = APP.with(|slot| {
            slot.try_borrow()
                .ok()
                .and_then(|s| s.as_ref().map(|a| a.hwnd == hwnd))
                .unwrap_or(false)
        });
        // WM_DESTROY is frequently synchronous within an existing mutable borrow.
        // Main window class is distinct from preview and desktop surface classes.
        let mut class = [0u16; 80];
        GetClassNameW(hwnd, class.as_mut_ptr(), 80);
        if main || String::from_utf16_lossy(&class).starts_with(CONTROL_CLASS) {
            PostQuitMessage(0);
        }
        return 0;
    }
    let handled = APP.with(|slot| {
        let Ok(mut state) = slot.try_borrow_mut() else {
            if message == WM_PAINT {
                // Keep the invalid region pending until the outer borrow is released.
                // DefWindowProc would validate it without drawing our retained frame.
                return Some(0);
            }
            return None;
        };
        let a = state.as_mut()?;
        if message == a.taskbar_created && a.taskbar_created != 0 {
            a.add_tray();
            return Some(0);
        }
        match message {
            WM_ERASEBKGND => Some(1),
            WM_DRAWITEM if hwnd == a.hwnd && lparam != 0 => {
                a.draw_control(&*(lparam as *const DRAWITEMSTRUCT));
                Some(1)
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX if hwnd == a.hwnd => {
                SetTextColor(wparam as HDC, TEXT);
                SetBkColor(wparam as HDC, FIELD);
                Some(a.field_brush as isize)
            }
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                let dc = BeginPaint(hwnd, &mut ps);
                if hwnd == a.hwnd {
                    a.paint_controls(dc);
                } else {
                    a.paint_surface(hwnd, dc);
                }
                EndPaint(hwnd, &ps);
                Some(0)
            }
            WM_SIZE if hwnd == a.hwnd => {
                a.layout();
                Some(0)
            }
            WM_GETMINMAXINFO if hwnd == a.hwnd => {
                let info = &mut *(lparam as *mut MINMAXINFO);
                info.ptMinTrackSize = POINT {
                    x: a.px(870),
                    y: a.px(770),
                };
                Some(0)
            }
            WM_COMMAND if hwnd == a.hwnd => {
                a.command(wparam & 0xffff, (wparam >> 16) & 0xffff);
                Some(0)
            }
            WM_TIMER if hwnd == a.hwnd => {
                if wparam == FRAME {
                    a.tick();
                    if (IsWindowVisible(a.hwnd) != 0 && IsIconic(a.hwnd) == 0)
                        || IsWindow(a.desktop) != 0
                    {
                        a.render();
                    }
                } else if wparam == SHELL {
                    if a.want_desktop {
                        let attached = IsWindow(a.desktop) != 0;
                        a.attach();
                        if attached != (IsWindow(a.desktop) != 0) {
                            InvalidateRect(a.hwnd, null(), 0);
                        }
                    }
                    let seconds = a.samples_since.elapsed().as_secs_f64();
                    a.measured_fps = if a.paused {
                        0.0
                    } else {
                        a.rendered as f64 / seconds.max(0.001)
                    };
                    a.samples_since = Instant::now();
                    a.rendered = 0;
                    if a.diagnostics && IsWindowVisible(a.hwnd) != 0 {
                        let metrics = RECT {
                            left: a.px(24),
                            top: a.px(665),
                            right: a.px(302),
                            bottom: a.px(716),
                        };
                        InvalidateRect(a.hwnd, &metrics, 0);
                    }
                }
                Some(0)
            }
            WM_KEYDOWN if hwnd == a.hwnd => {
                match wparam as u32 {
                    0x20 => a.command(PAUSE, 0),
                    0x52 => a.command(RESTART, 0),
                    0x25 => a.set_scene((a.scene + SCENES.len() - 1) % SCENES.len()),
                    0x27 => a.set_scene((a.scene + 1) % SCENES.len()),
                    0x1b => {
                        PostMessageW(a.hwnd, WM_CLOSE, 0, 0);
                    }
                    _ => {}
                }
                Some(0)
            }
            WM_CLOSE if hwnd == a.hwnd => {
                if a.want_desktop && a.tray {
                    ShowWindow(a.hwnd, SW_HIDE);
                } else {
                    DestroyWindow(a.hwnd);
                }
                Some(0)
            }
            TRAY => {
                match lparam as u32 {
                    WM_LBUTTONDBLCLK => a.command(SHOW, 0),
                    WM_RBUTTONUP => a.tray_menu(),
                    _ => {}
                }
                Some(0)
            }
            _ => None,
        }
    });
    handled.unwrap_or_else(|| DefWindowProcW(hwnd, message, wparam, lparam))
}

/// Starts an isolated Rust player. Desktop attachment requires explicit opt-in.
pub fn run(scene: usize, desktop: bool, background: bool, paused: bool) -> Result<(), String> {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let existing = FindWindowW(wide(CONTROL_CLASS).as_ptr(), null());
        if !existing.is_null() {
            if !background {
                ShowWindow(existing, SW_RESTORE);
                SetForegroundWindow(existing);
            }
            return Ok(());
        }
        let instance = GetModuleHandleW(null());
        let mut icon = LoadIconW(instance, 101usize as *const u16);
        if icon.is_null() {
            icon = LoadIconW(null_mut(), IDI_APPLICATION);
        }
        for class in [CONTROL_CLASS, "AsciiWallpaper.Rust.Surface"] {
            let mut wc: WNDCLASSW = zeroed();
            wc.lpfnWndProc = Some(procedure);
            wc.hInstance = instance;
            wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
            wc.hIcon = icon;
            // The UTF-16 class string must outlive RegisterClassW.
            let name = wide(class);
            wc.lpszClassName = name.as_ptr();
            if RegisterClassW(&wc) == 0 {
                return Err(format!("Window registration failed ({})", GetLastError()));
            }
        }
        let mut engine = Engine::new(scene)?;
        engine.enable_loop_cache(30);
        let hwnd = CreateWindowExW(
            0,
            wide(CONTROL_CLASS).as_ptr(),
            wide("ASCII Wallpaper").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1240,
            800,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return Err(format!("Window creation failed ({})", GetLastError()));
        }
        let dark: i32 = 1;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&dark as *const i32).cast(),
            4,
        );
        APP.with(|slot| {
            *slot.borrow_mut() = Some(App {
                engine,
                scene,
                hwnd,
                preview: null_mut(),
                desktop: null_mut(),
                scene_box: null_mut(),
                speed_box: null_mut(),
                fps_box: null_mut(),
                cache_box: null_mut(),
                startup_button: null_mut(),
                pause: null_mut(),
                desktop_button: null_mut(),
                font: null_mut(),
                heading: null_mut(),
                brush: CreateSolidBrush(BG),
                field_brush: CreateSolidBrush(FIELD),
                icon,
                dpi: 1.,
                speed: 1.,
                fps: 15,
                elapsed: 0.,
                last_tick: Instant::now(),
                paused,
                want_desktop: desktop,
                tray: false,
                shell_probed: null_mut(),
                taskbar_created: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
                frame_ms: 0.,
                rendered: 0,
                frame_id: 0,
                last_presented: None,
                samples_since: Instant::now(),
                measured_fps: 0.,
                cache_rate: 30,
                diagnostics: true,
                preview_buffer: Presentation::new(),
                desktop_buffer: Presentation::new(),
            })
        });
        let setup = APP.with(|slot| slot.borrow_mut().as_mut().unwrap().setup());
        if let Err(e) = setup {
            show_error(hwnd, &e);
            DestroyWindow(hwnd);
            APP.with(|slot| {
                slot.borrow_mut().take();
            });
            return Err(e);
        }
        let tray_ready = APP.with(|slot| slot.borrow().as_ref().is_some_and(|app| app.tray));
        if !background || !tray_ready {
            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
        }
        let mut msg: MSG = zeroed();
        let outcome = loop {
            let n = GetMessageW(&mut msg, null_mut(), 0, 0);
            if n == 0 {
                break Ok(());
            }
            if n < 0 {
                break Err(format!("Message loop failed ({})", GetLastError()));
            }
            // Handle global player shortcuts before child controls consume them.
            let shortcut =
                msg.message == WM_KEYDOWN && matches!(msg.wParam as u32, 0x20 | 0x52 | 0x1b);
            if shortcut {
                SendMessageW(hwnd, WM_KEYDOWN, msg.wParam, msg.lParam);
            } else if !(WM_KEYFIRST..=WM_KEYLAST).contains(&msg.message)
                || IsDialogMessageW(hwnd, &msg) == 0
            {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        };
        APP.with(|slot| {
            slot.borrow_mut().take();
        });
        outcome
    }
}

#[cfg(test)]
mod presentation_tests {
    use super::*;

    #[test]
    fn buffered_frame_and_margins_reach_offscreen_gdi_surface() {
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            assert!(!dc.is_null());
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = 800;
            info.bmiHeader.biHeight = -600;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            assert!(!bitmap.is_null());
            let old = SelectObject(dc, bitmap as _);
            let mut buffer = Presentation::new();
            let mut source = vec![0xff2387d1; 1920 * 1080];
            let first_ok = buffer.present(dc, 800, 600, &source, false, 0);
            let retained = buffer.bitmap;
            GdiFlush();
            let first = {
                let result = std::slice::from_raw_parts(bits as *const u32, 800 * 600);
                (
                    result[0] & 0xffffff,
                    result[300 * 800 + 400] & 0xffffff,
                    result[800 * 600 - 1] & 0xffffff,
                )
            };
            source.fill(0xffd18723);
            let second_ok = buffer.present(dc, 800, 600, &source, false, 1);
            GdiFlush();
            let second = {
                let result = std::slice::from_raw_parts(bits as *const u32, 800 * 600);
                (
                    result[0] & 0xffffff,
                    result[300 * 800 + 400] & 0xffffff,
                    result[800 * 600 - 1] & 0xffffff,
                )
            };
            let reused = retained == buffer.bitmap;
            SelectObject(dc, old);
            DeleteObject(bitmap as _);
            DeleteDC(dc);
            assert!(first_ok && second_ok, "Buffered GDI transfer failed");
            assert!(reused, "Back buffer must be retained between frames");
            assert_eq!(first, (0, 0x2387d1, 0));
            assert_eq!(second, (0, 0xd18723, 0));
        }
    }
}
