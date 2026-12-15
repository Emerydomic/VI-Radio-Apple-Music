//! Playback controls from controller and keyboard while the game window is focused:
//! - Controller (XInput, or DualSense over HID via `hidpad.rs`): hold D-pad Left (radio wheel) and press
//!   `B`/`Circle` = Next, `X`/`Square` = Previous, `Y`/`Triangle` = Play/Pause, `RB`/`R1` = Toggle Shuffle,
//!   `D-pad Up/Down` = Volume +/-.
//!   Disabled with `controller_skip = false` in `apple_radio.toml`.
//! - Keyboard (`[controls]` in `apple_radio.toml`; disabled with `keyboard_controls = false`):
//!   `key_next` (default `"MediaNextTrack, ]"`), `key_prev` (default `"MediaPrevTrack, ["`),
//!   `key_play_pause` (default `"MediaPlayPause, \\"`), `key_shuffle` (default `"Ctrl+S, F7"`),
//!   `key_vol_up` (default `"PageUp, ="`), `key_vol_down` (default `"PageDown, -"`).
//! `link.rs` acts on queued events only while the game plays our station.

use crate::log;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE, WAIT_OBJECT_0};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::Threading::WaitForSingleObject;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

// XINPUT_GAMEPAD wButtons (hidpad.rs reports a DualSense in the same layout)
pub(crate) const DPAD_UP: u16 = 0x0001;
pub(crate) const DPAD_DOWN: u16 = 0x0002;
pub(crate) const DPAD_LEFT: u16 = 0x0004;
pub(crate) const RB: u16 = 0x0200;
pub(crate) const B: u16 = 0x2000;
pub(crate) const X: u16 = 0x4000;
pub(crate) const Y: u16 = 0x8000;

/// A press waits this long for link.rs (a busy tick can take a moment); older ones are dropped, never acted on late.
const FRESH: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(10);
/// An empty controller slot is slow to ask (XInput); empty ones are looked at this often.
const SCAN: Duration = Duration::from_secs(2);

pub const DEFAULT_KEY_NEXT: &str = "MediaNextTrack, ]";
pub const DEFAULT_KEY_PREV: &str = "MediaPrevTrack, [";
pub const DEFAULT_KEY_PLAY_PAUSE: &str = r"MediaPlayPause, \";
pub const DEFAULT_KEY_SHUFFLE: &str = "Ctrl+S, F7";
pub const DEFAULT_KEY_VOL_UP: &str = "PageUp, =";
pub const DEFAULT_KEY_VOL_DOWN: &str = "PageDown, -";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Next,
    Previous,
    PlayPause,
    ToggleShuffle,
    VolumeUp,
    VolumeDown,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Action::Next => "next song",
            Action::Previous => "previous song",
            Action::PlayPause => "play/pause",
            Action::ToggleShuffle => "toggle shuffle",
            Action::VolumeUp => "volume up",
            Action::VolumeDown => "volume down",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Controller,
    Keyboard { os_media_key: bool },
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::Controller => "controller",
            Source::Keyboard { .. } => "keyboard",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Event {
    pub at: Instant,
    pub action: Action,
    pub source: Source,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hotkey {
    pub vk: i32,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub os_media_key: bool,
    pub action: Action,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyConfig {
    pub hotkeys: Vec<Hotkey>,
}

impl KeyConfig {
    pub fn parse(toml: &str) -> Self {
        let mut hotkeys = Vec::new();
        let specs = [
            ("key_next", DEFAULT_KEY_NEXT, Action::Next),
            ("key_prev", DEFAULT_KEY_PREV, Action::Previous),
            ("key_play_pause", DEFAULT_KEY_PLAY_PAUSE, Action::PlayPause),
            ("key_shuffle", DEFAULT_KEY_SHUFFLE, Action::ToggleShuffle),
            ("key_vol_up", DEFAULT_KEY_VOL_UP, Action::VolumeUp),
            ("key_vol_down", DEFAULT_KEY_VOL_DOWN, Action::VolumeDown),
        ];
        for (key, default_spec, action) in specs {
            let spec = crate::player::toml_string(toml, key)
                .unwrap_or_else(|| default_spec.to_string());
            hotkeys.extend(parse_hotkey_list(&spec, action));
        }
        Self { hotkeys }
    }
}

/// Parse a comma-separated list of key bindings such as `"MediaNextTrack, ]"` or `"Ctrl+S, F7"`.
/// Accepts `"none"` / `"off"` / `""` to disable the binding.
pub fn parse_hotkey_list(spec: &str, action: Action) -> Vec<Hotkey> {
    let trimmed = spec.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") || trimmed.eq_ignore_ascii_case("off") {
        return Vec::new();
    }
    let mut out = Vec::new();
    for entry in trimmed.split(',') {
        if let Some(hk) = parse_hotkey(entry, action) {
            if !out.contains(&hk) {
                out.push(hk);
            }
        }
    }
    out
}

fn parse_hotkey(entry: &str, action: Action) -> Option<Hotkey> {
    let cleaned: String = entry.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.is_empty() || cleaned.eq_ignore_ascii_case("none") || cleaned.eq_ignore_ascii_case("off") {
        return None;
    }
    let (mut ctrl, mut alt, mut shift) = (false, false, false);
    let mut key_tok: Option<String> = None;
    for part in cleaned.split('+') {
        let p = part.to_ascii_lowercase();
        match p.as_str() {
            "ctrl" | "control" => ctrl = true,
            "alt" => alt = true,
            "shift" => shift = true,
            "" => {}
            _ => key_tok = Some(p),
        }
    }
    let (vk, os_media_key) = parse_vk(key_tok.as_deref()?)?;
    Some(Hotkey { vk, ctrl, alt, shift, os_media_key, action })
}

fn parse_vk(tok: &str) -> Option<(i32, bool)> {
    match tok {
        "medianexttrack" | "medianext" | "nexttrack" => Some((0xB0, true)),
        "mediaprevtrack" | "mediaprev" | "mediaprevioustrack" | "prevtrack" => Some((0xB1, true)),
        "mediaplaypause" | "playpause" => Some((0xB3, true)),
        "]" | "rbracket" | "rightbracket" | "oem_6" => Some((0xDD, false)),
        "[" | "lbracket" | "leftbracket" | "oem_4" => Some((0xDB, false)),
        r"\" | r"\\" | "backslash" | "oem_5" => Some((0xDC, false)),
        "/" | "slash" | "oem_2" => Some((0xBF, false)),
        ";" | "semicolon" | "oem_1" => Some((0xBA, false)),
        "'" | "quote" | "oem_7" => Some((0xDE, false)),
        "." | "period" | "oem_period" => Some((0xBE, false)),
        "-" | "minus" | "oem_minus" => Some((0xBD, false)),
        "=" | "equals" | "oem_plus" => Some((0xBB, false)),
        "`" | "tilde" | "grave" | "oem_3" => Some((0xC0, false)),
        "space" => Some((0x20, false)),
        "enter" | "return" => Some((0x0D, false)),
        "tab" => Some((0x09, false)),
        "insert" | "ins" => Some((0x2D, false)),
        "delete" | "del" => Some((0x2E, false)),
        "home" => Some((0x24, false)),
        "end" => Some((0x23, false)),
        "pageup" | "pgup" => Some((0x21, false)),
        "pagedown" | "pgdn" => Some((0x22, false)),
        "up" => Some((0x26, false)),
        "down" => Some((0x28, false)),
        "left" => Some((0x25, false)),
        "right" => Some((0x27, false)),
        _ => {
            if let Some(n) = tok.strip_prefix('f').and_then(|s| s.parse::<u8>().ok()) {
                if (1..=24).contains(&n) {
                    return Some((0x70 + (n - 1) as i32, false));
                }
            }
            if let Some(n) = tok.strip_prefix("numpad").and_then(|s| s.parse::<u8>().ok()) {
                if n <= 9 {
                    return Some((0x60 + n as i32, false));
                }
            }
            if tok.len() == 1 {
                let b = tok.as_bytes()[0];
                if b.is_ascii_lowercase() {
                    return Some(((b - b'a' + b'A') as i32, false));
                }
                if b.is_ascii_digit() {
                    return Some((b as i32, false));
                }
            }
            None
        }
    }
}

static STOP: AtomicBool = AtomicBool::new(false);
static WHEEL_HELD: AtomicBool = AtomicBool::new(false);
static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
static PRESSES: Mutex<Vec<Event>> = Mutex::new(Vec::new());

/// True while the player is holding D-pad Left (Radio Wheel) on an active controller while the game is focused.
pub fn wheel_held() -> bool {
    WHEEL_HELD.load(Ordering::Relaxed)
}

/// XINPUT_STATE
#[repr(C)]
#[derive(Default)]
struct State { packet: u32, buttons: u16, lt: u8, rt: u8, lx: i16, ly: i16, rx: i16, ry: i16 }
type GetState = unsafe extern "system" fn(u32, *mut State) -> u32;

fn presses() -> std::sync::MutexGuard<'static, Vec<Event>> { PRESSES.lock().unwrap_or_else(|p| p.into_inner()) }

/// The control events waiting for link.rs, oldest first, with when each was made; each is handed out once.
pub fn take() -> Vec<Event> {
    presses().drain(..).filter(|e| fresh(e.at)).collect()
}

/// A press made at `t` may still be acted on (link.rs checks again right before acting).
pub fn fresh(t: Instant) -> bool { t.elapsed() < FRESH }

/// An event is waiting (link.rs then ticks at once).
pub fn pending() -> bool { PANEL_VOLUME.load(Ordering::Relaxed) <= 200 || presses().iter().any(|e| fresh(e.at)) }

pub fn start(controller_on: bool, keyboard_on: bool, keys: KeyConfig) {

    let mut t = match THREAD.lock() { Ok(t) => t, Err(_) => return };
    // an unload has begun (vi_link_stop): nothing new starts (checked under the lock stop() takes)
    if t.is_some() || crate::QUIT.load(Ordering::SeqCst) { return; }
    STOP.store(false, Ordering::SeqCst);
    match std::thread::Builder::new()
        .name("vi_radio pad".into())
        .spawn(move || run(controller_on, keyboard_on, keys))
    {
        Ok(h) => { *t = Some(h); }
        Err(e) => log(&format!("pad: thread spawn failed: {e}")),
    }
}

/// Stop the thread and wait for it (up to 5 s). true = gone.
pub fn stop() -> bool {
    STOP.store(true, Ordering::SeqCst);
    let h = match THREAD.lock() { Ok(mut t) => t.take(), Err(_) => return false };
    let Some(h) = h else { return true };
    use std::os::windows::io::AsRawHandle;
    if unsafe { WaitForSingleObject(h.as_raw_handle() as _, 5000) } != WAIT_OBJECT_0 {
        log("pad: thread did not stop within 5 s");
        if let Ok(mut t) = THREAD.lock() { *t = Some(h); }
        return false;
    }
    let _ = h.join();
    true
}

/// XInput, loaded here (no import of ours, so no load failure where it is missing); run() frees it when it ends.
fn xinput() -> Option<(HMODULE, GetState)> {
    for name in ["xinput1_4.dll", "xinput9_1_0.dll"] {
        let w: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let m = LoadLibraryW(w.as_ptr());
            if m.is_null() { continue; }
            if let Some(f) = GetProcAddress(m, b"XInputGetState\0".as_ptr()) {
                return Some((m, std::mem::transmute::<unsafe extern "system" fn() -> isize, GetState>(f)));
            }
            FreeLibrary(m);
        }
    }
    None
}

/// The foreground window belongs to this process (the game), so a press meant for another window is not taken.
fn game_in_front() -> bool {
    unsafe {
        let w = GetForegroundWindow();
        if w.is_null() { return false; }
        let mut pid = 0u32;
        GetWindowThreadProcessId(w, &mut pid);
        pid == std::process::id()
    }
}

/// The actions a controller's new reading asks for: B/X/Y/RB/D-pad Up/Down pressed since the last one (`last`), with D-pad Left held.
fn actions(last: u16, now: u16) -> impl Iterator<Item = Action> {
    let down = now & !last;
    let held = now & DPAD_LEFT != 0;
    [
        (B, Action::Next),
        (X, Action::Previous),
        (Y, Action::PlayPause),
        (RB, Action::ToggleShuffle),
        (DPAD_UP, Action::VolumeUp),
        (DPAD_DOWN, Action::VolumeDown),
    ]
    .into_iter()
    .filter(move |&(bit, _)| held && down & bit != 0)
    .map(|(_, a)| a)
}

fn push_events(events: impl IntoIterator<Item = (Action, Source)>) {
    let new: Vec<(Action, Source)> = events.into_iter().collect();
    if new.is_empty() { return; }
    let mut p = presses();
    p.retain(|e| e.at.elapsed() < FRESH); // none taken (the link thread gone): no pile-up
    let now = Instant::now();
    p.extend(new.into_iter().map(|(action, source)| Event { at: now, action, source }));
}

/// Queues the controller actions a new reading asks for (only while the game window is in front).
fn note(last: u16, now: u16, front: bool, map: &[usize;6]) {
    if !front { return; }
    push_events(actions(last, now).map(|a| (ACTIONS[map[a as usize]], Source::Controller)));
}

#[inline]
fn key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

/// Pure rising-edge evaluator for keyboard hotkeys.
fn eval_hotkeys(
    hotkeys: &[Hotkey],
    prev: &mut [bool],
    front: bool,
    ctrl: bool,
    alt: bool,
    shift: bool,
    is_down: impl Fn(i32) -> bool,
) -> Vec<(Action, Source)> {
    let mut fired = Vec::new();
    for (i, hk) in hotkeys.iter().enumerate() {
        let mods_ok = (ctrl == hk.ctrl) && (alt == hk.alt) && (!hk.shift || shift);
        let active = mods_ok && is_down(hk.vk);
        if front && active && !prev[i] {
            fired.push((hk.action, Source::Keyboard { os_media_key: hk.os_media_key }));
        }
        prev[i] = active;
    }
    fired
}

pub static SELECTED: AtomicBool = AtomicBool::new(false);
const ACTIONS: [Action;6] = [Action::Next,Action::Previous,Action::PlayPause,Action::ToggleShuffle,Action::VolumeUp,Action::VolumeDown];

fn controls(raw: &str) -> Option<(i32, KeyConfig, [usize;6])> {
    let v: [i32;13] = serde_json::from_str(raw).ok()?;
    let mut map = [0;6];
    let mut hotkeys = Vec::new();
    for i in 0..7 {
        if !(1..=254).contains(&v[i]) || v[..i].contains(&v[i]) { return None; }
        if i==0 {continue;}
        let k=v[i];
        hotkeys.push(Hotkey{vk:k,ctrl:false,alt:false,shift:false,os_media_key:matches!(k,176..=179),action:ACTIONS[i-1]});
        let b=v[6+i];
        if !(0..6).contains(&b) || v[7..6+i].contains(&b) {return None;}
        map[b as usize]=i-1;
    }
    Some((v[0],KeyConfig{hotkeys},map))
}

#[test]
fn menu_mapping() {
    let (key,keys,map)=controls("[116,221,219,220,118,33,34,1,0,2,3,4,5]").unwrap();
    assert_eq!(key,116); assert_eq!(map,[1,0,2,3,4,5]); assert_eq!(keys.hotkeys[4].action,Action::VolumeUp);
    assert!(controls("[116,116,219,220,118,33,34,1,0,2,3,4,5]").is_none());
    assert!(controls("[116,221,219,220,118,33,34,1,1,2,3,4,5]").is_none());
}

// The wheel has an opening animation. A tap is not a request to display the badge.
const BADGE_DELAY: Duration = Duration::from_millis(300);
fn badge_ready(start: &mut Option<Instant>, held: bool, paused: bool, now: Instant) -> bool {
    if !held || paused {
        *start = None;
        return false;
    }
    now.duration_since(*start.get_or_insert(now)) >= BADGE_DELAY
}

// Only the link thread writes the audio settings.
const UNCHANGED: u8 = 255;
static PANEL_VOLUME: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(UNCHANGED);
static SAVE_RESULT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
pub fn confirm_panel_volume(saved: bool) {
    SAVE_RESULT.store(if saved { 1 } else { 2 }, Ordering::Release);
}
pub fn take_panel_volume() -> Option<f32> {
    let pct = PANEL_VOLUME.swap(UNCHANGED, Ordering::Relaxed);
    (pct <= 200).then_some(pct as f32 / 100.0)
}

// One aligned 32-bit value shared only with the controls process. The UI writes
// 1..201 for previews, 256..456 for saves, and 512 for cancellation.
struct PanelChannel(windows_sys::Win32::System::Memory::MEMORY_MAPPED_VIEW_ADDRESS, windows_sys::Win32::Foundation::HANDLE);
impl PanelChannel {
    fn new() -> Option<Self> {
        use windows_sys::Win32::{Foundation::{CloseHandle, INVALID_HANDLE_VALUE}, System::Memory::*};
        let name: Vec<u16> = format!("Local\\VIAppleVolume-{}\0", std::process::id()).encode_utf16().collect();
        unsafe {
            let h = CreateFileMappingW(INVALID_HANDLE_VALUE, std::ptr::null(), PAGE_READWRITE, 0, 4, name.as_ptr());
            if h.is_null() { return None; }
            let view = MapViewOfFile(h, FILE_MAP_WRITE, 0, 0, 4);
            if view.Value.is_null() { CloseHandle(h); return None; }
            // Keep the named mapping accessible while the helper starts.
            let channel = Self(view, h);
            channel.take();
            Some(channel)
        }
    }
    fn take(&self) -> u32 {
        // MapViewOfFile is page-aligned and stays mapped for the lifetime of self.
        unsafe { std::sync::atomic::AtomicU32::from_ptr(self.0.Value.cast()).swap(0, Ordering::AcqRel) }
    }
}
impl Drop for PanelChannel {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::System::Memory::UnmapViewOfFile(self.0);
            windows_sys::Win32::Foundation::CloseHandle(self.1);
        }
    }
}

#[cfg(test)]
pub(crate) static VOLUME_TEST: Mutex<()> = Mutex::new(());

pub(crate) fn panel_event(code: u32) -> bool {
    match code {
        1..=201 => crate::inject::preview_volume(Some((code - 1) as u8)),
        256..=456 => {
            let pct = (code - 256) as u8;
            crate::inject::preview_volume(Some(pct));
            PANEL_VOLUME.store(pct, Ordering::Relaxed);
        }
        512 => {
            crate::inject::preview_volume(None);
            return true;
        }
        _ => {}
    }
    false
}

fn run(controller_on: bool, mut keyboard_on: bool, mut keys: KeyConfig) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let dir=crate::our_dir();
    let path=dir.join("apple_controls.json");
    let mut mapping=[0,1,2,3,4,5];
    let mut menu=116;
    let channel = PanelChannel::new();
    if channel.is_none() { log("controls: volume channel unavailable"); }
    let mut helper=Command::new(dir.join("AppleControls.exe")).arg(std::process::id().to_string())
        .stdin(Stdio::piped()).spawn().map_err(|e|log(&format!("controls: {e}"))).ok();
    let mut last_icon=false;
    let mut held_since = None;
    let mut panel_open = false;
    let mut menu_down=false;
    let mut reload=Instant::now();
    let mut stamp=None;
    let xi = if controller_on { xinput() } else { None };
    if controller_on {
        match xi {
            Some(_) => log("pad: hold d-pad left (radio wheel) + B = next, X = prev, Y = play/pause, RB = shuffle, Up/Down = vol +/-"),
            None => log("pad: XInput not found (a DualSense is still read over HID)"),
        }
        log("pad: DualSense: hold d-pad left + Circle = next, Square = prev, Triangle = play/pause, R1 = shuffle, Up/Down = vol +/-");
    }
    if keyboard_on && !keys.hotkeys.is_empty() {
        log(&format!("pad: keyboard controls active ({} bindings, focused game window only)", keys.hotkeys.len()));
    }
    let mut last = [0u16; 4];
    let mut connected = [false; 4];
    let mut hid: Option<crate::hidpad::Hid> = None;
    let mut hid_last: Option<u16> = None;
    let mut hid_err = String::new();
    let mut next_scan = Instant::now();
    let mut key_prev = vec![false; keys.hotkeys.len()];
    let mut key_seeded = false;
    while !STOP.load(Ordering::SeqCst) {
        let scan = Instant::now() >= next_scan;
        if scan { next_scan = Instant::now() + SCAN; }
        let front = game_in_front();
        if Instant::now()>=reload {
            reload=Instant::now()+Duration::from_millis(450);
            let now=path.metadata().and_then(|m|m.modified()).ok();
            if stamp!=now {
                if let Some((m,k,b))=std::fs::read_to_string(&path).ok().and_then(|v|controls(&v)) {
                    menu=m; keys=k; mapping=b; keyboard_on=true;
                    key_prev=vec![false;keys.hotkeys.len()]; key_seeded=false; stamp=now;
                    menu_down=key_down(menu);
                }
            }
        }
        let down=key_down(menu);
        if panel_open {
            if let Some(ch) = &channel {
                let reply = SAVE_RESULT.swap(0, Ordering::Acquire);
                if reply != 0 {
                    if let Some(pipe) = helper.as_mut().and_then(|c| c.stdin.as_mut()) {
                        let _ = writeln!(pipe, "{}", if reply == 1 { "saved" } else { "save_error" });
                    }
                    panel_open = reply != 1;
                } else if panel_event(ch.take()) {
                    panel_open = false;
                } else if helper.as_mut().is_some_and(|child| matches!(child.try_wait(), Ok(Some(_)))) {
                    panel_event(512);
                    panel_open = false;
                }
            }
        }
        let held = front && !panel_open && (wheel_held() || key_down(0x51));
        let paused = held && crate::game::is_game_paused(crate::image_base());
        let icon = badge_ready(&mut held_since, held, paused, Instant::now())
            && SELECTED.load(Ordering::Relaxed);
        if let Some(pipe)=helper.as_mut().and_then(|c|c.stdin.as_mut()) {
            if down && front && !menu_down && !panel_open {
                let pct = (crate::inject::station_volume() * 100.0).round() as u8;
                panel_open = writeln!(pipe,"menu {pct}").is_ok() && channel.is_some();
                if panel_open { log(&format!("controls: F5 opened at {pct}%")); }
            }
            if icon!=last_icon {let _=writeln!(pipe,"{}",if icon {"show"} else {"hide"});}
        }
        last_icon=icon; menu_down=down;
        if controller_on {
            if let Some((_, get)) = xi {
                for i in 0..4 {
                    if !connected[i] && !scan { continue; }
                    let mut s = State::default();
                    let ok = unsafe { get(i as u32, &mut s) } == 0;
                    let now = if ok { s.buttons } else { 0 };
                    if ok != connected[i] {
                        log(&format!("pad: controller {} {}", i + 1, if ok { "connected" } else { "gone" }));
                        connected[i] = ok;
                        last[i] = now;
                        continue;
                    }
                    note(last[i], now, front, &mapping);
                    last[i] = now;
                }
            }
            let mut wheel_active = front && (0..4).any(|i| connected[i] && (last[i] & DPAD_LEFT) != 0);
            if connected.iter().any(|&c| c) {
                if hid.take().is_some() { log("pad: an XInput controller is connected; the DualSense is no longer read over HID"); }
            } else {
                if hid.is_none() && scan {
                    match crate::hidpad::Hid::open() {
                        Ok(Some(h)) => { hid = Some(h); hid_last = None; hid_err.clear(); }
                        Ok(None) => hid_err.clear(),
                        Err(e) => if e != hid_err { log(&format!("pad: DualSense found but not readable: {e}")); hid_err = e; },
                    }
                }
                if let Some(h) = hid.as_mut() {
                    match h.poll() {
                        Ok(Some(now)) => {
                            if let Some(prev) = hid_last { note(prev, now, front, &mapping); }
                            hid_last = Some(now);
                        }
                        Ok(None) => {}
                        Err(()) => { log("pad: the DualSense is gone"); hid = None; hid_last = None; }
                    }
                }
                if front && hid_last.is_some_and(|b| (b & DPAD_LEFT) != 0) {
                    wheel_active = true;
                }
            }
            WHEEL_HELD.store(wheel_active, Ordering::Relaxed);
        } else {
            WHEEL_HELD.store(false, Ordering::Relaxed);
        }
        if keyboard_on && !keys.hotkeys.is_empty() {
            let ctrl = key_down(VK_CONTROL as i32);
            let alt = key_down(VK_MENU as i32);
            let shift = key_down(VK_SHIFT as i32);
            // First poll seeds prev without firing keys already held at startup.
            let events = eval_hotkeys(&keys.hotkeys, &mut key_prev, front && key_seeded, ctrl, alt, shift, key_down);
            key_seeded = true;
            push_events(events);
        }
        std::thread::sleep(POLL);
    }
    crate::inject::preview_volume(None);
    drop(hid); // cancels its pending read and closes the device before the DLL can be unloaded
    if let Some((module, _)) = xi { unsafe { FreeLibrary(module); } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_waits_and_resets_on_pause_or_release() {
        let mut start = None;
        let t = Instant::now();
        assert!(!badge_ready(&mut start, true, false, t));
        assert!(!badge_ready(&mut start, true, false, t + BADGE_DELAY / 2));
        assert!(badge_ready(&mut start, true, false, t + BADGE_DELAY));
        assert!(!badge_ready(&mut start, true, true, t + BADGE_DELAY));
        assert!(!badge_ready(&mut start, true, true, t + BADGE_DELAY * 3));
        assert!(!badge_ready(&mut start, true, false, t + BADGE_DELAY * 4));
        assert!(!badge_ready(&mut start, false, false, t + BADGE_DELAY * 5));
        assert!(!badge_ready(&mut start, true, false, t + BADGE_DELAY * 6));
    }

    #[test]
    fn panel_volume_is_bounded_and_consumed_once() {
        let _guard = VOLUME_TEST.lock().unwrap();
        let original = crate::inject::station_volume();
        for pct in [0, 35, 100, 200, 201, 255] {
            let saved = crate::inject::station_volume();
            assert!(!panel_event(1));
            assert_eq!(crate::inject::effective_volume(), 0.0);
            assert!(!panel_event(201));
            assert_eq!(crate::inject::effective_volume(), 2.0);
            assert!(panel_event(512));
            assert_eq!(crate::inject::effective_volume(), saved);
            assert!(!panel_event(256 + pct as u32));
            assert_eq!(take_panel_volume(), (pct <= 200).then_some(pct as f32 / 100.0));
            assert_eq!(take_panel_volume(), None);
            crate::inject::preview_volume(None);
        }
        crate::inject::set_station_volume(original);
    }

    #[test]
    fn wheel_buttons_trigger_only_with_dpad_left_held() {
        let v = |last, now| actions(last, now).collect::<Vec<_>>();
        assert_eq!(v(0, X), vec![]);                                           // X alone: the game's
        assert_eq!(v(0, Y), vec![]);                                           // Y alone: enter/exit car
        assert_eq!(v(0, RB), vec![]);                                          // RB alone: handbrake
        assert_eq!(v(0, DPAD_UP), vec![]);                                     // Up alone: the game's
        assert_eq!(v(0, DPAD_DOWN), vec![]);                                   // Down alone: the game's
        assert_eq!(v(DPAD_LEFT, DPAD_LEFT | X), vec![Action::Previous]);
        assert_eq!(v(DPAD_LEFT, DPAD_LEFT | B), vec![Action::Next]);
        assert_eq!(v(DPAD_LEFT, DPAD_LEFT | Y), vec![Action::PlayPause]);
        assert_eq!(v(DPAD_LEFT, DPAD_LEFT | RB), vec![Action::ToggleShuffle]);
        assert_eq!(v(DPAD_LEFT, DPAD_LEFT | DPAD_UP), vec![Action::VolumeUp]);
        assert_eq!(v(DPAD_LEFT, DPAD_LEFT | DPAD_DOWN), vec![Action::VolumeDown]);
        assert_eq!(v(0, DPAD_LEFT | X), vec![Action::Previous]);               // both in the same poll
        assert_eq!(v(DPAD_LEFT | X, DPAD_LEFT | X), vec![]);                   // held: once, not every poll
        assert_eq!(v(X, DPAD_LEFT | X), vec![]);                               // X first, then the wheel: not a new press
        assert_eq!(v(DPAD_LEFT, DPAD_LEFT | X | B), vec![Action::Next, Action::Previous]);
    }

    #[test]
    fn parses_default_and_custom_keyboard_hotkeys() {
        let def = KeyConfig::parse("");
        assert!(def.hotkeys.contains(&Hotkey { vk: 0xB0, ctrl: false, alt: false, shift: false, os_media_key: true, action: Action::Next }));
        assert!(def.hotkeys.contains(&Hotkey { vk: 0xDD, ctrl: false, alt: false, shift: false, os_media_key: false, action: Action::Next }));
        assert!(def.hotkeys.contains(&Hotkey { vk: 0xDB, ctrl: false, alt: false, shift: false, os_media_key: false, action: Action::Previous }));
        assert!(def.hotkeys.contains(&Hotkey { vk: 0xDC, ctrl: false, alt: false, shift: false, os_media_key: false, action: Action::PlayPause }));
        assert!(def.hotkeys.contains(&Hotkey { vk: b'S' as i32, ctrl: true, alt: false, shift: false, os_media_key: false, action: Action::ToggleShuffle }));
        assert!(def.hotkeys.contains(&Hotkey { vk: 0x76, ctrl: false, alt: false, shift: false, os_media_key: false, action: Action::ToggleShuffle }));
        assert!(def.hotkeys.contains(&Hotkey { vk: 0x21, ctrl: false, alt: false, shift: false, os_media_key: false, action: Action::VolumeUp }));
        assert!(def.hotkeys.contains(&Hotkey { vk: 0xBB, ctrl: false, alt: false, shift: false, os_media_key: false, action: Action::VolumeUp }));
        assert!(def.hotkeys.contains(&Hotkey { vk: 0x22, ctrl: false, alt: false, shift: false, os_media_key: false, action: Action::VolumeDown }));
        assert!(def.hotkeys.contains(&Hotkey { vk: 0xBD, ctrl: false, alt: false, shift: false, os_media_key: false, action: Action::VolumeDown }));

        let custom = KeyConfig::parse(
            "[controls]\nkey_next = \"F9\"\nkey_prev = \"F8\"\nkey_play_pause = \"off\"\nkey_shuffle = \"Ctrl+Alt+R\"\nkey_vol_up = \"off\"\nkey_vol_down = \"off\"\n",
        );
        assert_eq!(custom.hotkeys.len(), 3);
        assert!(custom.hotkeys.contains(&Hotkey { vk: 0x78, ctrl: false, alt: false, shift: false, os_media_key: false, action: Action::Next }));
        assert!(custom.hotkeys.contains(&Hotkey { vk: 0x77, ctrl: false, alt: false, shift: false, os_media_key: false, action: Action::Previous }));
        assert!(custom.hotkeys.contains(&Hotkey { vk: b'R' as i32, ctrl: true, alt: true, shift: false, os_media_key: false, action: Action::ToggleShuffle }));
    }

    #[test]
    fn hotkeys_edge_trigger_only_when_focused_and_modifiers_match() {
        let cfg = KeyConfig::parse("key_next = \"]\"\nkey_shuffle = \"Ctrl+S, F7\"\nkey_prev = \"off\"\nkey_play_pause = \"off\"");
        let mut prev = vec![false; cfg.hotkeys.len()];
        // Unfocused window: never fires, but records state.
        let r0 = eval_hotkeys(&cfg.hotkeys, &mut prev, false, false, false, false, |vk| vk == 0xDD);
        assert!(r0.is_empty());
        // Still held when focusing: does not fire spuriously.
        let r1 = eval_hotkeys(&cfg.hotkeys, &mut prev, true, false, false, false, |vk| vk == 0xDD);
        assert!(r1.is_empty());
        // Release, then press ']' while focused: fires once.
        let _ = eval_hotkeys(&cfg.hotkeys, &mut prev, true, false, false, false, |_| false);
        let r2 = eval_hotkeys(&cfg.hotkeys, &mut prev, true, false, false, false, |vk| vk == 0xDD);
        assert_eq!(r2, vec![(Action::Next, Source::Keyboard { os_media_key: false })]);
        // Plain 'S' without Ctrl does NOT toggle shuffle.
        let r3 = eval_hotkeys(&cfg.hotkeys, &mut prev, true, false, false, false, |vk| vk == b'S' as i32);
        assert!(r3.is_empty());
        // Ctrl+S toggles shuffle once.
        let r4 = eval_hotkeys(&cfg.hotkeys, &mut prev, true, true, false, false, |vk| vk == b'S' as i32);
        assert_eq!(r4, vec![(Action::ToggleShuffle, Source::Keyboard { os_media_key: false })]);
        let r5 = eval_hotkeys(&cfg.hotkeys, &mut prev, true, true, false, false, |vk| vk == b'S' as i32);
        assert!(r5.is_empty());
    }
}
