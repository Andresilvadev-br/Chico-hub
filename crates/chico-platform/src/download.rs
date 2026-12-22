//! Download retomável, com conferência de tamanho e SHA-256. O arquivo só ganha o nome final depois
//! de conferido.
use chico_core::{Error, Result, tr};
use sha2::Digest;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub struct Request<'a> {
    pub url: &'a str,
    pub dir: &'a Path,
    pub file: &'a str,
    pub sha256: Option<&'a str>,
}

const MAX: u64 = 4 << 30;

/// `progress(recebido, total)`. Interrompido por `cancel`, mantém o parcial para retomar depois.
pub fn fetch(r: &Request, cancel: &AtomicBool, progress: &mut dyn FnMut(u64, Option<u64>)) -> Result<PathBuf> {
    if !r.url.starts_with("https://") && !(cfg!(test) && r.url.starts_with("http://127.0.0.1:")) {
        return Err(Error::Untrusted(tr("endereço de download sem HTTPS").into()));
    }
    if r.file.is_empty() || r.file.contains(['/', '\\', ':']) || r.file.starts_with('.') {
        return Err(Error::invalid("nome de arquivo inválido"));
    }
    std::fs::create_dir_all(r.dir)?;
    let part = r.dir.join(format!("{}.parcial", r.file));
    let done = r.dir.join(r.file);
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(!cfg!(test))
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .http_status_as_error(false)
        .user_agent(concat!("ChicoHub/", env!("CARGO_PKG_VERSION")))
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .provider(ureq::tls::TlsProvider::NativeTls)
                .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into();
    let mut attempt = 0;
    loop {
        match pull(&agent, r, &part, cancel, progress) {
            Ok(()) => break,
            Err(Error::Network(m)) if attempt < 4 && !cancel.load(Ordering::Relaxed) => {
                attempt += 1;
                log::warn!("download interrompido, tentativa {attempt}: {m}");
                std::thread::sleep(Duration::from_millis(if cfg!(test) { 10 } else { 1000 << attempt }));
            }
            Err(e) => return Err(e),
        }
    }
    if let Some(want) = r.sha256 {
        let got = sha256(&part)?;
        if !got.eq_ignore_ascii_case(want) {
            let _ = std::fs::remove_file(&part);
            return Err(Error::Untrusted(tr("o arquivo baixado não é o publicado pelo fabricante e foi apagado").into()));
        }
    }
    let _ = std::fs::remove_file(&done);
    std::fs::rename(&part, &done)?;
    Ok(done)
}

pub fn sha256(p: &Path) -> Result<String> {
    let mut h = sha2::Sha256::new();
    std::io::copy(&mut File::open(p)?, &mut h)?;
    Ok(hex::encode(h.finalize()))
}

fn pull(
    agent: &ureq::Agent,
    r: &Request,
    part: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<()> {
    let net = |e: ureq::Error| Error::Network(format!("{}: {e}", tr("falha na conexão")));
    let mut f = OpenOptions::new().create(true).write(true).truncate(false).open(part)?;
    let mut at = f.seek(SeekFrom::End(0))?;
    let mut q = agent.get(r.url);
    if at > 0 {
        q = q.header("Range", format!("bytes={at}-"));
    }
    let mut res = q.call().map_err(net)?;
    let num = |v: Option<&ureq::http::HeaderValue>| v.and_then(|v| v.to_str().ok()).and_then(|s| s.parse::<u64>().ok());
    let len = num(res.headers().get("content-length"));
    let total = match res.status().as_u16() {
        206 => {
            let range = res.headers().get("content-range").and_then(|v| v.to_str().ok()).unwrap_or("");
            if !range.starts_with(&format!("bytes {at}-")) {
                f.set_len(0)?;
                return Err(Error::Network(tr("o servidor retomou no ponto errado").into()));
            }
            len.map(|l| l + at)
        }
        200 => {
            f.set_len(0)?;
            f.seek(SeekFrom::Start(0))?;
            at = 0;
            len
        }
        // O parcial já está completo ou não vale mais.
        416 => {
            f.set_len(0)?;
            return Err(Error::Network(tr("o arquivo mudou no servidor").into()));
        }
        s @ (408 | 429 | 500..=599) => return Err(Error::Network(format!("HTTP {s}"))),
        s => return Err(Error::Device(format!("{} (HTTP {s})", tr("o fabricante não entregou o arquivo")))),
    };
    if total.is_some_and(|t| t > MAX) {
        return Err(Error::invalid(tr("arquivo grande demais")));
    }
    let mut body = res.body_mut().with_config().limit(MAX).reader();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Invalid(tr("download cancelado").into()));
        }
        let n = body.read(&mut buf).map_err(|e| Error::Network(e.to_string()))?;
        if n == 0 {
            break;
        }
        f.write_all(&buf[..n])?;
        at += n as u64;
        progress(at, total);
    }
    if total.is_some_and(|t| t != at) {
        return Err(Error::Network(tr("a transferência terminou antes do fim").into()));
    }
    f.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::net::TcpListener;

    /// Servidor que derruba a primeira conexão no meio e aceita retomada.
    fn server(body: Vec<u8>, drop_first: bool) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://127.0.0.1:{}/f.exe", l.local_addr().unwrap().port());
        std::thread::spawn(move || {
            for (n, s) in l.incoming().enumerate() {
                let mut s = s.unwrap();
                let mut from = 0;
                for line in BufReader::new(s.try_clone().unwrap()).lines() {
                    let line = line.unwrap().to_lowercase();
                    if let Some(r) = line.strip_prefix("range: bytes=") {
                        from = r.trim_end_matches('-').parse().unwrap();
                    }
                    if line.is_empty() {
                        break;
                    }
                }
                let rest = &body[from..];
                let head = if from > 0 {
                    format!("HTTP/1.1 206 P\r\nContent-Range: bytes {from}-{}/{}\r\n", body.len() - 1, body.len())
                } else {
                    "HTTP/1.1 200 OK\r\n".into()
                };
                write!(s, "{head}Content-Length: {}\r\nConnection: close\r\n\r\n", rest.len()).unwrap();
                let end = if drop_first && n == 0 { rest.len() / 3 } else { rest.len() };
                let _ = s.write_all(&rest[..end]);
            }
        });
        url
    }
    fn body() -> Vec<u8> {
        (0..400_000u32).map(|i| (i * 7 % 251) as u8).collect()
    }

    #[test]
    fn resumes_after_a_drop_and_checks_the_hash() {
        let b = body();
        let sha = hex::encode(sha2::Sha256::digest(&b));
        let url = server(b.clone(), true);
        let dir = tempfile::tempdir().unwrap();
        let mut seen = vec![];
        let r = Request { url: &url, dir: dir.path(), file: "f.exe", sha256: Some(&sha) };
        let p = fetch(&r, &AtomicBool::new(false), &mut |a, t| seen.push((a, t))).unwrap();
        assert_eq!(std::fs::read(p).unwrap(), b);
        assert_eq!(seen.last(), Some(&(400_000, Some(400_000))));
    }

    #[test]
    fn wrong_hash_leaves_nothing_behind() {
        let url = server(body(), false);
        let dir = tempfile::tempdir().unwrap();
        let r = Request { url: &url, dir: dir.path(), file: "f.exe", sha256: Some(&"0".repeat(64)) };
        assert!(matches!(fetch(&r, &AtomicBool::new(false), &mut |_, _| {}), Err(Error::Untrusted(_))));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn cancel_keeps_the_partial() {
        let url = server(body(), false);
        let dir = tempfile::tempdir().unwrap();
        let c = AtomicBool::new(false);
        let r = Request { url: &url, dir: dir.path(), file: "f.exe", sha256: None };
        assert!(fetch(&r, &c, &mut |_, _| c.store(true, Ordering::Relaxed)).is_err());
        assert!(dir.path().join("f.exe.parcial").exists() && !dir.path().join("f.exe").exists());
        c.store(false, Ordering::Relaxed);
        assert_eq!(std::fs::read(fetch(&r, &c, &mut |_, _| {}).unwrap()).unwrap(), body());
    }

    #[test]
    fn refuses_plain_http_and_paths() {
        let d = Path::new("/nao-existe");
        for (url, file) in [("http://example.com/a.exe", "a.exe"), ("https://example.com/a", "..\\a.exe"), ("https://example.com/a", "")] {
            assert!(fetch(&Request { url, dir: d, file, sha256: None }, &AtomicBool::new(false), &mut |_, _| {}).is_err());
        }
    }
}
