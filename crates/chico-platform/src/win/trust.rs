//! Assinatura Authenticode com verificação de revogação.
use super::{unwide, wide};
use crate::Signature;
use std::path::Path;
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::Security::Cryptography::{CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW};
use windows::Win32::Security::WinTrust::*;
use windows_core::PCWSTR;

pub fn verify(file: &Path) -> Signature {
    let path = wide(&file.to_string_lossy());
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(path.as_ptr()),
        ..Default::default()
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_WHOLECHAIN,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut info },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    unsafe {
        let r = WinVerifyTrust(HWND::default(), &mut action, &mut data as *mut _ as *mut _);
        let signer = signer(data.hWVTStateData);
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(HWND::default(), &mut action, &mut data as *mut _ as *mut _);
        let error = (r != 0).then(|| windows_core::Error::from_hresult(windows_core::HRESULT(r)).message().trim().to_string());
        Signature { trusted: r == 0, signer, error }
    }
}

unsafe fn signer(state: HANDLE) -> Option<String> {
    unsafe {
        let p = WTHelperProvDataFromStateData(state);
        if p.is_null() {
            return None;
        }
        let s = WTHelperGetProvSignerFromChain(p, 0, false, 0);
        if s.is_null() {
            return None;
        }
        let c = WTHelperGetProvCertFromChain(s, 0);
        if c.is_null() || (*c).pCert.is_null() {
            return None;
        }
        let mut b = [0u16; 256];
        CertGetNameStringW((*c).pCert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, None, Some(&mut b));
        Some(unwide(&b)).filter(|s| !s.is_empty())
    }
}
