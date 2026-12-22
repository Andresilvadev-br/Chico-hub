//! HIDAPI real. Compilado apenas para Windows.
use crate::{HidIo, HidOpener};
use chico_core::model::HidIface;
use chico_core::{Error, Result, tr};
use hidapi::{HidApi, HidDevice, HidError};
use std::ffi::CString;
use std::sync::Mutex;

pub struct Api(Mutex<HidApi>);

impl Api {
    pub fn new() -> Result<Self> {
        HidApi::disable_device_discovery();
        Ok(Api(Mutex::new(HidApi::new().map_err(err)?)))
    }

    pub fn list(&self) -> Result<Vec<HidIface>> {
        let mut api = self.0.lock().unwrap_or_else(|e| e.into_inner());
        api.reset_devices().map_err(err)?;
        api.add_devices(0, 0).map_err(err)?;
        let clean = |s: Option<&str>| s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        Ok(api
            .device_list()
            .map(|d| HidIface {
                path: d.path().to_string_lossy().into_owned(),
                vid: d.vendor_id(),
                pid: d.product_id(),
                usage_page: d.usage_page(),
                usage: d.usage(),
                interface: d.interface_number(),
                serial: clean(d.serial_number()),
                product: clean(d.product_string()),
                manufacturer: clean(d.manufacturer_string()),
                release: d.release_number(),
            })
            .collect())
    }
}

impl HidOpener for Api {
    fn open(&self, i: &HidIface) -> Result<Box<dyn HidIo>> {
        let path = CString::new(i.path.as_str()).map_err(|_| Error::invalid("caminho HID inválido"))?;
        let api = self.0.lock().unwrap_or_else(|e| e.into_inner());
        Ok(Box::new(Io(api.open_path(&path).map_err(err)?)))
    }
}

struct Io(HidDevice);

fn err(e: HidError) -> Error {
    let s = e.to_string();
    // ERROR_DEVICE_NOT_CONNECTED (0x48F) e ERROR_GEN_FAILURE chegam como texto do sistema.
    if s.contains("0x0000048F") || s.contains("not connected") || s.contains("não está conectado") {
        Error::Disconnected
    } else {
        log::warn!("{s}");
        let code = s.split("(0x").nth(1).and_then(|c| c.split(')').next()).map(|c| format!(" (0x{c})")).unwrap_or_default();
        Error::Device(format!("{}{code}", tr("O Windows não conseguiu falar com o aparelho.")))
    }
}

/// ERROR_OPERATION_ABORTED: o Windows cancela a leitura pendente quando termina a thread que a começou.
fn aborted(e: &HidError) -> bool {
    e.to_string().contains("0x000003E3")
}

impl HidIo for Io {
    fn write(&mut self, data: &[u8]) -> Result<()> {
        self.0.write(data).map(|_| ()).map_err(err)
    }
    fn read(&mut self, buf: &mut [u8], timeout_ms: i32) -> Result<usize> {
        match crate::resumed(timeout_ms, aborted, |t| self.0.read_timeout(buf, t)).map_err(err)? {
            0 => Err(Error::Timeout),
            n => Ok(n),
        }
    }
    fn send_feature(&mut self, data: &[u8]) -> Result<()> {
        self.0.send_feature_report(data).map_err(err)
    }
    fn get_feature(&mut self, id: u8, len: usize) -> Result<Vec<u8>> {
        let mut b = vec![0u8; len];
        b[0] = id;
        let n = self.0.get_feature_report(&mut b).map_err(err)?;
        b.truncate(n);
        Ok(b)
    }
    fn get_input(&mut self, id: u8, len: usize) -> Result<Vec<u8>> {
        let mut b = vec![0u8; len];
        b[0] = id;
        let n = self.0.get_input_report(&mut b).map_err(err)?;
        b.truncate(n);
        Ok(b)
    }
}
