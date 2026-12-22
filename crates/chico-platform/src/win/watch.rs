//! Aviso do Windows quando algo é conectado ou removido, sem consulta periódica.
use crate::Change;
use chico_core::{Error, Result};
use std::ffi::c_void;
use windows::Win32::Devices::DeviceAndDriverInstallation::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows_core::{PCWSTR, implement};

type F = Box<dyn Fn(Change) + Send + Sync>;

unsafe extern "system" fn on_device(
    _: HCMNOTIFICATION,
    ctx: *const c_void,
    action: CM_NOTIFY_ACTION,
    _: *const CM_NOTIFY_EVENT_DATA,
    _: u32,
) -> u32 {
    if action == CM_NOTIFY_ACTION_DEVICEINTERFACEARRIVAL || action == CM_NOTIFY_ACTION_DEVICEINTERFACEREMOVAL {
        let f = unsafe { &*(ctx as *const F) };
        f(Change::Devices);
    }
    0
}

#[implement(IMMNotificationClient)]
struct AudioWatch(&'static F);

impl IMMNotificationClient_Impl for AudioWatch_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> windows_core::Result<()> {
        self.0(Change::Audio);
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> windows_core::Result<()> {
        self.0(Change::Audio);
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> windows_core::Result<()> {
        self.0(Change::Audio);
        Ok(())
    }
    fn OnDefaultDeviceChanged(&self, _: EDataFlow, _: ERole, _: &PCWSTR) -> windows_core::Result<()> {
        self.0(Change::Audio);
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &windows::Win32::Foundation::PROPERTYKEY) -> windows_core::Result<()> {
        Ok(())
    }
}

/// Os avisos valem até o processo terminar, por isso o contexto é deliberadamente mantido vivo.
pub fn start(f: F) -> Result<()> {
    let f: &'static F = Box::leak(Box::new(f));
    let filter = CM_NOTIFY_FILTER {
        cbSize: size_of::<CM_NOTIFY_FILTER>() as u32,
        Flags: CM_NOTIFY_FILTER_FLAG_ALL_INTERFACE_CLASSES,
        FilterType: CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE,
        ..Default::default()
    };
    let mut h = HCMNOTIFICATION::default();
    let r = unsafe { CM_Register_Notification(&filter, Some(f as *const F as *const c_void), Some(on_device), &mut h) };
    if r != CR_SUCCESS {
        return Err(Error::Platform(format!("CM_Register_Notification: {}", r.0)));
    }
    let audio = || -> windows_core::Result<()> {
        super::audio::com();
        unsafe {
            let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let c: IMMNotificationClient = AudioWatch(f).into();
            e.RegisterEndpointNotificationCallback(&c)?;
            std::mem::forget((e, c));
        }
        Ok(())
    };
    if let Err(e) = audio() {
        log::warn!("sem aviso de mudança de áudio: {e}");
    }
    Ok(())
}
