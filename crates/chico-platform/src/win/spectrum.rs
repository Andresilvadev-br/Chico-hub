//! Escuta a saída padrão em loopback. O som não é gravado nem sai da memória do processo.
use super::{audio, err};
use crate::spectrum::{Analyzer, Spectrum};
use chico_core::Result;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::CLSCTX_ALL;

/// Intervalo entre leituras enviadas à interface.
const EVERY: Duration = Duration::from_millis(33);

pub fn run(on: &AtomicBool, sink: &dyn Fn(Spectrum)) -> Result<()> {
    audio::com();
    while on.load(Relaxed) {
        session(on, sink)?;
    }
    Ok(())
}

/// Volta quando a saída padrão muda, para reabrir na nova.
fn session(on: &AtomicBool, sink: &dyn Fn(Spectrum)) -> Result<()> {
    let f = super::route::wave();
    let conv = AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
    let id = audio::default_output()?;
    let mut a = Analyzer::new(f.nSamplesPerSec);
    unsafe {
        let c: IAudioClient = audio::device(&id)?.Activate(CLSCTX_ALL, None).map_err(err)?;
        c.Initialize(AUDCLNT_SHAREMODE_SHARED, conv, 1_000_000, 0, &f, None).map_err(err)?;
        let r: IAudioCaptureClient = c.GetService().map_err(err)?;
        c.Start().map_err(err)?;
        let (mut heard, mut quiet, mut checked) = (Instant::now(), false, Instant::now());
        while on.load(Relaxed) {
            while r.GetNextPacketSize().map_err(err)? > 0 {
                let (mut p, mut n, mut fl) = (std::ptr::null_mut(), 0u32, 0u32);
                r.GetBuffer(&mut p, &mut n, &mut fl, None, None).map_err(err)?;
                if fl & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 == 0 && !p.is_null() {
                    a.push(std::slice::from_raw_parts(p as *const f32, n as usize * 2));
                    heard = Instant::now();
                }
                r.ReleaseBuffer(n).map_err(err)?;
            }
            // Sem som o Windows não entrega pacotes: manda um último quadro zerado e silencia.
            if heard.elapsed() < Duration::from_millis(120) {
                sink(a.read());
                quiet = false;
            } else if !quiet {
                a.silence();
                sink(a.read());
                quiet = true;
            }
            if checked.elapsed() > Duration::from_secs(1) {
                checked = Instant::now();
                if audio::default_output()? != id {
                    break;
                }
            }
            std::thread::sleep(EVERY);
        }
        let _ = c.Stop();
    }
    Ok(())
}
