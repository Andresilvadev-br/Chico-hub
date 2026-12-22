//! Core Audio: volumes, padrão, sessões por programa e medidores.
use super::{err, shell};
use crate::{AppAudio, AudioSnapshot, Endpoint, Levels};
use chico_core::{Error, Result, tr};
use std::cell::RefCell;
use std::ffi::c_void;
use std::time::{Duration, Instant};
use windows::Win32::Devices::FunctionDiscovery::*;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::Endpoints::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::VT_BLOB;
use windows::Win32::System::WinRT::RoGetActivationFactory;
use windows_core::{GUID, HRESULT, HSTRING, IInspectable, IUnknown, Interface, PCWSTR};

/// Pode ser chamada quantas vezes for preciso em qualquer thread.
pub fn com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

pub fn enumerator() -> Result<IMMDeviceEnumerator> {
    com();
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.map_err(err)
}

pub fn device(id: &str) -> Result<IMMDevice> {
    unsafe { enumerator()?.GetDevice(&HSTRING::from(id)) }
        .map_err(|_| Error::NotFound(tr("dispositivo de áudio não encontrado").into()))
}

fn id_of(d: &IMMDevice) -> windows_core::Result<String> {
    unsafe {
        let p = d.GetId()?;
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const c_void));
        Ok(s)
    }
}

fn prop(d: &IMMDevice, key: &PROPERTYKEY) -> Option<String> {
    unsafe {
        let v = d.OpenPropertyStore(STGM_READ).ok()?.GetValue(key).ok()?;
        let p = PropVariantToStringAlloc(&v).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const c_void));
        s.filter(|s| !s.is_empty())
    }
}

fn format(d: &IMMDevice) -> Option<String> {
    unsafe {
        let v = d.OpenPropertyStore(STGM_READ).ok()?.GetValue(&PKEY_AudioEngine_DeviceFormat).ok()?;
        let i = &v.Anonymous.Anonymous;
        if i.vt != VT_BLOB || (i.Anonymous.blob.cbSize as usize) < size_of::<WAVEFORMATEX>() {
            return None;
        }
        let f = std::ptr::read_unaligned(i.Anonymous.blob.pBlobData as *const WAVEFORMATEX);
        let (hz, bits) = (f.nSamplesPerSec, f.wBitsPerSample);
        let khz = if hz % 1000 == 0 { format!("{}", hz / 1000) } else { format!("{:.1}", hz as f32 / 1000.0).replace('.', ",") };
        Some(format!("{khz} kHz, {bits} bits"))
    }
}

fn each(flow: EDataFlow) -> Result<Vec<IMMDevice>> {
    let e = enumerator()?;
    unsafe {
        let c = e.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE).map_err(err)?;
        let n = c.GetCount().map_err(err)?;
        Ok((0..n).filter_map(|i| c.Item(i).ok()).collect())
    }
}

fn volume(d: &IMMDevice) -> windows_core::Result<IAudioEndpointVolume> {
    unsafe { d.Activate(CLSCTX_ALL, None) }
}

fn pct(v: f32) -> u32 {
    (v * 100.0).round().clamp(0.0, 100.0) as u32
}

struct Sess {
    pid: u32,
    c: IAudioSessionControl2,
}

fn sessions(d: &IMMDevice) -> windows_core::Result<Vec<Sess>> {
    let mut out = vec![];
    unsafe {
        let m: IAudioSessionManager2 = d.Activate(CLSCTX_ALL, None)?;
        let l = m.GetSessionEnumerator()?;
        for i in 0..l.GetCount()? {
            let c: IAudioSessionControl2 = l.GetSession(i)?.cast()?;
            let pid = c.GetProcessId().unwrap_or(0);
            // S_OK significa sons do sistema.
            if pid == 0 || pid == std::process::id() || c.IsSystemSoundsSession() == HRESULT(0) || c.GetState()? == AudioSessionStateExpired {
                continue;
            }
            out.push(Sess { pid, c });
        }
    }
    Ok(out)
}

fn title(path: &str) -> String {
    shell::product_name(path)
        .unwrap_or_else(|| path.rsplit('\\').next().unwrap_or(path).trim_end_matches(".exe").to_string())
}

pub fn snapshot() -> Result<AudioSnapshot> {
    let e = enumerator()?;
    let mut s = AudioSnapshot::default();
    for capture in [false, true] {
        let flow = if capture { eCapture } else { eRender };
        let default = unsafe { e.GetDefaultAudioEndpoint(flow, eConsole) }.ok().and_then(|d| id_of(&d).ok());
        for d in each(flow)? {
            let Ok(id) = id_of(&d) else { continue };
            let Ok(v) = volume(&d) else { continue };
            if !capture {
                for x in sessions(&d).unwrap_or_default() {
                    let Some(path) = shell::path_of(x.pid) else { continue };
                    let Ok(sv) = x.c.cast::<ISimpleAudioVolume>() else { continue };
                    let (vol, muted) = unsafe { (pct(sv.GetMasterVolume().unwrap_or(1.0)), sv.GetMute().is_ok_and(|m| m.as_bool())) };
                    let key = path.to_lowercase();
                    match s.apps.iter_mut().find(|a| a.id == key) {
                        Some(a) => {
                            if !a.pids.contains(&x.pid) {
                                a.pids.push(x.pid);
                            }
                            // Som tocando agora decide a saída mostrada.
                            if unsafe { x.c.GetState() } == Ok(AudioSessionStateActive) {
                                a.output = id.clone();
                            }
                        }
                        None => s.apps.push(AppAudio { name: title(&path), id: key, pids: vec![x.pid], volume: vol, muted, output: id.clone() }),
                    }
                }
            }
            s.endpoints.push(Endpoint {
                name: prop(&d, &PKEY_Device_FriendlyName).unwrap_or_default(),
                device: prop(&d, &PKEY_DeviceInterface_FriendlyName).unwrap_or_default(),
                capture,
                volume: unsafe { v.GetMasterVolumeLevelScalar() }.map(pct).unwrap_or(0),
                muted: unsafe { v.GetMute() }.is_ok_and(|m| m.as_bool()),
                is_default: default.as_deref() == Some(&id),
                format: format(&d).unwrap_or_default(),
                id,
            });
        }
    }
    s.apps.sort_by_key(|a| a.name.to_lowercase());
    Ok(s)
}

pub fn set_endpoint(id: &str, vol: Option<u32>, muted: Option<bool>) -> Result<()> {
    let v = volume(&device(id)?).map_err(err)?;
    unsafe {
        if let Some(x) = vol {
            v.SetMasterVolumeLevelScalar(x.min(100) as f32 / 100.0, std::ptr::null()).map_err(err)?;
        }
        if let Some(m) = muted {
            v.SetMute(m, std::ptr::null()).map_err(err)?;
        }
    }
    Ok(())
}

pub fn set_app(pids: &[u32], vol: Option<u32>, muted: Option<bool>) -> Result<()> {
    let mut found = false;
    for d in each(eRender)? {
        for s in sessions(&d).unwrap_or_default().into_iter().filter(|s| pids.contains(&s.pid)) {
            let v: ISimpleAudioVolume = s.c.cast().map_err(err)?;
            found = true;
            unsafe {
                if let Some(x) = vol {
                    v.SetMasterVolume(x.min(100) as f32 / 100.0, std::ptr::null()).map_err(err)?;
                }
                if let Some(m) = muted {
                    v.SetMute(m, std::ptr::null()).map_err(err)?;
                }
            }
        }
    }
    if found { Ok(()) } else { Err(Error::NotFound(tr("o aplicativo não está mais tocando som").into())) }
}

/// Interface do painel de som do Windows. Não é documentada, mas é a mesma desde o Windows 7.
mod policy {
    #![allow(non_snake_case)]
    use windows_core::{HRESULT, IUnknown, IUnknown_Vtbl, PCWSTR, interface};
    #[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
    pub unsafe trait IPolicyConfig: IUnknown {
        pub fn GetMixFormat(&self) -> HRESULT;
        pub fn GetDeviceFormat(&self) -> HRESULT;
        pub fn ResetDeviceFormat(&self) -> HRESULT;
        pub fn SetDeviceFormat(&self) -> HRESULT;
        pub fn GetProcessingPeriod(&self) -> HRESULT;
        pub fn SetProcessingPeriod(&self) -> HRESULT;
        pub fn GetShareMode(&self) -> HRESULT;
        pub fn SetShareMode(&self) -> HRESULT;
        pub fn GetPropertyValue(&self) -> HRESULT;
        pub fn SetPropertyValue(&self) -> HRESULT;
        pub fn SetDefaultEndpoint(&self, id: PCWSTR, role: i32) -> HRESULT;
    }
}
use policy::IPolicyConfig;
const POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

pub fn set_default(id: &str) -> Result<()> {
    device(id)?;
    let h = HSTRING::from(id);
    unsafe {
        let p: IPolicyConfig = CoCreateInstance(&POLICY_CONFIG, None, CLSCTX_ALL).map_err(err)?;
        for role in [eConsole, eMultimedia, eCommunications] {
            p.SetDefaultEndpoint(PCWSTR(h.as_ptr()), role.0).ok().map_err(err)?;
        }
    }
    Ok(())
}

// Saída por programa: a mesma interface da tela "Volume do aplicativo e preferências do dispositivo".
const APP_POLICY: [GUID; 2] = [
    GUID::from_u128(0xab3d4648_e242_459f_b02f_541c70306324), // 21H2 em diante
    GUID::from_u128(0x2a59116d_6c4f_45e0_a74f_707e3fef9258),
];
/// 6 posições de IInspectable e 19 métodos anteriores.
const SET_PERSISTED: usize = 25;
type SetPersisted = unsafe extern "system" fn(*mut c_void, u32, i32, i32, *mut c_void) -> HRESULT;

pub fn route_app(pids: &[u32], output: Option<&str>) -> Result<()> {
    com();
    let target = match output {
        Some(o) => {
            device(o)?;
            HSTRING::from(format!(r"\\?\SWD#MMDEVAPI#{o}#{{e6327cad-dcec-4949-ae8a-991e976a79d2}}"))
        }
        None => HSTRING::new(),
    };
    unsafe {
        let f: IInspectable = RoGetActivationFactory(&HSTRING::from("Windows.Media.Internal.AudioPolicyConfig")).map_err(err)?;
        let mut raw = std::ptr::null_mut();
        if !APP_POLICY.iter().any(|iid| f.query(iid, &mut raw).is_ok()) || raw.is_null() {
            return Err(Error::unsupported(tr("esta versão do Windows não permite trocar a saída por aplicativo")));
        }
        let own = IUnknown::from_raw(raw);
        let vt = *(raw as *const *const *const c_void);
        let set: SetPersisted = std::mem::transmute(*vt.add(SET_PERSISTED));
        let arg: *mut c_void = std::mem::transmute_copy(&target);
        for pid in pids {
            for role in [eConsole, eMultimedia] {
                set(raw, *pid, eRender.0, role.0, arg).ok().map_err(err)?;
            }
        }
        drop(own);
    }
    Ok(())
}

// Medidores ---------------------------------------------------------------------------------------

struct Meters {
    at: Instant,
    items: Vec<(String, IAudioMeterInformation)>,
}
thread_local!(static METERS: RefCell<Option<Meters>> = const { RefCell::new(None) });

/// Pico por canal desde a última leitura. A lista de sessões é refeita a cada dois segundos.
pub fn default_output() -> Result<String> {
    let d = unsafe { enumerator()?.GetDefaultAudioEndpoint(eRender, eConsole) }.map_err(err)?;
    id_of(&d).map_err(err)
}

pub fn levels() -> Result<Levels> {
    METERS.with(|m| {
        let mut m = m.borrow_mut();
        if m.as_ref().is_none_or(|m| m.at.elapsed() > Duration::from_secs(2)) {
            let mut items = vec![];
            for d in each(eAll)? {
                if let (Ok(id), Ok(i)) = (id_of(&d), unsafe { d.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None) }) {
                    items.push((id, i));
                }
                for s in sessions(&d).unwrap_or_default() {
                    if let (Some(p), Ok(i)) = (shell::path_of(s.pid), s.c.cast()) {
                        items.push((p.to_lowercase(), i));
                    }
                }
            }
            *m = Some(Meters { at: Instant::now(), items });
        }
        let mut out = Levels::new();
        for (id, i) in &m.as_ref().unwrap().items {
            let mut v = [0f32; 8];
            unsafe {
                let n = (i.GetMeteringChannelCount().unwrap_or(0) as usize).min(8);
                if n == 0 || i.GetChannelsPeakValues(&mut v[..n]).is_err() {
                    continue;
                }
                let e = out.entry(id.clone()).or_default();
                e[0] = e[0].max(v[0]);
                e[1] = e[1].max(if n > 1 { v[1] } else { v[0] });
            }
        }
        Ok(out)
    })
}
