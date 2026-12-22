//! Cópia de som em tempo real: programa → outra saída, ou microfone → saída.
use super::{audio, err};
use crate::RouteSource;
use chico_core::{Error, Result, tr};
use parking_lot::Mutex;
use std::collections::{HashMap, VecDeque};
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, mpsc};
use std::time::Duration;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0};
use windows::Win32::System::Com::{BLOB, CLSCTX_ALL, IAgileObject, IAgileObject_Impl};
use windows::Win32::System::Variant::VT_BLOB;
use windows_core::{HRESULT, IUnknown, Interface, Ref, implement};

const HZ: u32 = 48_000;
/// 100 ns por milissegundo.
const MS: i64 = 10_000;

struct Ctl {
    gain: AtomicU32,
    stop: AtomicBool,
}

#[derive(Default)]
pub struct Routes(Mutex<HashMap<(RouteSource, String), Arc<Ctl>>>);

impl Routes {
    pub fn set(&self, from: &RouteSource, out: &str, gain: Option<f32>) -> Result<()> {
        let key = (from.clone(), out.to_string());
        let mut m = self.0.lock();
        let alive = |c: &Arc<Ctl>| Arc::strong_count(c) > 1; // a thread ainda segura a outra referência
        match (gain, m.get(&key).filter(|c| alive(c))) {
            (None, _) => {
                if let Some(c) = m.remove(&key) {
                    c.stop.store(true, Relaxed);
                }
            }
            (Some(g), Some(c)) => c.gain.store(g.clamp(0.0, 1.0).to_bits(), Relaxed),
            (Some(g), None) => {
                let c = Arc::new(Ctl { gain: AtomicU32::new(g.clamp(0.0, 1.0).to_bits()), stop: AtomicBool::new(false) });
                let (tx, rx) = mpsc::channel();
                let (c2, k) = (c.clone(), key.clone());
                std::thread::Builder::new().name("rota-de-audio".into()).spawn(move || {
                    if let Err(e) = run(&k.0, &k.1, &c2, &tx) {
                        log::warn!("rota de áudio encerrada: {e}");
                        let _ = tx.send(Err(e));
                    }
                })?;
                rx.recv_timeout(Duration::from_secs(5)).map_err(|_| Error::Timeout)??;
                m.insert(key, c);
            }
        }
        Ok(())
    }
}

impl Drop for Routes {
    fn drop(&mut self) {
        for c in self.0.lock().values() {
            c.stop.store(true, Relaxed);
        }
    }
}

pub(super) fn wave() -> WAVEFORMATEX {
    const IEEE_FLOAT: u16 = 3;
    WAVEFORMATEX {
        wFormatTag: IEEE_FLOAT,
        nChannels: 2,
        nSamplesPerSec: HZ,
        nAvgBytesPerSec: HZ * 8,
        nBlockAlign: 8,
        wBitsPerSample: 32,
        cbSize: 0,
    }
}

#[implement(IActivateAudioInterfaceCompletionHandler, IAgileObject)]
struct Done(mpsc::Sender<()>);
impl IActivateAudioInterfaceCompletionHandler_Impl for Done_Impl {
    fn ActivateCompleted(&self, _: Ref<IActivateAudioInterfaceAsyncOperation>) -> windows_core::Result<()> {
        let _ = self.0.send(());
        Ok(())
    }
}
impl IAgileObject_Impl for Done_Impl {}

fn loopback(pid: u32) -> Result<IAudioClient> {
    let p = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: pid,
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
            },
        },
    };
    let blob = BLOB { cbSize: size_of_val(&p) as u32, pBlobData: &p as *const _ as *mut u8 };
    // O PROPVARIANT aponta para a pilha: não pode ser liberado pelo COM.
    let v = ManuallyDrop::new(PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: ManuallyDrop::new(PROPVARIANT_0_0 { vt: VT_BLOB, Anonymous: PROPVARIANT_0_0_0 { blob }, ..Default::default() }),
        },
    });
    let (tx, rx) = mpsc::channel();
    unsafe {
        let h: IActivateAudioInterfaceCompletionHandler = Done(tx).into();
        let op = ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, &IAudioClient::IID, Some(&*v), &h)
            .map_err(|_| Error::unsupported(tr("copiar o som de um aplicativo exige Windows 10 versão 2004 ou mais nova")))?;
        rx.recv_timeout(Duration::from_secs(3)).map_err(|_| Error::Timeout)?;
        let (mut hr, mut unk) = (HRESULT(0), None::<IUnknown>);
        op.GetActivateResult(&mut hr, &mut unk).map_err(err)?;
        hr.ok().map_err(err)?;
        unk.ok_or(Error::Timeout)?.cast().map_err(err)
    }
}

fn run(from: &RouteSource, out: &str, ctl: &Ctl, ready: &mpsc::Sender<Result<()>>) -> Result<()> {
    audio::com();
    let conv = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
    let f = wave();
    unsafe {
        let (cap, flags) = match from {
            RouteSource::Process(pid) => (loopback(*pid)?, AUDCLNT_STREAMFLAGS_LOOPBACK | conv),
            RouteSource::Capture(id) => (audio::device(id)?.Activate::<IAudioClient>(CLSCTX_ALL, None).map_err(err)?, conv),
        };
        cap.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 100 * MS, 0, &f, None).map_err(err)?;
        let reader: IAudioCaptureClient = cap.GetService().map_err(err)?;
        let ren: IAudioClient = audio::device(out)?.Activate(CLSCTX_ALL, None).map_err(err)?;
        ren.Initialize(AUDCLNT_SHAREMODE_SHARED, conv, 60 * MS, 0, &f, None).map_err(err)?;
        let writer: IAudioRenderClient = ren.GetService().map_err(err)?;
        let size = ren.GetBufferSize().map_err(err)?;
        cap.Start().map_err(err)?;
        ren.Start().map_err(err)?;
        let _ = ready.send(Ok(()));
        let mut ring: VecDeque<f32> = VecDeque::new();
        let mut primed = false;
        let mut gain = f32::from_bits(ctl.gain.load(Relaxed));
        let (pre, max) = (HZ as usize * 2 / 50, HZ as usize * 2 / 10); // 20 ms e 100 ms
        while !ctl.stop.load(Relaxed) {
            while reader.GetNextPacketSize().map_err(err)? > 0 {
                let (mut p, mut n, mut fl) = (std::ptr::null_mut(), 0u32, 0u32);
                reader.GetBuffer(&mut p, &mut n, &mut fl, None, None).map_err(err)?;
                if fl & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || p.is_null() {
                    ring.extend(std::iter::repeat_n(0.0, n as usize * 2));
                } else {
                    ring.extend(std::slice::from_raw_parts(p as *const f32, n as usize * 2));
                }
                reader.ReleaseBuffer(n).map_err(err)?;
            }
            // Relógios diferentes: descarta o excesso para o atraso não crescer.
            if ring.len() > max {
                ring.drain(..ring.len() - pre);
            }
            primed = if primed { !ring.is_empty() } else { ring.len() >= pre };
            let free = size - ren.GetCurrentPadding().map_err(err)?;
            let n = if primed { (ring.len() / 2).min(free as usize) } else { 0 };
            if n > 0 {
                let b = std::slice::from_raw_parts_mut(writer.GetBuffer(n as u32).map_err(err)? as *mut f32, n * 2);
                let to = f32::from_bits(ctl.gain.load(Relaxed));
                for s in b.as_chunks_mut::<2>().0 {
                    gain += (to - gain) * 0.002; // sem estalo ao mexer no volume
                    s[0] = ring.pop_front().unwrap_or(0.0) * gain;
                    s[1] = ring.pop_front().unwrap_or(0.0) * gain;
                }
                writer.ReleaseBuffer(n as u32, 0).map_err(err)?;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = (cap.Stop(), ren.Stop());
    }
    Ok(())
}
