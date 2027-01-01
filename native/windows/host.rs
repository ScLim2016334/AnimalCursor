//! Win32 host for the shared Rust animation, motion and wgpu renderer.
//! Only the event loop owns mutable app state. A Win32 callback can reenter
//! during a window move or a menu, so callbacks just enqueue commands.
#[path = "calls.rs"]
mod calls;
#[path = "food.rs"]
mod food;
use super::scale::{Scale, BYTES};
use animalcursor::activity;
use animalcursor::{
    animation::{Player, Pose, CLIPS, PETS},
    motion::{HorizontalShake, Motion, Point, Rect, PET_SIZES},
    Renderer,
};
use std::{
    mem::{size_of, zeroed},
    os::windows::ffi::OsStrExt,
    ptr::{null, null_mut},
    sync::OnceLock,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::*},
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};

const TITLE: &str = "AnimalCursor 3D";
const TRAY: u32 = WM_APP + 1;
const MENU: u32 = WM_APP + 2;
const REFRESH: u32 = WM_APP + 3;
const READD: u32 = WM_APP + 4;
const REST: usize = 1;
const NEXT: usize = 2;
const HIDE: usize = 3;
const QUIT: usize = 4;
const SPRITES: usize = 5;
const PICK: usize = 6;
const FOLLOW: usize = 7;
const PLAY: usize = 8;
const FEED: usize = 9;
const CALLS: usize = 10;
const PREVIEW_CALL: usize = 11;
const HOTKEYS: [(usize, VIRTUAL_KEY); 3] = [(REST, VK_P), (NEXT, VK_N), (PICK, VK_M)];
const PET: usize = 100;
const CLIP: usize = 200;
const PET_SIZE: usize = 300;

fn size_preference() -> Option<std::path::PathBuf> {
    let root = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    root.is_absolute()
        .then(|| root.join("AnimalCursor").join("size-percent.txt"))
}
static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn failed(action: &str) -> String {
    format!("{action}: {}", std::io::Error::last_os_error())
}

pub fn alert(text: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(text).as_ptr(),
            wide(TITLE).as_ptr(),
            MB_ICONERROR,
        );
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let event = match message {
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as isize,
        TRAY if matches!(l as u32, WM_LBUTTONUP | WM_RBUTTONUP) => MENU,
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_DPICHANGED => REFRESH,
        WM_CLOSE => {
            PostQuitMessage(0);
            return 0;
        }
        m if m != 0 && TASKBAR_CREATED.get() == Some(&m) => READD,
        _ => return DefWindowProcW(hwnd, message, w, l),
    };
    PostMessageW(hwnd, event, 0, 0);
    0
}

// A reusable top-down BGRA device-independent bitmap. UpdateLayeredWindow
// takes premultiplied pixels and handles both compositing and alpha hit tests.
struct Bitmap {
    dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
    bits: *mut u8,
    size: i32,
    scale: Scale,
}

impl Bitmap {
    unsafe fn dib(size: i32, dc: HDC) -> Result<(HBITMAP, *mut u8), String> {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = size;
        info.bmiHeader.biHeight = -size;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() {
            return Err(failed("CreateDIBSection"));
        }
        Ok((bitmap, bits.cast()))
    }

    unsafe fn new(size: i32) -> Result<Self, String> {
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return Err(failed("CreateCompatibleDC"));
        }
        let (bitmap, bits) = Self::dib(size, dc).inspect_err(|_| {
            DeleteDC(dc);
        })?;
        let previous = SelectObject(dc, bitmap);
        if previous.is_null() {
            DeleteObject(bitmap);
            DeleteDC(dc);
            return Err(failed("SelectObject"));
        }
        Ok(Self {
            dc,
            bitmap,
            previous,
            bits,
            size,
            scale: Scale::new(size as usize),
        })
    }

    unsafe fn update(&mut self, pixels: &[u8]) {
        // GDI may batch an earlier blit from this DIB. Finish it before writing.
        GdiFlush();
        self.scale.apply(
            pixels,
            std::slice::from_raw_parts_mut(self.bits, (self.size * self.size * 4) as usize),
        );
    }

    unsafe fn present(&self, hwnd: HWND, center: POINT) -> Result<(), String> {
        let origin = POINT {
            x: center.x - self.size / 2,
            y: center.y - self.size / 2,
        };
        let size = SIZE {
            cx: self.size,
            cy: self.size,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        if UpdateLayeredWindow(
            hwnd,
            null_mut(),
            &origin,
            &size,
            self.dc,
            &POINT { x: 0, y: 0 },
            0,
            &blend,
            ULW_ALPHA,
        ) == 0
        {
            return Err(failed("UpdateLayeredWindow"));
        }
        Ok(())
    }

    unsafe fn tray_icon(pixels: &[u8]) -> Result<HICON, String> {
        let mut icon = Self::new(32)?;
        icon.update(pixels);
        // CreateIconIndirect copies both bitmaps. Deselect them first.
        SelectObject(icon.dc, icon.previous);
        let mask = CreateBitmap(32, 32, 1, 1, [0u8; 128].as_ptr().cast());
        if mask.is_null() {
            return Err(failed("CreateBitmap"));
        }
        let handle = CreateIconIndirect(&ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask,
            hbmColor: icon.bitmap,
        });
        DeleteObject(mask);
        if handle.is_null() {
            return Err(failed("CreateIconIndirect"));
        }
        Ok(handle)
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

// The system borrows menu bitmaps until DestroyMenu. Keep only one set of
// scaled portraits and no extra DC, full-size image or animation per animal.
struct Portrait(HBITMAP);

impl Drop for Portrait {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.0);
        }
    }
}

#[derive(Default)]
struct Portraits {
    side: i32,
    images: Vec<Portrait>,
}

impl Portraits {
    unsafe fn prepare(
        &mut self,
        renderer: &mut Renderer,
        pixels: &mut [u8],
        display: Display,
    ) -> Result<(), String> {
        let side = (52. * display.scale).round() as i32;
        if self.side == side && self.images.len() == PETS.len() {
            return Ok(());
        }
        let scale = Scale::new(side as usize);
        let mut images = Vec::with_capacity(PETS.len());
        let pose = Pose {
            heading: 0.42,
            ..Pose::default()
        };
        for i in 0..PETS.len() {
            renderer.pixels(i, &pose, pixels)?;
            let (bitmap, bits) = Bitmap::dib(side, null_mut())?;
            images.push(Portrait(bitmap));
            scale.apply(
                pixels,
                std::slice::from_raw_parts_mut(bits, (side * side * 4) as usize),
            );
        }
        *self = Self { side, images };
        Ok(())
    }

    // Native menu tracking gives us keyboard navigation, type-to-select,
    // cancellation with Escape and automatic placement at monitor edges.
    unsafe fn menu(&self, selected: usize) -> HMENU {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return menu;
        }
        for (i, (_, title)) in PETS.iter().enumerate() {
            let mut flags = if i == selected { MF_CHECKED } else { MF_STRING };
            if i == PETS.len().div_ceil(2) {
                flags |= MF_MENUBREAK;
            }
            let id = PET + i;
            if AppendMenuW(menu, flags, id, wide(title).as_ptr()) == 0 {
                DestroyMenu(menu);
                return null_mut();
            }
            if let Some(portrait) = self.images.get(i) {
                let mut item: MENUITEMINFOW = zeroed();
                item.cbSize = size_of::<MENUITEMINFOW>() as u32;
                item.fMask = MIIM_BITMAP;
                item.hbmpItem = portrait.0;
                SetMenuItemInfoW(menu, id as u32, 0, &item);
            }
        }
        menu
    }
}

#[derive(Clone, Copy)]
struct Display {
    monitor: HMONITOR,
    frame: Rect,
    scale: f64,
}

impl Display {
    unsafe fn at(p: POINT) -> Result<Self, String> {
        let monitor = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return Err(failed("GetMonitorInfoW"));
        }
        let (mut x, mut y) = (96, 96);
        let scale = if GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) == 0 && x > 0 {
            x as f64 / 96.0
        } else {
            1.0
        };
        let r = info.rcWork;
        let frame = Rect {
            x: r.left as f64 / scale,
            y: r.top as f64 / scale,
            width: (r.right - r.left) as f64 / scale,
            height: (r.bottom - r.top) as f64 / scale,
        };
        Ok(Self {
            monitor,
            frame,
            scale,
        })
    }
    fn points(self, p: POINT) -> Point {
        Point {
            x: p.x as f64 / self.scale,
            y: p.y as f64 / self.scale,
        }
    }
    fn pixels(self, p: Point) -> POINT {
        POINT {
            x: (p.x * self.scale).round() as i32,
            y: (p.y * self.scale).round() as i32,
        }
    }
}

unsafe fn cursor() -> Option<POINT> {
    let mut p = zeroed();
    (GetCursorPos(&mut p) != 0).then_some(p)
}

struct Window {
    hwnd: HWND,
    timer: HANDLE,
    tray: NOTIFYICONDATAW,
    hotkeys: [bool; HOTKEYS.len()],
}

impl Window {
    unsafe fn new(smoke: bool) -> Result<Self, String> {
        let instance = GetModuleHandleW(null());
        let class = wide("AnimalCursorOverlay");
        let mut wc: WNDCLASSW = zeroed();
        wc.hInstance = instance;
        wc.lpfnWndProc = Some(wnd_proc);
        wc.lpszClassName = class.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_HAND);
        if RegisterClassW(&wc) == 0 {
            return Err(failed("RegisterClassW"));
        }
        TASKBAR_CREATED.get_or_init(|| RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_TRANSPARENT,
            class.as_ptr(),
            wide(TITLE).as_ptr(),
            WS_POPUP,
            0,
            0,
            128,
            128,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return Err(failed("CreateWindowExW"));
        }
        let mut tray: NOTIFYICONDATAW = zeroed();
        tray.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        tray.hWnd = hwnd;
        tray.uID = 1;
        tray.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        tray.uCallbackMessage = TRAY;
        let mut window = Self {
            hwnd,
            timer: null_mut(),
            tray,
            hotkeys: [false; HOTKEYS.len()],
        };
        // Request a high-resolution timer for this process only. Older Windows
        // builds still work via a regular waitable timer.
        for flags in [CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, 0] {
            window.timer = CreateWaitableTimerExW(null(), null(), flags, TIMER_ALL_ACCESS);
            if !window.timer.is_null() {
                break;
            }
        }
        if window.timer.is_null() {
            return Err(failed("CreateWaitableTimerExW"));
        }
        if !smoke {
            for (i, &(id, key)) in HOTKEYS.iter().enumerate() {
                window.hotkeys[i] = RegisterHotKey(
                    hwnd,
                    id as i32,
                    MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
                    key as u32,
                ) != 0;
            }
        }
        Ok(window)
    }

    unsafe fn update_tray(&mut self, pet: usize, state: &str, add: bool) -> Result<(), String> {
        let tip = wide(&format!("{TITLE} · {} · {state}", PETS[pet].1));
        self.tray.szTip[..tip.len()].copy_from_slice(&tip);
        let mode = if add { NIM_ADD } else { NIM_MODIFY };
        if Shell_NotifyIconW(mode, &self.tray) == 0 && Shell_NotifyIconW(NIM_ADD, &self.tray) == 0 {
            return Err("Windows could not display the AnimalCursor tray icon.".into());
        }
        Ok(())
    }

    unsafe fn wait(&self, delay: Option<Duration>) -> Result<(), String> {
        let count = if let Some(delay) = delay {
            let due = -((delay.as_nanos() / 100).max(1) as i64);
            if SetWaitableTimer(self.timer, &due, 0, None, null(), 0) == 0 {
                return Err(failed("SetWaitableTimer"));
            }
            1
        } else {
            0
        };
        if MsgWaitForMultipleObjectsEx(
            count,
            &self.timer,
            INFINITE,
            QS_ALLINPUT,
            MWMO_INPUTAVAILABLE,
        ) == WAIT_FAILED
        {
            return Err(failed("MsgWaitForMultipleObjectsEx"));
        }
        Ok(())
    }

    unsafe fn menu(
        &self,
        p: POINT,
        picker: HMENU,
        paused: bool,
        parked: bool,
        percent: u16,
        mode: i32,
        sound: bool,
        pet: usize,
    ) -> usize {
        let menu = CreatePopupMenu();
        let actions = CreatePopupMenu();
        let sizes = CreatePopupMenu();
        if menu.is_null() || actions.is_null() || sizes.is_null() {
            if !sizes.is_null() {
                DestroyMenu(sizes);
            }
            DestroyMenu(picker);
            if !menu.is_null() {
                DestroyMenu(menu);
            }
            if !actions.is_null() {
                DestroyMenu(actions);
            }
            return 0;
        }
        let item = |id, title: &str, flags| {
            AppendMenuW(menu, flags, id, wide(title).as_ptr());
        };
        let hotkey = |title: &str, key: &str, active: bool| {
            if active {
                format!("{title}\tCtrl+Shift+{key}")
            } else {
                title.to_owned()
            }
        };
        item(
            REST,
            &hotkey(
                if paused || parked {
                    "Resume following"
                } else {
                    "Rest here"
                },
                "P",
                self.hotkeys[0],
            ),
            0,
        );
        let check = |v: bool| if v { MF_CHECKED } else { MF_STRING };
        item(
            FOLLOW,
            "Follow cursor",
            check(!parked && mode <= activity::RETURN),
        );
        item(PLAY, "Self-play", check(mode == activity::PLAY));
        item(
            FEED,
            &format!("Feeding  {}  ·  Hold pointer still", activity::FOOD[pet]),
            check(mode == activity::FEED),
        );
        item(PREVIEW_CALL, "Preview animal call", 0);
        item(CALLS, "Animal calls on volume change", check(sound));
        item(HIDE, if paused { "Show pet" } else { "Pause and hide" }, 0);
        item(0, "", MF_SEPARATOR);
        item(
            picker as usize,
            &hotkey("Choose an animal", "M", self.hotkeys[2]),
            MF_POPUP,
        );
        item(NEXT, &hotkey("Next animal", "N", self.hotkeys[1]), 0);
        item(0, "", MF_SEPARATOR);
        for (i, &size) in PET_SIZES.iter().enumerate() {
            let flags = if size == percent {
                MF_CHECKED
            } else {
                MF_STRING
            };
            let label = if size == 100 {
                "100% (Default)".to_owned()
            } else {
                format!("{size}%")
            };
            AppendMenuW(sizes, flags, PET_SIZE + i, wide(&label).as_ptr());
        }
        item(sizes as usize, "Animal size", MF_POPUP);
        for (i, (_, title, _)) in CLIPS.iter().enumerate() {
            AppendMenuW(actions, MF_STRING, CLIP + i, wide(title).as_ptr());
        }
        item(actions as usize, "Animations", MF_POPUP);
        item(SPRITES, "Open sprite sheet…", 0);
        item(0, "", MF_SEPARATOR);
        item(QUIT, "Quit AnimalCursor", 0);
        self.track(menu, p)
    }

    unsafe fn track(&self, menu: HMENU, p: POINT) -> usize {
        SetForegroundWindow(self.hwnd);
        let id = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            0,
            self.hwnd,
            null(),
        );
        PostMessageW(self.hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        id as usize
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            for (i, &registered) in self.hotkeys.iter().enumerate() {
                if registered {
                    UnregisterHotKey(self.hwnd, HOTKEYS[i].0 as i32);
                }
            }
            if !self.tray.hIcon.is_null() {
                Shell_NotifyIconW(NIM_DELETE, &self.tray);
                DestroyIcon(self.tray.hIcon);
            }
            if !self.timer.is_null() {
                CloseHandle(self.timer);
            }
            DestroyWindow(self.hwnd);
        }
    }
}

struct App {
    window: Window,
    renderer: Renderer,
    pixels: Vec<u8>,
    bitmap: Bitmap,
    portraits: Portraits,
    display: Display,
    motion: Motion,
    mode: i32,
    behavior: activity::Activity,
    treat: Option<food::Treat>,
    calls: calls::Calls,
    sound: bool,
    player: Player,
    shake: HorizontalShake,
    pet: usize,
    paused: bool,
    parked: bool,
    grab: Option<Point>,
    clip: Option<usize>,
    serial: u64,
    clip_end: f64,
    last_render: f64,
    last_heading: f64,
    last_center: Option<(i32, i32)>,
}

impl App {
    unsafe fn new(smoke: bool) -> Result<Self, String> {
        let renderer = Renderer::offscreen()?;
        let window = Window::new(smoke)?;
        let display = Display::at(cursor().unwrap_or(POINT { x: 0, y: 0 }))?;
        let mut motion = Motion::default();
        if !smoke {
            if let Some(percent) = size_preference()
                .and_then(|path| std::fs::read_to_string(path).ok())
                .and_then(|s| s.trim().parse().ok())
            {
                motion.set_size(percent);
            }
        }
        let bitmap = Bitmap::new(motion.pixel_side(display.scale))?;
        Ok(Self {
            window,
            renderer,
            pixels: vec![0; BYTES],
            bitmap,
            portraits: Portraits::default(),
            display,
            motion,
            mode: activity::FOLLOW,
            behavior: Default::default(),
            treat: None,
            calls: Default::default(),
            sound: !size_preference().is_some_and(|p| p.with_file_name("mute-calls").exists()),
            player: Player::default(),
            shake: HorizontalShake::default(),
            pet: 0,
            paused: false,
            parked: false,
            grab: None,
            clip: None,
            serial: 0,
            clip_end: 0.,
            last_render: f64::NEG_INFINITY,
            last_heading: 0.,
            last_center: None,
        })
    }

    unsafe fn show_menu(&mut self, picker_only: bool) -> usize {
        let Some(p) = cursor() else { return 0 };
        let display = Display::at(p).unwrap_or(self.display);
        if let Err(e) = self
            .portraits
            .prepare(&mut self.renderer, &mut self.pixels, display)
        {
            // A failed thumbnail allocation must leave the text menu available.
            eprintln!("Could not update pet portraits: {e}");
        }
        let picker = self.portraits.menu(self.pet);
        if picker.is_null() {
            return 0;
        }
        if picker_only {
            self.window.track(picker, p)
        } else {
            self.window.menu(
                p,
                picker,
                self.paused,
                self.parked,
                self.motion.size_percent(),
                self.mode,
                self.sound,
                self.pet,
            )
        }
    }

    unsafe fn tray(&mut self, redraw: bool, add: bool) -> Result<(), String> {
        if redraw {
            self.renderer.pixels(
                self.pet,
                &Pose {
                    heading: 0.45,
                    ..Pose::default()
                },
                &mut self.pixels,
            )?;
            let icon = Bitmap::tray_icon(&self.pixels)?;
            let previous = std::mem::replace(&mut self.window.tray.hIcon, icon);
            if !previous.is_null() {
                DestroyIcon(previous);
            }
        }
        let state = if self.paused {
            "Hidden"
        } else if self.parked {
            "Resting · Drag to move"
        } else if self.mode == activity::PLAY {
            "Self-play"
        } else if self.mode == activity::FEED {
            "Feeding · Hold the pointer still"
        } else {
            "Following"
        };
        self.window.update_tray(self.pet, state, add)
    }

    fn play(&mut self, index: usize, t: f64) {
        let (name, _, duration) = CLIPS[index];
        self.clip = Some(index);
        self.clip_end = t + duration * animalcursor::animation::cycles(name) + 2. / 60.;
        self.serial += 1;
        self.last_render = f64::NEG_INFINITY;
    }

    unsafe fn sync_style(&mut self) {
        self.shake = HorizontalShake::default();
        self.clip = None;
        self.last_render = f64::NEG_INFINITY;
        self.last_center = None;
        self.end_drag();
        let hwnd = self.window.hwnd;
        let mut style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if self.parked && !self.paused {
            style &= !WS_EX_TRANSPARENT;
        } else {
            style |= WS_EX_TRANSPARENT;
        }
        SetWindowLongW(hwnd, GWL_EXSTYLE, style as i32);
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
        if self.paused {
            ShowWindow(hwnd, SW_HIDE);
        }
    }

    unsafe fn command(&mut self, id: usize, t: f64) -> Result<(), String> {
        match id {
            REST | FOLLOW | PLAY | FEED => {
                self.parked = id == REST && !self.parked && !self.paused;
                self.mode = match id {
                    PLAY => activity::PLAY,
                    FEED => activity::FEED,
                    _ if self.parked => activity::FOLLOW,
                    _ => activity::RETURN,
                };
                self.behavior.reset(self.mode);
                self.treat = None;
                self.paused = false;
                self.sync_style();
            }
            PREVIEW_CALL => {
                self.calls.play(t, self.pet, true);
                return Ok(());
            }
            CALLS => {
                self.sound = !self.sound;
                self.calls.silence();
                if let Some(p) = size_preference().map(|p| p.with_file_name("mute-calls")) {
                    let saved = if self.sound {
                        !p.exists() || std::fs::remove_file(&p).is_ok()
                    } else {
                        std::fs::create_dir_all(p.parent().unwrap())
                            .and_then(|_| std::fs::write(&p, "muted"))
                            .is_ok()
                    };
                    if !saved {
                        alert("Could not save the animal call setting.");
                    }
                }
            }
            HIDE => {
                self.paused = !self.paused;
                self.calls.silence();
                self.treat = None;
                if !self.paused && !self.parked && self.mode == activity::FOLLOW {
                    self.motion.restart();
                }
                self.sync_style();
            }
            QUIT => {
                PostQuitMessage(0);
                return Ok(());
            }
            SPRITES => {
                if let Err(e) = open_sprites(self.window.hwnd) {
                    alert(&e);
                }
                return Ok(());
            }
            NEXT => self.pet = (self.pet + 1) % PETS.len(),
            v if (PET..PET + PETS.len()).contains(&v) => self.pet = v - PET,
            v if (PET_SIZE..PET_SIZE + PET_SIZES.len()).contains(&v) => {
                let percent = PET_SIZES[v - PET_SIZE];
                self.resize_pet(percent)?;
                if let Some(path) = size_preference() {
                    if std::fs::create_dir_all(path.parent().unwrap())
                        .and_then(|_| std::fs::write(path, percent.to_string()))
                        .is_err()
                    {
                        alert("Animal size changed, but Windows could not save it for next time.");
                    }
                }
            }
            v if (CLIP..CLIP + CLIPS.len()).contains(&v) => {
                if self.paused {
                    self.paused = false;
                    if !self.parked && self.mode == activity::FOLLOW {
                        self.motion.restart();
                    }
                    self.sync_style();
                }
                self.play(v - CLIP, t);
            }
            _ => return Ok(()),
        }
        self.last_render = f64::NEG_INFINITY;
        self.tray(id == NEXT || (PET..PET + PETS.len()).contains(&id), false)
    }

    unsafe fn resize_pet(&mut self, percent: u16) -> Result<(), String> {
        self.motion.set_size(percent);
        self.resize_bitmap()?;
        if self.parked {
            self.motion
                .move_resting_pet(self.motion.center, self.display.frame);
        }
        Ok(())
    }

    unsafe fn resize_bitmap(&mut self) -> Result<(), String> {
        let size = self.motion.pixel_side(self.display.scale);
        if self.bitmap.size != size {
            self.bitmap = Bitmap::new(size)?;
            self.last_render = f64::NEG_INFINITY;
        }
        Ok(())
    }

    unsafe fn monitor(&mut self, p: POINT, refresh: bool) -> Result<(), String> {
        if refresh || MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST) != self.display.monitor {
            self.display = Display::at(p)?;
            self.shake = HorizontalShake::default();
            self.last_render = f64::NEG_INFINITY;
            self.resize_bitmap()?;
        }
        Ok(())
    }

    unsafe fn begin_drag(&mut self, p: POINT) {
        if self.parked && !self.paused {
            let p = self.display.points(p);
            self.grab = Some(Point {
                x: p.x - self.motion.center.x,
                y: p.y - self.motion.center.y,
            });
            SetCapture(self.window.hwnd);
        }
    }

    unsafe fn drag(&mut self, p: POINT) -> Result<(), String> {
        if let Some(offset) = self.grab {
            self.monitor(p, false)?;
            let p = self.display.points(p);
            self.motion.move_resting_pet(
                Point {
                    x: p.x - offset.x,
                    y: p.y - offset.y,
                },
                self.display.frame,
            );
        }
        Ok(())
    }

    unsafe fn end_drag(&mut self) {
        if self.grab.take().is_some() && GetCapture() == self.window.hwnd {
            ReleaseCapture();
        }
    }

    unsafe fn tick(&mut self, t: f64) -> Result<Duration, String> {
        let fast = Duration::from_secs_f64(1. / 60.);
        if self.sound {
            self.calls.poll(t, self.pet);
        }
        let pose = if self.parked {
            if self.grab.is_some() {
                if let Some(p) = cursor() {
                    self.drag(p)?;
                }
                if GetAsyncKeyState(VK_LBUTTON as i32) >= 0 {
                    self.end_drag();
                }
            }
            self.motion.settle(t)
        } else if self.mode != activity::FOLLOW {
            let Some(mouse) = cursor() else {
                return Ok(Duration::from_millis(250));
            };
            if self.mode != activity::PLAY && !self.behavior.chasing() {
                let previous = self.display;
                self.monitor(mouse, false)?;
                if self.display.monitor != previous.monitor {
                    self.motion.center = self.display.points(previous.pixels(self.motion.center));
                }
            }
            let g = self.behavior.tick(
                t,
                self.pet,
                self.motion.center,
                self.display.points(mouse),
                self.display.frame,
                self.motion.size_percent() as f64 / 100.,
            );
            self.mode = g.mode;
            food::Treat::show(&mut self.treat, self.pet, self.display, g)?;
            if g.clip >= 0 {
                self.play(g.clip as usize, t);
            }
            self.motion.guided(t, self.display.frame, g)
        } else {
            // GetCursorPos may be unavailable on a locked desktop.
            let Some(p) = cursor() else {
                return Ok(Duration::from_millis(250));
            };
            self.monitor(p, false)?;
            let p = self.display.points(p);
            if self.shake.sample(p, t) {
                if let Some(i) = CLIPS.iter().position(|c| c.0 == "roll") {
                    self.play(i, t);
                }
            }
            let pressed = [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON]
                .iter()
                .any(|&key| GetAsyncKeyState(key as i32) < 0);
            self.motion.step(t, p, pressed, self.display.frame)
        };
        if t >= self.clip_end {
            self.clip = None;
        }
        let moving = pose.run >= 0.015
            || pose.tap > 0.
            || (pose.heading - self.last_heading).abs() > 0.008
            || (0.015..0.985).contains(&pose.rest)
            || self.clip.is_some();
        let interval = if pose.sleep { 0.10 } else { 0.05 };
        let center = self.display.pixels(self.motion.center);
        let hwnd = self.window.hwnd;
        if moving || t - self.last_render >= interval - 0.001 {
            let frame = self.player.sample(pose, self.clip, self.serial);
            self.renderer.pixels(self.pet, &frame, &mut self.pixels)?;
            self.bitmap.update(&self.pixels);
            self.bitmap.present(hwnd, center)?;
            self.last_heading = pose.heading;
            self.last_render = t;
        } else if self.last_center != Some((center.x, center.y)) {
            let half = self.bitmap.size / 2;
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                center.x - half,
                center.y - half,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOSIZE,
            );
        }
        if self.last_center.is_none() {
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        self.last_center = Some((center.x, center.y));
        if self.parked && self.grab.is_none() && pose.rest > 0.995 && !moving {
            Ok(Duration::from_millis(100))
        } else {
            Ok(fast)
        }
    }

    unsafe fn smoke_test(&mut self) -> Result<(), String> {
        // Submit each 3D model through the actual GPU and layered-window path
        // while hidden, without registering global keys or manipulating input.
        let p = self.display.frame;
        let center = Point {
            x: p.x + p.width / 2.,
            y: p.y + p.height / 2.,
        };
        let pose = self.motion.step(0.1, center, false, p);
        for i in 0..PETS.len() {
            self.renderer.pixels(i, &pose, &mut self.pixels)?;
            if self.pixels[3] != 0
                || !self.pixels.chunks_exact(4).any(|px| px[3] == 255)
                || self
                    .pixels
                    .chunks_exact(4)
                    .any(|px| px[..3].iter().any(|&v| v > px[3]))
            {
                return Err(format!("Bad premultiplied pixels for {}", PETS[i].1));
            }
            self.bitmap.update(&self.pixels);
            self.bitmap
                .present(self.window.hwnd, self.display.pixels(center))?;
            let icon = Bitmap::tray_icon(&self.pixels)?;
            DestroyIcon(icon);
        }
        self.parked = true;
        self.sync_style();
        self.motion.settle(0.2);
        self.motion.move_resting_pet(center, p);
        for percent in PET_SIZES.into_iter().chain([100]) {
            self.resize_pet(percent)?;
            if self.bitmap.size != self.motion.pixel_side(self.display.scale)
                || self.motion.center != center
            {
                return Err("Animal size or resting position mismatch".into());
            }
            self.bitmap.update(&self.pixels);
            self.bitmap
                .present(self.window.hwnd, self.display.pixels(center))?;
        }
        let before = self.motion.center;
        self.portraits
            .prepare(&mut self.renderer, &mut self.pixels, self.display)?;
        let selected = PETS.len() - 1;
        let picker = self.portraits.menu(selected);
        if picker.is_null() {
            return Err("Picker creation failed".into());
        }
        let valid = GetMenuItemCount(picker) == PETS.len() as i32
            && self
                .portraits
                .images
                .iter()
                .enumerate()
                .all(|(i, portrait)| {
                    let mut item: MENUITEMINFOW = zeroed();
                    item.cbSize = size_of::<MENUITEMINFOW>() as u32;
                    item.fMask = MIIM_ID | MIIM_BITMAP | MIIM_STATE;
                    GetMenuItemInfoW(picker, i as u32, 1, &mut item) != 0
                        && item.wID == (PET + i) as u32
                        && item.hbmpItem == portrait.0
                        && (item.fState & MFS_CHECKED != 0) == (i == selected)
                });
        DestroyMenu(picker);
        if !valid || self.motion.center != before || !self.parked {
            return Err("Animal picker check failed".into());
        }
        self.grab = Some(Point::default());
        self.drag(self.display.pixels(center))?;
        self.end_drag();
        if (self.motion.center.x - center.x).abs() > 1.
            || GetWindowLongW(self.window.hwnd, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT != 0
        {
            return Err("Parking failed".into());
        }
        self.parked = false;
        self.sync_style();
        if GetWindowLongW(self.window.hwnd, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT == 0 {
            return Err("Click-through failed".into());
        }
        Ok(())
    }
}

unsafe fn open_sprites(hwnd: HWND) -> Result<(), String> {
    let path = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("sprites.html");
    if !path.is_file() {
        return Err("The sprite sheet is missing. Run the packaged build.".into());
    }
    let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    if ShellExecuteW(
        hwnd,
        wide("open").as_ptr(),
        name.as_ptr(),
        null(),
        null(),
        SW_SHOWNORMAL,
    ) as isize
        <= 32
    {
        return Err("The default browser could not open the local sprite sheet.".into());
    }
    Ok(())
}

pub fn run(smoke: bool) -> Result<(), String> {
    // All Win32 objects and callbacks stay on this thread. Pointers to Rust
    // storage are only borrowed synchronously for the duration of an API call.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let mut app = App::new(smoke)?;
        if smoke {
            return app.smoke_test();
        }
        app.tray(true, true)?;
        let start = Instant::now();
        let mut next = start;
        loop {
            let mut msg: MSG = zeroed();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    return Ok(());
                }
                if msg.hwnd != app.window.hwnd {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                    continue;
                }
                match msg.message {
                    MENU | WM_HOTKEY => {
                        let id = if msg.message == MENU || msg.wParam == PICK {
                            app.show_menu(msg.message == WM_HOTKEY)
                        } else {
                            msg.wParam
                        };
                        app.command(id, start.elapsed().as_secs_f64())?;
                        next = Instant::now();
                    }
                    READD => app.tray(false, true)?,
                    REFRESH => {
                        if app.mode == activity::FEED {
                            app.behavior.reset(app.mode);
                            app.treat = None;
                        }
                        let p = app.display.pixels(app.motion.center);
                        app.monitor(p, true)?;
                        if app.parked {
                            app.motion
                                .move_resting_pet(app.display.points(p), app.display.frame);
                        }
                        next = Instant::now();
                    }
                    WM_LBUTTONDOWN => {
                        if let Some(p) = cursor() {
                            app.begin_drag(p);
                        }
                        next = Instant::now();
                    }
                    WM_LBUTTONUP => {
                        if let Some(p) = cursor() {
                            app.drag(p)?;
                        }
                        app.end_drag();
                        next = Instant::now();
                    }
                    _ => {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            }
            if app.paused {
                app.window.wait(None)?;
                continue;
            }
            let now = Instant::now();
            if now >= next {
                let step = app.tick(start.elapsed().as_secs_f64())?;
                next += step;
                if next <= Instant::now() {
                    next = Instant::now() + step;
                }
            }
            app.window
                .wait(Some(next.saturating_duration_since(Instant::now())))?;
        }
    }
}
