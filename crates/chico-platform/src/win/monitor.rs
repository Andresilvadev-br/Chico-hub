//! Tela: modo, orientação, HDR e tela principal pelo Windows; brilho, entrada e cor pelo monitor, por DDC/CI.
use super::{err, unwide, wide};
use crate::{Mode, Monitor, Screen, ScreenChange, Vcp, mccs};
use chico_core::{Error, Result, tr};
use parking_lot::Mutex;
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;
use std::time::Duration;
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::{HANDLE, LPARAM, LUID, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows_core::{BOOL, PCWSTR};

type Codes = BTreeMap<u8, Vec<u8>>;
/// As capacidades não mudam: uma leitura por monitor enquanto o aplicativo estiver aberto.
static CAPS: LazyLock<Mutex<HashMap<String, Codes>>> = LazyLock::new(Default::default);
const EXTRA: [u8; 4] = [mccs::PRESET, mccs::INPUT, mccs::VOLUME, mccs::SHARPNESS];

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

/// Uma tela ligada: instância PnP, nome GDI (`\\.\DISPLAY1`) e identificadores do DisplayConfig.
struct Out {
    instance: String,
    gdi: String,
    handle: HMONITOR,
}

fn outputs() -> Vec<Out> {
    let mut hs: Vec<HMONITOR> = vec![];
    let mut out = vec![];
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut hs as *mut _ as isize));
        for handle in hs {
            let mut mi = MONITORINFOEXW::default();
            mi.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if !GetMonitorInfoW(handle, &mut mi as *mut _ as *mut MONITORINFO).as_bool() {
                continue;
            }
            let gdi = unwide(&mi.szDevice);
            let mut dd = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
            let adapter = wide(&gdi);
            const INTERFACE_NAME: u32 = 1;
            if EnumDisplayDevicesW(PCWSTR(adapter.as_ptr()), 0, &mut dd, INTERFACE_NAME).as_bool()
                && let Some(instance) = instance(&unwide(&dd.DeviceID))
            {
                out.push(Out { instance, gdi, handle });
            }
        }
    }
    out
}

fn physical(h: HMONITOR) -> Option<Phys> {
    let mut n = 0;
    unsafe {
        GetNumberOfPhysicalMonitorsFromHMONITOR(h, &mut n).ok().filter(|_| n > 0)?;
        let mut p = vec![PHYSICAL_MONITOR::default(); n as usize];
        GetPhysicalMonitorsFromHMONITOR(h, &mut p).ok()?;
        Some(Phys(p))
    }
}

fn capabilities(h: HANDLE) -> Option<Codes> {
    let mut n = 0;
    unsafe {
        if GetCapabilitiesStringLength(h, &mut n) == 0 || n == 0 || n > 16384 {
            return None;
        }
        let mut b = vec![0u8; n as usize];
        if CapabilitiesRequestAndCapabilitiesReply(h, &mut b) == 0 {
            return None;
        }
        let end = b.iter().position(|c| *c == 0).unwrap_or(b.len());
        Some(mccs::parse(&String::from_utf8_lossy(&b[..end])))
    }
}

pub fn list(full: bool) -> Vec<Monitor> {
    let outs = outputs();
    let total = outs.len();
    outs.into_iter()
        .map(|o| {
            let mut m = Monitor { screen: screen(&o.gdi, total), instance: o.instance, brightness: None, contrast: None, vcp: vec![] };
            let Some(p) = physical(o.handle) else { return m };
            let h = p.0[0].hPhysicalMonitor;
            let (mut a, mut c, mut x) = (0, 0, 0);
            m.brightness = (unsafe { GetMonitorBrightness(h, &mut a, &mut c, &mut x) } != 0 && x > 0).then_some((c, x));
            m.contrast = (unsafe { GetMonitorContrast(h, &mut a, &mut c, &mut x) } != 0 && x > 0).then_some((c, x));
            let mut caps = CAPS.lock();
            // Quem não respondeu ao brilho não vai responder à lista longa: não vale a espera.
            if full && m.brightness.is_some() && !caps.contains_key(&m.instance) {
                if let Some(c) = capabilities(h) {
                    caps.insert(m.instance.clone(), c);
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            if let Some(codes) = caps.get(&m.instance).filter(|_| full) {
                for code in EXTRA {
                    let Some(values) = codes.get(&code) else { continue };
                    let (mut cur, mut max) = (0, 0);
                    if unsafe { GetVCPFeatureAndVCPFeatureReply(h, code, None, &mut cur, Some(&mut max)) } != 0 {
                        m.vcp.push(Vcp { code, current: cur, max, values: values.clone() });
                    }
                }
            }
            m
        })
        .collect()
}

fn find(instance: &str) -> Result<Out> {
    outputs().into_iter().find(|o| o.instance.eq_ignore_ascii_case(instance)).ok_or_else(|| Error::NotFound(tr("monitor não encontrado").into()))
}

pub fn set(instance: &str, control: &str, value: u32) -> Result<()> {
    let p = physical(find(instance)?.handle).ok_or_else(|| Error::unsupported(tr("o monitor não respondeu por DDC/CI")))?;
    let h = p.0[0].hPhysicalMonitor;
    let ok = unsafe {
        match control {
            "brightness" => SetMonitorBrightness(h, value),
            "contrast" => SetMonitorContrast(h, value),
            "preset" => SetVCPFeature(h, mccs::PRESET, value),
            "input" => SetVCPFeature(h, mccs::INPUT, value),
            "volume" => SetVCPFeature(h, mccs::VOLUME, value),
            "sharpness" => SetVCPFeature(h, mccs::SHARPNESS, value),
            _ => return Err(Error::Unsupported(control.into())),
        }
    };
    if ok == 0 {
        return Err(err(windows_core::Error::from_thread()));
    }
    // O monitor precisa de um instante antes de responder com o valor novo.
    std::thread::sleep(Duration::from_millis(if control == "preset" { 200 } else { 50 }));
    Ok(())
}

// Windows -----------------------------------------------------------------------------------------

fn devmode() -> DEVMODEW {
    DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() }
}
fn current(gdi: &[u16]) -> Option<DEVMODEW> {
    let mut d = devmode();
    unsafe { EnumDisplaySettingsExW(PCWSTR(gdi.as_ptr()), ENUM_CURRENT_SETTINGS, &mut d, Default::default()) }.as_bool().then_some(d)
}

fn screen(gdi: &str, total: usize) -> Option<Screen> {
    let name = wide(gdi);
    let now = current(&name)?;
    let mut modes = vec![];
    let mut d = devmode();
    // Sem marcadores, o Windows lista só o que o monitor declara aceitar.
    for i in 0.. {
        if !unsafe { EnumDisplaySettingsExW(PCWSTR(name.as_ptr()), ENUM_DISPLAY_SETTINGS_MODE(i), &mut d, Default::default()) }.as_bool() {
            break;
        }
        let interlaced = unsafe { d.Anonymous2.dmDisplayFlags } & 2 != 0;
        if d.dmBitsPerPel == 32 && d.dmPelsWidth.min(d.dmPelsHeight) >= 600 && d.dmDisplayFrequency > 1 && !interlaced {
            modes.push(Mode { w: d.dmPelsWidth, h: d.dmPelsHeight, hz: d.dmDisplayFrequency });
        }
    }
    let mode = Mode { w: now.dmPelsWidth, h: now.dmPelsHeight, hz: now.dmDisplayFrequency };
    if !modes.contains(&mode) {
        modes.push(mode);
    }
    modes.sort_unstable_by(|a, b| b.cmp(a));
    modes.dedup();
    let (pos, rot) = unsafe { (now.Anonymous1.Anonymous2.dmPosition, now.Anonymous1.Anonymous2.dmDisplayOrientation) };
    let t = target(gdi);
    Some(Screen {
        mode,
        modes,
        rotation: rot.0,
        hdr: t.and_then(hdr),
        primary: pos.x == 0 && pos.y == 0,
        total,
        native: t.and_then(preferred),
    })
}

pub fn set_screen(instance: &str, change: ScreenChange) -> Result<()> {
    let o = find(instance)?;
    match change {
        ScreenChange::Mode { mode, rotation, save } => {
            let name = wide(&o.gdi);
            let mut d = current(&name).ok_or_else(|| err(windows_core::Error::from_thread()))?;
            d.dmPelsWidth = mode.w;
            d.dmPelsHeight = mode.h;
            d.dmDisplayFrequency = mode.hz;
            d.Anonymous1.Anonymous2.dmDisplayOrientation = DEVMODE_DISPLAY_ORIENTATION(rotation);
            d.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY | DM_DISPLAYORIENTATION;
            // Primeiro pergunta ao driver; um modo recusado aqui nunca chega à tela.
            change_mode(&name, Some(&d), CDS_TEST)?;
            change_mode(&name, Some(&d), if save { CDS_UPDATEREGISTRY } else { CDS_TYPE(0) })
        }
        ScreenChange::Primary => {
            let me = current(&wide(&o.gdi)).ok_or_else(|| err(windows_core::Error::from_thread()))?;
            let base = unsafe { me.Anonymous1.Anonymous2.dmPosition };
            // A tela principal fica em (0, 0): as outras se deslocam juntas e o arranjo continua igual.
            for x in outputs() {
                let name = wide(&x.gdi);
                let Some(mut d) = current(&name) else { continue };
                unsafe {
                    d.Anonymous1.Anonymous2.dmPosition.x -= base.x;
                    d.Anonymous1.Anonymous2.dmPosition.y -= base.y;
                }
                d.dmFields = DM_POSITION;
                let first = if x.gdi == o.gdi { CDS_SET_PRIMARY } else { CDS_TYPE(0) };
                change_mode(&name, Some(&d), CDS_TYPE(CDS_UPDATEREGISTRY.0 | CDS_NORESET.0 | first.0))?;
            }
            result(unsafe { ChangeDisplaySettingsExW(PCWSTR::null(), None, None, CDS_TYPE(0), None) })
        }
        ScreenChange::Hdr(on) => {
            let t = target(&o.gdi).ok_or_else(|| Error::NotFound(tr("monitor não encontrado").into()))?;
            let kind = if info2(t).is_some() { SET_HDR_STATE } else { SET_ADVANCED_COLOR };
            let p = Packet { header: header::<Packet>(kind, t.adapter, t.id), value: on as u32 };
            code(unsafe { DisplayConfigSetDeviceInfo(&p.header) })?;
            // O Windows troca o HDR em segundo plano; reler antes mostraria o estado antigo.
            std::thread::sleep(Duration::from_millis(600));
            Ok(())
        }
    }
}

fn change_mode(name: &[u16], d: Option<&DEVMODEW>, flags: CDS_TYPE) -> Result<()> {
    result(unsafe { ChangeDisplaySettingsExW(PCWSTR(name.as_ptr()), d.map(|d| d as *const _), None, flags, None) })
}
fn result(r: DISP_CHANGE) -> Result<()> {
    match r {
        DISP_CHANGE_SUCCESSFUL => Ok(()),
        DISP_CHANGE_RESTART => Err(Error::Device(tr("o Windows só aplica este modo depois de reiniciar").into())),
        DISP_CHANGE_BADMODE => Err(Error::unsupported(tr("a placa de vídeo recusou este modo de tela"))),
        r => Err(Error::Device(format!("{} ({})", tr("o Windows recusou a mudança de tela"), r.0))),
    }
}
fn code(r: i32) -> Result<()> {
    if r == 0 { Ok(()) } else { Err(err(windows_core::Error::from_hresult(windows_core::HRESULT::from_win32(r as u32)))) }
}

// DisplayConfig -----------------------------------------------------------------------------------

/// Pedidos do Windows 11 24H2 que separam HDR de cor ampla (wingdi.h).
const ADVANCED_COLOR_2: i32 = 15;
const SET_HDR_STATE: i32 = 16;
const ADVANCED_COLOR: i32 = 9;
const SET_ADVANCED_COLOR: i32 = 10;

#[derive(Clone, Copy)]
struct Target {
    adapter: LUID,
    id: u32,
}
#[repr(C)]
struct Packet {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    value: u32,
}
#[repr(C)]
struct Info {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    value: u32,
    encoding: i32,
    bits: u32,
}
#[repr(C)]
struct Info2 {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    value: u32,
    encoding: i32,
    bits: u32,
    active: i32,
}

fn header<T>(kind: i32, adapter: LUID, id: u32) -> DISPLAYCONFIG_DEVICE_INFO_HEADER {
    DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: DISPLAYCONFIG_DEVICE_INFO_TYPE(kind), size: size_of::<T>() as u32, adapterId: adapter, id }
}

fn target(gdi: &str) -> Option<Target> {
    unsafe {
        let (mut np, mut nm) = (0, 0);
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut np, &mut nm).ok().ok()?;
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); np as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); nm as usize];
        QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut np, paths.as_mut_ptr(), &mut nm, modes.as_mut_ptr(), None).ok().ok()?;
        paths[..np as usize].iter().find_map(|p| {
            let header = header::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>(DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME.0, p.sourceInfo.adapterId, p.sourceInfo.id);
            let mut n = DISPLAYCONFIG_SOURCE_DEVICE_NAME { header, ..Default::default() };
            (DisplayConfigGetDeviceInfo(&mut n.header) == 0 && unwide(&n.viewGdiDeviceName) == gdi).then_some(Target { adapter: p.targetInfo.adapterId, id: p.targetInfo.id })
        })
    }
}
fn info2(t: Target) -> Option<u32> {
    let mut i = Info2 { header: header::<Info2>(ADVANCED_COLOR_2, t.adapter, t.id), value: 0, encoding: 0, bits: 0, active: 0 };
    (unsafe { DisplayConfigGetDeviceInfo(&mut i.header) } == 0).then_some(i.value)
}
fn hdr(t: Target) -> Option<bool> {
    if let Some(v) = info2(t) {
        return (v & 1 << 4 != 0).then_some(v & 1 << 5 != 0);
    }
    let mut i = Info { header: header::<Info>(ADVANCED_COLOR, t.adapter, t.id), value: 0, encoding: 0, bits: 0 };
    (unsafe { DisplayConfigGetDeviceInfo(&mut i.header) } == 0 && i.value & 1 != 0 && i.value & 1 << 3 == 0).then_some(i.value & 2 != 0)
}
fn preferred(t: Target) -> Option<(u32, u32)> {
    let header = header::<DISPLAYCONFIG_TARGET_PREFERRED_MODE>(DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_PREFERRED_MODE.0, t.adapter, t.id);
    let mut m = DISPLAYCONFIG_TARGET_PREFERRED_MODE { header, ..Default::default() };
    (unsafe { DisplayConfigGetDeviceInfo(&mut m.header) } == 0 && m.width > 0).then_some((m.width, m.height))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Precisa de uma área de trabalho. Não altera nada: reaplica o modo em que a tela já está.
    #[test]
    fn le_a_tela_e_reaplica_o_mesmo_modo() {
        for m in list(true) {
            let s = m.screen.expect("tela ligada tem modo atual");
            println!("{}: {:?}, {} modos, nativo {:?}, HDR {:?}, ddc {:?}", m.instance, s.mode, s.modes.len(), s.native, s.hdr, m.brightness);
            assert!(s.modes.contains(&s.mode));
            set_screen(&m.instance, ScreenChange::Mode { mode: s.mode, rotation: s.rotation, save: false }).unwrap();
        }
    }
}
