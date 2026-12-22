//! Raw Input, ligado apenas durante o teste na página de diagnóstico.
//!
//! Só repassa eventos enquanto a janela do CHICO HUB está em primeiro plano, e nada é gravado.
use super::{err, shell, unwide, wide};
use crate::{InputEvent, rate};
use chico_core::{Error, Result};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::mpsc;
use std::thread::JoinHandle;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::PCWSTR;

type F = Box<dyn Fn(InputEvent) + Send>;
/// Abaixo disto entre soltar e apertar de novo, é o contato do botão falhando, não um dedo.
const CHATTER_MS: f32 = 40.0;

pub struct Session {
    hwnd: isize,
    thread: Option<JoinHandle<()>>,
}

impl Session {
    pub fn start(f: F) -> Result<Session> {
        let (tx, rx) = mpsc::channel();
        let thread = std::thread::Builder::new().name("raw-input".into()).spawn(move || {
            STATE.with(|s| *s.borrow_mut() = Some(State::new(f)));
            match unsafe { window() } {
                Ok(h) => {
                    let _ = tx.send(Ok(h.0 as isize));
                    let mut m = MSG::default();
                    while unsafe { GetMessageW(&mut m, None, 0, 0) }.0 > 0 {
                        unsafe { DispatchMessageW(&m) };
                    }
                }
                Err(e) => drop(tx.send(Err(e))),
            }
            STATE.with(|s| s.borrow_mut().take());
        })?;
        let hwnd = rx.recv().map_err(|_| Error::Platform("raw input".into()))?.map_err(err)?;
        Ok(Session { hwnd, thread: Some(thread) })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            let _ = PostMessageW(Some(HWND(self.hwnd as *mut c_void)), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct Mouse {
    times: Vec<u64>,
    peak: u32,
    sum: u64,
    n: u32,
    up_at: HashMap<&'static str, u64>,
}

struct State {
    f: F,
    freq: i64,
    names: HashMap<isize, String>,
    mice: HashMap<isize, Mouse>,
    active: bool,
}

thread_local!(static STATE: RefCell<Option<State>> = const { RefCell::new(None) });

const KINDS: [(u16, u16); 2] = [(1, 2), (1, 6)];

unsafe fn register(h: HWND, flags: RAWINPUTDEVICE_FLAGS) -> windows_core::Result<()> {
    let d = KINDS.map(|(page, usage)| RAWINPUTDEVICE { usUsagePage: page, usUsage: usage, dwFlags: flags, hwndTarget: h });
    unsafe { RegisterRawInputDevices(&d, size_of::<RAWINPUTDEVICE>() as u32) }
}

unsafe fn window() -> windows_core::Result<HWND> {
    unsafe {
        let class = wide("ChicoHubRawInput");
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: PCWSTR(class.as_ptr()), ..Default::default() };
        RegisterClassW(&wc); // falha inofensiva quando a classe já existe
        let h = CreateWindowExW(
            Default::default(),
            wc.lpszClassName,
            PCWSTR::null(),
            Default::default(),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(inst),
            None,
        )?;
        register(h, RIDEV_INPUTSINK)?;
        SetTimer(Some(h), 1, 500, None);
        Ok(h)
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_INPUT => STATE.with(|s| {
                if let Some(s) = &mut *s.borrow_mut() {
                    s.input(HRAWINPUT(l.0 as *mut c_void));
                }
            }),
            WM_TIMER => STATE.with(|s| {
                if let Some(s) = &mut *s.borrow_mut() {
                    s.tick();
                }
            }),
            WM_CLOSE => {
                let _ = register(HWND::default(), RIDEV_REMOVE);
                let _ = DestroyWindow(h);
            }
            WM_DESTROY => PostQuitMessage(0),
            _ => {}
        }
        DefWindowProcW(h, m, w, l)
    }
}

impl State {
    fn new(f: F) -> State {
        let mut freq = 1;
        unsafe {
            let _ = QueryPerformanceFrequency(&mut freq);
        }
        State { f, freq: freq.max(1), names: HashMap::new(), mice: HashMap::new(), active: ours() }
    }
    fn now(&self) -> u64 {
        let mut t = 0;
        unsafe {
            let _ = QueryPerformanceCounter(&mut t);
        }
        (t as i128 * 1_000_000 / self.freq as i128) as u64
    }
    fn tick(&mut self) {
        self.active = ours();
        let now = self.now();
        let mut out = vec![];
        for (h, m) in &mut self.mice {
            m.times.retain(|t| now - t < 1_000_000);
            if m.times.last().is_some_and(|t| now - t < 200_000)
                && let Some(r) = rate::measure(&m.times)
            {
                m.peak = m.peak.max(r.hz);
                m.sum += r.hz as u64;
                m.n += 1;
                let average = (m.sum / m.n as u64) as u32;
                let device = self.names[h].clone();
                out.push(InputEvent::Rate { device, hz: r.hz, average, peak: m.peak, jitter_us: r.jitter_us, samples: r.samples });
            }
        }
        out.into_iter().for_each(&self.f);
    }
    fn input(&mut self, h: HRAWINPUT) {
        // Fora do primeiro plano o evento é descartado sem sequer ser lido.
        if !self.active {
            return;
        }
        let now = self.now();
        let mut r = RAWINPUT::default();
        let mut n = size_of::<RAWINPUT>() as u32;
        let head = size_of::<RAWINPUTHEADER>() as u32;
        if unsafe { GetRawInputData(h, RID_INPUT, Some(&mut r as *mut _ as *mut c_void), &mut n, head) } == u32::MAX {
            return;
        }
        let dev = r.header.hDevice.0 as isize;
        // Entrada sem aparelho foi gerada por software.
        if dev == 0 {
            return;
        }
        let device = self.names.entry(dev).or_insert_with(|| name(r.header.hDevice)).clone();
        if r.header.dwType == RIM_TYPEKEYBOARD.0 {
            let k = unsafe { r.data.keyboard };
            if k.MakeCode != 0xFF {
                let scan = k.MakeCode | if k.Flags & 2 != 0 { 0xE000 } else { 0 };
                (self.f)(InputEvent::Key { device, scan, down: k.Flags & 1 == 0 });
            }
            return;
        }
        if r.header.dwType != RIM_TYPEMOUSE.0 {
            return;
        }
        let m = unsafe { r.data.mouse };
        let (flags, data) = unsafe { (m.Anonymous.Anonymous.usButtonFlags as u32, m.Anonymous.Anonymous.usButtonData) };
        let e = self.mice.entry(dev).or_insert_with(|| Mouse { times: vec![], peak: 0, sum: 0, n: 0, up_at: HashMap::new() });
        if m.lLastX != 0 || m.lLastY != 0 {
            e.times.push(now);
        }
        for (down, up, button) in [
            (RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_LEFT_BUTTON_UP, "left"),
            (RI_MOUSE_RIGHT_BUTTON_DOWN, RI_MOUSE_RIGHT_BUTTON_UP, "right"),
            (RI_MOUSE_MIDDLE_BUTTON_DOWN, RI_MOUSE_MIDDLE_BUTTON_UP, "middle"),
            (RI_MOUSE_BUTTON_4_DOWN, RI_MOUSE_BUTTON_4_UP, "back"),
            (RI_MOUSE_BUTTON_5_DOWN, RI_MOUSE_BUTTON_5_UP, "forward"),
        ] {
            if flags & down != 0 {
                if let Some(t) = e.up_at.get(button) {
                    let ms = (now - t) as f32 / 1000.0;
                    if ms < CHATTER_MS {
                        (self.f)(InputEvent::DoubleClick { device: device.clone(), button: button.into(), ms });
                    }
                }
                (self.f)(InputEvent::Button { device: device.clone(), button: button.into(), down: true });
            }
            if flags & up != 0 {
                e.up_at.insert(button, now);
                (self.f)(InputEvent::Button { device: device.clone(), button: button.into(), down: false });
            }
        }
        if flags & (RI_MOUSE_WHEEL | RI_MOUSE_HWHEEL) != 0 {
            let horizontal = flags & RI_MOUSE_HWHEEL != 0;
            (self.f)(InputEvent::Wheel { device, delta: data as i16 as i32, horizontal });
        }
    }
}

fn ours() -> bool {
    shell::foreground_pid() == std::process::id()
}

fn name(h: HANDLE) -> String {
    let mut b = [0u16; 512];
    let mut n = b.len() as u32;
    unsafe { GetRawInputDeviceInfoW(Some(h), RIDI_DEVICENAME, Some(b.as_mut_ptr() as *mut c_void), &mut n) };
    unwide(&b)
}
