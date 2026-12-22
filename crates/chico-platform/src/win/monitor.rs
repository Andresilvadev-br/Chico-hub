//! Brilho e contraste do próprio monitor por DDC/CI.
use super::{err, unwide, wide};
use crate::Monitor;
use chico_core::{Error, Result, tr};
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows_core::{BOOL, PCWSTR};

struct Phys(Vec<PHYSICAL_MONITOR>);
impl Drop for Phys {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyPhysicalMonitors(&self.0);
        }
    }
}

unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, p: LPARAM) -> BOOL {
    unsafe { (*(p.0 as *mut Vec<HMONITOR>)).push(m) };
    true.into()
}

/// `\\?\DISPLAY#GSM5B7F#5&1&0&UID1#{guid}` → `DISPLAY\GSM5B7F\5&1&0&UID1`
fn instance(path: &str) -> Option<String> {
    let mut p = path.trim_start_matches(r"\\?\").split('#');
    Some(format!(r"{}\{}\{}", p.next()?, p.next()?, p.next()?))
}

fn physical() -> Vec<(String, Phys)> {
    let mut hs: Vec<HMONITOR> = vec![];
    let mut out = vec![];
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut hs as *mut _ as isize));
        for h in hs {
            let mut mi = MONITORINFOEXW::default();
            mi.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if !GetMonitorInfoW(h, &mut mi as *mut _ as *mut MONITORINFO).as_bool() {
                continue;
            }
            let mut dd = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
            let adapter = wide(&unwide(&mi.szDevice));
            const INTERFACE_NAME: u32 = 1;
            if !EnumDisplayDevicesW(PCWSTR(adapter.as_ptr()), 0, &mut dd, INTERFACE_NAME).as_bool() {
                continue;
            }
            let Some(id) = instance(&unwide(&dd.DeviceID)) else { continue };
            let mut n = 0;
            if GetNumberOfPhysicalMonitorsFromHMONITOR(h, &mut n).is_err() || n == 0 {
                continue;
            }
            let mut p = vec![PHYSICAL_MONITOR::default(); n as usize];
            if GetPhysicalMonitorsFromHMONITOR(h, &mut p).is_ok() {
                out.push((id, Phys(p)));
            }
        }
    }
    out
}

pub fn list() -> Vec<Monitor> {
    physical()
        .into_iter()
        .map(|(instance, p)| {
            let h = p.0[0].hPhysicalMonitor;
            let (mut a, mut c, mut m) = (0, 0, 0);
            let brightness = (unsafe { GetMonitorBrightness(h, &mut a, &mut c, &mut m) } != 0 && m > 0).then_some((c, m));
            let contrast = (unsafe { GetMonitorContrast(h, &mut a, &mut c, &mut m) } != 0 && m > 0).then_some((c, m));
            Monitor { instance, brightness, contrast }
        })
        .collect()
}

pub fn set(instance: &str, control: &str, value: u32) -> Result<()> {
    let all = physical();
    let (_, p) = all
        .iter()
        .find(|(i, _)| i.eq_ignore_ascii_case(instance))
        .ok_or_else(|| Error::NotFound(tr("monitor não encontrado").into()))?;
    let h = p.0[0].hPhysicalMonitor;
    let ok = unsafe {
        match control {
            "brightness" => SetMonitorBrightness(h, value),
            "contrast" => SetMonitorContrast(h, value),
            _ => return Err(Error::Unsupported(control.into())),
        }
    };
    if ok == 0 { Err(err(windows_core::Error::from_thread())) } else { Ok(()) }
}
