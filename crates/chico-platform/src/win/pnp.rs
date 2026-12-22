//! Árvore de dispositivos pela SetupAPI.
use super::err;
use crate::{Node, edid};
use chico_core::Result;
use chico_core::model::DriverInfo;
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Devices::Properties::*;
use windows::Win32::Foundation::DEVPROPKEY;
use windows_core::{GUID, PCWSTR};

const BUSES: [&str; 7] = [r"USB\", r"HID\", r"BTHENUM\", r"BTHLE\", r"BTHLEDEVICE\", r"DISPLAY\", r"SWD\MMDEVAPI\"];
/// Bateria e conexão que o Windows publica para aparelhos Bluetooth.
const BT_BATTERY: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0x104ea319_6ee2_4701_bd47_8ddbf425bbe5), pid: 2 };
const BT_CONNECTED: DEVPROPKEY = DEVPROPKEY { fmtid: GUID::from_u128(0x83da6326_97a6_4088_9453_a1923f573b29), pid: 15 };

struct Set(HDEVINFO);
impl Drop for Set {
    fn drop(&mut self) {
        unsafe {
            let _ = SetupDiDestroyDeviceInfoList(self.0);
        }
    }
}

struct Dev<'a>(&'a Set, SP_DEVINFO_DATA);

impl Dev<'_> {
    fn raw(&self, key: &DEVPROPKEY) -> Option<(u32, Vec<u8>)> {
        let mut b = vec![0u8; 2048];
        let mut need = 0u32;
        for _ in 0..2 {
            let mut ty = DEVPROPTYPE::default();
            let r = unsafe { SetupDiGetDevicePropertyW(self.0.0, &self.1, key, &mut ty, Some(&mut b), Some(&mut need), 0) };
            if r.is_ok() {
                b.truncate(need as usize);
                return Some((ty.0, b));
            }
            if need as usize <= b.len() {
                return None;
            }
            b.resize(need as usize, 0);
        }
        None
    }
    fn list(&self, key: &DEVPROPKEY) -> Vec<String> {
        let Some((_, b)) = self.raw(key) else { return vec![] };
        let w: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        w.split(|c| *c == 0).filter(|s| !s.is_empty()).map(|s| String::from_utf16_lossy(s).trim().to_string()).collect()
    }
    fn text(&self, key: &DEVPROPKEY) -> Option<String> {
        self.list(key).into_iter().next().filter(|s| !s.is_empty())
    }
    fn byte(&self, key: &DEVPROPKEY) -> Option<u8> {
        self.raw(key)?.1.first().copied()
    }
    fn number(&self, key: &DEVPROPKEY) -> Option<u32> {
        Some(u32::from_le_bytes(self.raw(key)?.1.get(..4)?.try_into().ok()?))
    }
    fn guid(&self, key: &DEVPROPKEY) -> Option<String> {
        let b = self.raw(key)?.1;
        let g = GUID {
            data1: u32::from_le_bytes(b.get(..4)?.try_into().ok()?),
            data2: u16::from_le_bytes(b.get(4..6)?.try_into().ok()?),
            data3: u16::from_le_bytes(b.get(6..8)?.try_into().ok()?),
            data4: b.get(8..16)?.try_into().ok()?,
        };
        Some(format!("{g:?}").to_lowercase())
    }
    fn date(&self, key: &DEVPROPKEY) -> Option<String> {
        let t = u64::from_le_bytes(self.raw(key)?.1.get(..8)?.try_into().ok()?);
        // FILETIME conta centenas de nanossegundos desde 1601.
        let days = (t / 864_000_000_000) as i64 - 134_774;
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
        Some(format!("{:04}-{m:02}-{d:02}", yoe + era * 400 + (m <= 2) as i64))
    }
}

pub fn nodes() -> Result<Vec<Node>> {
    let set = Set(unsafe { SetupDiGetClassDevsW(None, PCWSTR::null(), None, DIGCF_PRESENT | DIGCF_ALLCLASSES) }.map_err(err)?);
    let mut out = vec![];
    for i in 0.. {
        let mut d = SP_DEVINFO_DATA { cbSize: size_of::<SP_DEVINFO_DATA>() as u32, ..Default::default() };
        if unsafe { SetupDiEnumDeviceInfo(set.0, i, &mut d) }.is_err() {
            break;
        }
        let mut b = [0u16; 512];
        if unsafe { SetupDiGetDeviceInstanceIdW(set.0, &d, Some(&mut b), None) }.is_err() {
            continue;
        }
        let id = super::unwide(&b);
        let up = id.to_uppercase();
        if !BUSES.iter().any(|p| up.starts_with(p)) || up.starts_with(r"USB\ROOT_HUB") {
            continue;
        }
        let d = Dev(&set, d);
        let bt = up.starts_with("BTH");
        let class = d.text(&DEVPKEY_Device_Class).unwrap_or_default();
        let bus_name = if class.eq_ignore_ascii_case("Monitor") { monitor_name(&id) } else { d.text(&DEVPKEY_Device_BusReportedDeviceDesc) };
        out.push(Node {
            parent: d.text(&DEVPKEY_Device_Parent),
            container: d.guid(&DEVPKEY_Device_ContainerId),
            name: d.text(&DEVPKEY_Device_FriendlyName).or_else(|| d.text(&DEVPKEY_Device_DeviceDesc)),
            bus_name,
            manufacturer: d.text(&DEVPKEY_Device_Manufacturer),
            hardware_ids: d.list(&DEVPKEY_Device_HardwareIds),
            driver: DriverInfo {
                description: d.text(&DEVPKEY_Device_DeviceDesc),
                provider: d.text(&DEVPKEY_Device_DriverProvider),
                version: d.text(&DEVPKEY_Device_DriverVersion),
                date: d.date(&DEVPKEY_Device_DriverDate),
                inf: d.text(&DEVPKEY_Device_DriverInfPath),
                problem: d.number(&DEVPKEY_Device_ProblemCode).unwrap_or(0),
            },
            battery: if bt { d.byte(&BT_BATTERY).filter(|p| *p <= 100) } else { None },
            bt_connected: if bt { d.byte(&BT_CONNECTED).map(|v| v != 0) } else { None },
            class,
            id,
        });
    }
    Ok(out)
}

fn monitor_name(id: &str) -> Option<String> {
    let k = windows_registry::LOCAL_MACHINE.open(format!(r"SYSTEM\CurrentControlSet\Enum\{id}\Device Parameters")).ok()?;
    edid::name(&k.get_value("EDID").ok()?)
}
