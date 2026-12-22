//! Processos, abertura de endereços e instaladores, início com o Windows.
use super::{err, unwide, wide};
use chico_core::{Error, Result, tr};
use std::path::Path;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, SW_SHOWNORMAL};
use windows_core::{PCWSTR, PWSTR};
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "ChicoHub";

fn exec(file: &str, args: Option<&str>, wait: bool) -> Result<Option<HANDLE>> {
    let (f, a) = (wide(file), args.map(wide));
    let mut i = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | if wait { SEE_MASK_NOCLOSEPROCESS } else { Default::default() },
        lpFile: PCWSTR(f.as_ptr()),
        lpParameters: PCWSTR(a.as_ref().map_or(std::ptr::null(), |a| a.as_ptr())),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    super::audio::com();
    match unsafe { ShellExecuteExW(&mut i) } {
        Ok(()) => Ok((!i.hProcess.is_invalid()).then_some(i.hProcess)),
        Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => {
            Err(Error::invalid(tr("a permissão do Windows não foi concedida; nada foi instalado")))
        }
        Err(e) => Err(err(e)),
    }
}

/// O próprio instalador pede elevação pelo UAC quando precisa; o CHICO HUB nunca roda elevado.
pub fn install(file: &Path) -> Result<u32> {
    let p = file.to_string_lossy();
    let h = if p.to_lowercase().ends_with(".msi") {
        exec("msiexec.exe", Some(&format!("/i \"{p}\"")), true)?
    } else {
        exec(&p, None, true)?
    };
    let Some(h) = h else { return Ok(0) };
    let mut code = 0;
    unsafe {
        WaitForSingleObject(h, INFINITE);
        let r = GetExitCodeProcess(h, &mut code).map_err(err);
        let _ = CloseHandle(h);
        r?;
    }
    Ok(code)
}

pub fn open(target: &str) -> Result<()> {
    let local = target.to_lowercase().ends_with(".exe") && Path::new(target).is_file();
    if !target.starts_with("https://") && !local {
        return Err(Error::invalid(tr("só é possível abrir endereços HTTPS e programas instalados")));
    }
    exec(target, None, false).map(|_| ())
}

pub fn reveal(file: &Path) -> Result<()> {
    if !file.exists() {
        return Err(Error::NotFound(tr("o arquivo não existe mais").into()));
    }
    exec("explorer.exe", Some(&format!("/select,\"{}\"", file.display())), false).map(|_| ())
}

pub fn running() -> Result<Vec<String>> {
    let mut out = vec![];
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map_err(err)?;
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(s, &mut e).is_ok();
        while ok {
            out.push(unwide(&e.szExeFile));
            ok = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
    }
    Ok(out)
}

pub fn path_of(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut b = [0u16; 1024];
        let mut n = b.len() as u32;
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        r.ok()?;
        Some(String::from_utf16_lossy(&b[..n as usize]))
    }
}

/// Descrição gravada no executável ("Google Chrome"), no idioma que ele trouxer.
pub fn product_name(path: &str) -> Option<String> {
    let p = wide(path);
    unsafe {
        let n = GetFileVersionInfoSizeW(PCWSTR(p.as_ptr()), None);
        if n == 0 {
            return None;
        }
        let mut b = vec![0u8; n as usize];
        GetFileVersionInfoW(PCWSTR(p.as_ptr()), None, n, b.as_mut_ptr() as *mut _).ok()?;
        let query = |k: &str| {
            let (mut v, mut n) = (std::ptr::null_mut(), 0u32);
            let ok = VerQueryValueW(b.as_ptr() as *const _, PCWSTR(wide(k).as_ptr()), &mut v, &mut n);
            (ok.as_bool() && !v.is_null() && n > 0).then_some((v as *const u16, n as usize))
        };
        let (t, len) = query(r"\VarFileInfo\Translation")?;
        if len < 4 {
            return None;
        }
        let (v, n) = query(&format!(r"\StringFileInfo\{:04x}{:04x}\FileDescription", *t, *t.add(1)))?;
        Some(unwide(std::slice::from_raw_parts(v, n)).trim().to_string()).filter(|s| !s.is_empty())
    }
}

pub fn foreground_pid() -> u32 {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
    }
    pid
}

pub fn foreground() -> Option<(u32, String)> {
    let pid = foreground_pid();
    path_of(pid).map(|p| (pid, p))
}

pub fn autostart(on: bool) -> Result<()> {
    let k = CURRENT_USER.create(RUN).map_err(err)?;
    if on {
        let exe = std::env::current_exe()?;
        k.set_string(NAME, format!("\"{}\" --bandeja", exe.display())).map_err(err)
    } else {
        match k.remove_value(NAME) {
            Err(e) if e.code() != ERROR_FILE_NOT_FOUND.to_hresult() => Err(err(e)),
            _ => Ok(()),
        }
    }
}

pub fn os() -> String {
    let Ok(k) = LOCAL_MACHINE.open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion") else { return "Windows".into() };
    let s = |v: &str| k.get_string(v).unwrap_or_default();
    let build: u32 = s("CurrentBuild").parse().unwrap_or(0);
    let name = if build >= 22000 { "Windows 11" } else { "Windows 10" };
    format!("{name} {} ({build}.{})", s("DisplayVersion"), k.get_u32("UBR").unwrap_or(0))
}
