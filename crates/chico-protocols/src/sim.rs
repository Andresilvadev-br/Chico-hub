//! Aparelhos simulados byte a byte, só para testes. O aplicativo empacotado não habilita este recurso.
use crate::{HidIo, HidOpener};
use chico_core::catalog::Catalog;
use chico_core::model::HidIface;
use chico_core::{Error, Result};
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

type Params = BTreeMap<String, Value>;
type Queue = Arc<Mutex<VecDeque<Vec<u8>>>>;

pub trait Model: Send {
    /// Relatório de saída; devolve os relatórios de entrada que ele provoca.
    fn output(&mut self, _d: &[u8]) -> Vec<Vec<u8>> {
        vec![]
    }
    fn set_feature(&mut self, _d: &[u8]) -> Vec<Vec<u8>> {
        vec![]
    }
    fn get_feature(&mut self, _id: u8, _len: usize) -> Vec<u8> {
        vec![]
    }
    /// Qual coleção HID entrega este relatório.
    fn routes(&self, _i: &HidIface, _r: &[u8]) -> bool {
        true
    }
}

#[derive(Clone)]
pub struct SimOpener {
    model: Arc<Mutex<dyn Model>>,
    queue: Queue,
}

impl SimOpener {
    fn new<M: Model + 'static>(m: M) -> (SimOpener, Arc<Mutex<M>>) {
        let m = Arc::new(Mutex::new(m));
        (SimOpener { model: m.clone(), queue: Queue::default() }, m)
    }
    /// Relatório que o aparelho manda por conta própria.
    pub fn push(&self, r: &[u8]) {
        self.queue.lock().push_back(r.to_vec());
    }
}

impl HidOpener for SimOpener {
    fn open(&self, i: &HidIface) -> Result<Box<dyn HidIo>> {
        Ok(Box::new(SimIo { dev: self.clone(), iface: i.clone() }))
    }
}

struct SimIo {
    dev: SimOpener,
    iface: HidIface,
}

impl HidIo for SimIo {
    fn write(&mut self, d: &[u8]) -> Result<()> {
        let r = self.dev.model.lock().output(d);
        self.dev.queue.lock().extend(r);
        Ok(())
    }
    fn read(&mut self, buf: &mut [u8], _timeout_ms: i32) -> Result<usize> {
        let mut q = self.dev.queue.lock();
        let at = q.iter().position(|r| self.dev.model.lock().routes(&self.iface, r));
        let r = at.and_then(|i| q.remove(i)).ok_or(Error::Timeout)?;
        buf[..r.len()].copy_from_slice(&r);
        Ok(r.len())
    }
    fn send_feature(&mut self, d: &[u8]) -> Result<()> {
        let r = self.dev.model.lock().set_feature(d);
        self.dev.queue.lock().extend(r);
        Ok(())
    }
    fn get_feature(&mut self, id: u8, len: usize) -> Result<Vec<u8>> {
        Ok(self.dev.model.lock().get_feature(id, len))
    }
    fn get_input(&mut self, id: u8, len: usize) -> Result<Vec<u8>> {
        let mut v = vec![0; len];
        v[0] = id;
        Ok(v)
    }
}

fn iface(vid: u16, pid: u16, usage_page: u16, usage: u16, interface: i32) -> HidIface {
    let path = format!(r"\\?\HID#VID_{vid:04X}&PID_{pid:04X}&MI_{interface:02}&COL{usage:02}#sim#{{guid}}");
    HidIface { path, vid, pid, usage_page, usage, interface, ..Default::default() }
}

/// Parâmetros reais do catálogo embutido, para o teste cobrir também a entrada publicada.
fn catalog(vid: u16, pid: u16) -> Params {
    Catalog::embedded().lookup(vid, pid)[0].protocol.clone().unwrap().params
}

fn pad(v: &[u8], n: usize) -> Vec<u8> {
    let mut v = v.to_vec();
    v.resize(n, 0);
    v
}

// Logitech ----------------------------------------------------------------------------------------

#[derive(Clone)]
pub struct HidppState {
    pub onboard: bool,
    pub dpi_x: u16,
    pub dpi_y: u16,
    pub lod: u8,
    pub rate: u8,
    pub asleep: bool,
    /// Recurso que passa a responder com erro.
    pub broken: u16,
    slot: u8,
}
pub type HidppHandle = Arc<Mutex<HidppState>>;

/// O nome, os recursos e os códigos são os de um PRO X SUPERLIGHT 2 real (leitura publicada pelo Solaar).
const NAME: &[u8] = b"PRO X 2";
/// Páginas de 13 bytes como as do aparelho: um valor pode ficar partido entre duas delas.
pub const DPI_LIST: [u16; 16] = [100, 0xE001, 200, 0xE002, 500, 0xE005, 1000, 0xE00A, 2000, 0xE014, 5000, 0xE032, 10000, 0xE064, 32000, 0];
const FEATURES: [u16; 6] = [0x0003, 0x0005, 0x1004, 0x2202, 0x8061, 0x8100];

impl Model for HidppState {
    fn routes(&self, i: &HidIface, r: &[u8]) -> bool {
        (i.usage & 0xFF == 1) == (r[0] == 0x10)
    }
    fn output(&mut self, m: &[u8]) -> Vec<Vec<u8>> {
        // Registros do receptor (HID++ 1.0).
        if m[0] == 0x10 && m[1] == 0xFF && self.slot != 0xFF {
            let ok = |b: &[u8]| vec![pad(&[&[0x11, 0xFF, m[2], m[3], m[4]], b].concat(), 20)];
            return match (m[3], m[4]) {
                (0xB5, 0x20) => ok(&[0, 8, 0x40, 0xA9, 0, 0, 2]),
                (0xB5, 0x30) => ok(&[0xAA, 0xBB, 0xCC, 0xDD]),
                (0xB5, 0x40) => ok(&[&[NAME.len() as u8], NAME].concat()),
                _ => vec![vec![0x10, 0xFF, 0x8F, m[2], m[3], 3, 0]],
            };
        }
        if self.asleep || m[1] != self.slot {
            return vec![];
        }
        let p = &m[4..];
        let func = m[3] >> 4;
        let feat = if m[2] == 0 { 0 } else { FEATURES.get(m[2] as usize - 1).copied().unwrap_or(0xFFFF) };
        if feat != 0 && feat == self.broken {
            return vec![pad(&[0x11, m[1], 0xFF, m[2], m[3], 5], 20)];
        }
        let r: Vec<u8> = match (feat, func) {
            (0, 0) => {
                let id = u16::from_be_bytes([p[0], p[1]]);
                vec![FEATURES.iter().position(|f| *f == id).map_or(0, |i| i as u8 + 1)]
            }
            (0, 1) => vec![4, 2, p[2]],
            (0x0003, 0) => vec![1, 0x12, 0x34, 0x56, 0x78, 0, 3, 0x40, 0xA9, 0xC0, 0x9B, 0, 0],
            (0x0003, 1) => vec![0, b'M', b'P', b'M', 0x27, 0x01, 0x00, 0x12],
            (0x0005, 0) => vec![NAME.len() as u8],
            (0x0005, 1) => NAME[p[0] as usize..].iter().take(16).copied().collect(),
            (0x1004, 1) => vec![76, 4, 0, 0],
            (0x2202, 1) => vec![0, 0, 3],
            (0x2202, 2) => {
                let l: Vec<u8> = DPI_LIST.iter().flat_map(|v| v.to_be_bytes()).collect();
                [vec![p[0], p[1], p[2]], l.chunks(13).nth(p[2] as usize).unwrap_or(&[]).to_vec()].concat()
            }
            (0x2202, 5) => {
                let (x, y) = (self.dpi_x.to_be_bytes(), self.dpi_y.to_be_bytes());
                vec![0, x[0], x[1], 3, 0x20, y[0], y[1], 3, 0x20, self.lod]
            }
            (0x2202, 6) => {
                let steps = crate::hidpp::parse_dpi(&DPI_LIST.iter().flat_map(|v| v.to_be_bytes()).collect::<Vec<_>>());
                if !steps.contains(&u16::from_be_bytes([p[1], p[2]])) {
                    return vec![pad(&[0x11, m[1], 0xFF, m[2], m[3], 2], 20)];
                }
                if !self.onboard {
                    self.dpi_x = u16::from_be_bytes([p[1], p[2]]);
                    self.dpi_y = u16::from_be_bytes([p[3], p[4]]);
                    self.lod = p[5];
                }
                vec![]
            }
            (0x8061, 1) => vec![0, 0x7F],
            (0x8061, 2) => vec![self.rate],
            (0x8061, 3) => {
                if !self.onboard {
                    self.rate = p[0];
                }
                vec![]
            }
            (0x8100, 1) => {
                self.onboard = p[0] == 1;
                vec![]
            }
            (0x8100, 2) => vec![if self.onboard { 1 } else { 2 }],
            _ => return vec![pad(&[0x11, m[1], 0xFF, m[2], m[3], 7], 20)],
        };
        vec![pad(&[&m[..4], &r].concat(), 20)]
    }
}

fn hidpp(slot: u8, pid: u16) -> (SimOpener, Vec<HidIface>, HidppHandle) {
    let st = HidppState { onboard: true, dpi_x: 800, dpi_y: 800, lod: 0, rate: 3, asleep: false, broken: 0, slot };
    let (o, h) = SimOpener::new(st);
    (o, vec![iface(0x046D, pid, 0xFF00, 1, 2), iface(0x046D, pid, 0xFF00, 2, 2)], h)
}
pub fn superlight2() -> (SimOpener, Vec<HidIface>, HidppHandle) {
    hidpp(0xFF, 0xC09B)
}
pub fn lightspeed_receiver() -> (SimOpener, Vec<HidIface>, HidppHandle) {
    hidpp(1, 0xC54D)
}

// Razer -------------------------------------------------------------------------------------------

pub struct RazerState {
    pub corrupt: bool,
    stages: Vec<u8>,
    dpi: [u8; 4],
    poll: u8,
    idle: [u8; 2],
    reply: Vec<u8>,
}
impl Model for RazerState {
    fn set_feature(&mut self, d: &[u8]) -> Vec<Vec<u8>> {
        assert_eq!(crate::razer::crc(d), d[89], "comando com CRC errado");
        let a = &d[9..89];
        let r: Vec<u8> = match (d[7], d[8]) {
            (0, 0x81) => vec![1, 4],
            (0, 0x82) => b"XX2233A44556677".to_vec(),
            (4, 0x86) => self.stages.clone(),
            (4, 0x06) => {
                self.stages = a[..3 + a[2] as usize * 7].to_vec();
                vec![]
            }
            (4, 0x05) => {
                self.dpi.copy_from_slice(&a[1..5]);
                vec![]
            }
            (4, 0x85) => [&[0], &self.dpi[..]].concat(),
            (0, 0xC0) => vec![0, self.poll],
            (0, 0x40) => {
                self.poll = a[1];
                vec![]
            }
            (7, 0x80) => vec![0, 204],
            (7, 0x84) => vec![0, 0],
            (7, 0x83) => self.idle.to_vec(),
            (7, 0x03) => {
                self.idle = [a[0], a[1]];
                vec![]
            }
            _ => {
                self.reply = pad(&[0, 5], 91);
                return vec![];
            }
        };
        let mut m = crate::razer::packet(d[2], d[7], d[8], d[6], &r).to_vec();
        m[1] = 2;
        if self.corrupt {
            m[89] ^= 0xFF;
        }
        self.reply = m;
        vec![]
    }
    fn get_feature(&mut self, _: u8, _: usize) -> Vec<u8> {
        self.reply.clone()
    }
}
pub fn razer() -> (SimOpener, Vec<HidIface>, Params, Arc<Mutex<RazerState>>) {
    let st = |i: u8, d: u16| [i, (d >> 8) as u8, d as u8, (d >> 8) as u8, d as u8, 0, 0];
    let stages = [&[1, 2, 3][..], &st(1, 400), &st(2, 800), &st(3, 1600)].concat();
    let (o, h) = SimOpener::new(RazerState { corrupt: false, stages, dpi: [3, 0x20, 3, 0x20], poll: 8, idle: [1, 0x2C], reply: vec![] });
    let p = json!({"dpi_tid": 31, "dpi_max": 30000, "poll": 2, "battery_tid": 31, "stages": true, "idle": true});
    (o, vec![iface(0x1532, 0x00B6, 1, 6, 1), iface(0x1532, 0x00B6, 1, 2, 0)], serde_json::from_value(p).unwrap(), h)
}

// VXE / ATK ---------------------------------------------------------------------------------------

pub struct CompxState {
    pub mem: [u8; 256],
}
impl Model for CompxState {
    fn output(&mut self, d: &[u8]) -> Vec<Vec<u8>> {
        assert_eq!(d.iter().fold(0u8, |a, b| a.wrapping_add(*b)), 0x55, "soma errada");
        let mut m = [0u8; 17];
        m[..6].copy_from_slice(&d[..6]);
        match d[1] {
            0x08 => {
                let (a, n) = (d[4] as usize, d[5] as usize);
                m[6..6 + n].copy_from_slice(&self.mem[a..a + n]);
            }
            0x04 => m[6..10].copy_from_slice(&[64, 0, 0x0F, 0x1E]),
            _ => return vec![],
        }
        vec![crate::compx::seal(m).to_vec()]
    }
    fn set_feature(&mut self, d: &[u8]) -> Vec<Vec<u8>> {
        assert_eq!(d.iter().fold(0u8, |a, b| a.wrapping_add(*b)), 0x55, "soma errada");
        let (a, n) = (d[4] as usize, d[5] as usize);
        self.mem[a..a + n].copy_from_slice(&d[6..6 + n]);
        vec![d.to_vec()]
    }
}
pub fn compx() -> (SimOpener, Vec<HidIface>, Params, Arc<Mutex<CompxState>>) {
    let mut mem = [0u8; 256];
    for (a, v) in [(0x00, 1u8), (0x02, 4), (0x04, 1), (0xA9, 8), (0xAB, 1), (0xAD, 6), (0xAF, 0), (0xB1, 0), (0xB7, 6), (0xB9, 0)] {
        mem[a] = v;
        mem[a + 1] = 0x55u8.wrapping_sub(v);
    }
    for (i, d) in [400u16, 800, 1600, 3200].into_iter().enumerate() {
        mem[0x0C + i * 4..0x10 + i * 4].copy_from_slice(&crate::compx::encode_dpi(d, d));
        mem[0x2C + i * 4..0x30 + i * 4].copy_from_slice(&[255, 0, 0, 0x56]);
    }
    let (o, h) = SimOpener::new(CompxState { mem });
    (o, vec![iface(0x373B, 0x103F, 1, 2, 0), iface(0x373B, 0x103F, 0xFF02, 2, 1)], catalog(0x373B, 0x103F), h)
}

// Attack Shark ------------------------------------------------------------------------------------

pub struct SharkState {
    dpi: Vec<u8>,
    rate: Vec<u8>,
    allowed: u8,
}
impl Model for SharkState {
    fn routes(&self, i: &HidIface, _: &[u8]) -> bool {
        i.usage_page == 0x0A
    }
    fn set_feature(&mut self, d: &[u8]) -> Vec<Vec<u8>> {
        match d[0] {
            0xA0 => self.allowed = d[1],
            4 => self.dpi = d.to_vec(),
            6 => self.rate = d.to_vec(),
            _ => panic!("relatório inesperado {:#x}", d[0]),
        }
        vec![]
    }
    fn get_feature(&mut self, id: u8, len: usize) -> Vec<u8> {
        match id {
            0xA0 => pad(&[0xA0, 1], 8),
            4 if self.allowed == 4 => self.dpi.clone(),
            6 if self.allowed == 6 => self.rate.clone(),
            0x0C if self.allowed == 0x0C => pad(&[0x0C, 0x0A, 1], len),
            _ => vec![],
        }
    }
}
pub fn attack_shark() -> (SimOpener, Vec<HidIface>, Params, Arc<Mutex<SharkState>>) {
    let mut dpi = vec![0u8; 0x38];
    dpi[..6].copy_from_slice(&[4, 0x38, 1, 0, 1, 0b11]);
    (dpi[8], dpi[9], dpi[24]) = (0x12, 0x25, 1);
    let s: u16 = dpi[3..50].iter().map(|b| *b as u16).sum();
    dpi[50..52].copy_from_slice(&s.to_be_bytes());
    let (o, h) = SimOpener::new(SharkState { dpi, rate: vec![6, 9, 1, 1, !1, 0, 0, 0, 0], allowed: 0 });
    o.queue.lock().push_back(vec![3, 0x55, 0x40, 1, 87]);
    (o, vec![iface(0x1D57, 0xFA60, 0x0A, 0, 2), iface(0x1D57, 0xFA60, 0x0B, 0, 2)], catalog(0x1D57, 0xFA60), h)
}

// Delux -------------------------------------------------------------------------------------------

#[derive(Default)]
pub struct DeluxState {
    /// Pacotes recebidos; `true` quando vieram por relatório de saída.
    pub sent: Vec<(bool, Vec<u8>)>,
    pub ack: Option<u8>,
}
impl DeluxState {
    fn take(&mut self, out: bool, d: &[u8]) -> Vec<Vec<u8>> {
        self.sent.push((out, d.to_vec()));
        vec![vec![3, 0x3D, 0x50, self.ack.unwrap_or(0), 0]]
    }
}
impl Model for DeluxState {
    fn routes(&self, i: &HidIface, _: &[u8]) -> bool {
        i.usage_page == 0x0A
    }
    fn output(&mut self, d: &[u8]) -> Vec<Vec<u8>> {
        self.take(true, d)
    }
    fn set_feature(&mut self, d: &[u8]) -> Vec<Vec<u8>> {
        self.take(false, d)
    }
}
/// O receptor anuncia o teclado das macros antes do mouse.
pub fn delux(pid: u16) -> (SimOpener, Vec<HidIface>, Arc<Mutex<DeluxState>>) {
    let (o, h) = SimOpener::new(DeluxState::default());
    let i = vec![iface(0x1D57, pid, 1, 6, 0), iface(0x1D57, pid, 1, 2, 1), iface(0x1D57, pid, 0x0A, 0, 2), iface(0x1D57, pid, 0x0B, 0, 2), iface(0x1D57, pid, 0xFF00, 1, 2)];
    (o, i, h)
}

// HyperX ------------------------------------------------------------------------------------------

#[derive(Default)]
pub struct DartState {
    pub sent: Vec<Vec<u8>>,
}
impl Model for DartState {
    fn output(&mut self, d: &[u8]) -> Vec<Vec<u8>> {
        self.sent.push(d.to_vec());
        match d[1] {
            0x50 => vec![pad(&[0x50, 0, 0, 0x1D, 0xE2, 0x16, 0x51, 0x09, 8, 0, 1, 1], 64)],
            0x51 => vec![pad(&[0xFF, 3], 64), pad(&[0x51, 0, 0, 3, 57, 0], 64)],
            _ => vec![],
        }
    }
}
pub fn pulsefire_dart() -> (SimOpener, Vec<HidIface>, Params, Arc<Mutex<DartState>>) {
    let (o, h) = SimOpener::new(DartState::default());
    (o, vec![iface(0x0951, 0x16E2, 0xFF13, 0, 1)], catalog(0x0951, 0x16E2), h)
}

pub struct HeadsetState {
    variant: String,
    pub off: bool,
    sleep: u8,
    pub block: [u8; 12],
}
impl Model for HeadsetState {
    fn output(&mut self, d: &[u8]) -> Vec<Vec<u8>> {
        let mv = 3900u16.to_be_bytes();
        match self.variant.as_str() {
            "cloud2" => {
                let r: &[u8] = match d[3] {
                    2 => &[0, mv[0], mv[1], 73],
                    3 => &[0],
                    7 => &[self.sleep],
                    0x22 => {
                        self.sleep = d[4];
                        &[d[4]]
                    }
                    _ => return vec![],
                };
                vec![pad(&[&d[..4], r].concat(), 20)]
            }
            "cloud2k" => match d[15] {
                2 => vec![pad(&[0x0B, 0, 0xBB, 2, 0, 0, 0, 73], 64)],
                3 => vec![pad(&[0x0B, 0, 0xBB, 3, 0], 64)],
                _ => vec![],
            },
            "alpha" => match d[2] {
                3 => vec![pad(&[0x21, 0xBB, 3, self.off as u8], 31)],
                0x0C => vec![pad(&[0x21, 0xBB, 0x0C, 0], 31)],
                0x0B => vec![pad(&[0x21, 0xBB, 0x0B, 73], 31)],
                _ => vec![],
            },
            "cloud3s" if d[3] == 1 => {
                let v: &[u8] = match d[5] {
                    2 => &[if self.off { 1 } else { 2 }],
                    6 => &[73, mv[0], mv[1]],
                    _ => &[0],
                };
                vec![pad(&[&d[..6], v].concat(), 64)]
            }
            "alpha2" => match (d[0], d[1]) {
                (0x52, 1) => vec![pad(&[0x53, 1, !self.off as u8], 64)],
                (0x50, 2) => vec![pad(&[0x51, 2, 73, 0, 0, 0, mv[1], mv[0]], 64)],
                (0x60, 2) => vec![pad(&[&[0x61, 2, 0, 0], &self.block[..]].concat(), 64)],
                (0x60, 1) => {
                    self.block.copy_from_slice(&d[2..14]);
                    let mut ack = pad(&[0xFF, 1], 64);
                    (ack[14], ack[15]) = (0x60, 1);
                    vec![ack]
                }
                _ => vec![],
            },
            _ => vec![],
        }
    }
}
pub fn hyperx_headset(variant: &str) -> (SimOpener, Vec<HidIface>, Params, Arc<Mutex<HeadsetState>>) {
    let mut block = [0u8; 12];
    (block[4], block[5], block[8], block[11]) = (1, 5, 0x80, 1);
    let (o, h) = SimOpener::new(HeadsetState { variant: variant.into(), off: false, sleep: 20, block });
    let (vid, pid, page, usage) = match variant {
        "cloud2" => (0x03F0, 0x0696, 0xFF90, 0x0303),
        "cloud2k" => (0x0951, 0x1718, 0xFF90, 0x0303),
        "alpha" => (0x03F0, 0x098D, 0xFF90, 0x0303),
        "cloud3s" => (0x03F0, 0x02CC, 0x01C0, 1),
        _ => (0x03F0, 0x08BE, 0xFF13, 0xFF00),
    };
    let p = catalog(vid, pid);
    assert_eq!(p["variant"], variant);
    (o, vec![iface(vid, pid, 0x0C, 1, 0), iface(vid, pid, page, usage, 0)], p, h)
}

// Declarativo e VIA -------------------------------------------------------------------------------

pub struct NeptuneState {
    pub sent: Vec<Vec<u8>>,
    preset: u8,
    sleep: u8,
}
impl Model for NeptuneState {
    fn output(&mut self, d: &[u8]) -> Vec<Vec<u8>> {
        self.sent.push(d.to_vec());
        match d[1] {
            0x65 => return vec![pad(&[0x55, 0x65, 55, 0, self.preset, 0, 0, self.sleep], 64)],
            0x21 => self.preset = d[3],
            0x23 => self.sleep = d[3],
            _ => {}
        }
        vec![]
    }
}
pub fn neptune() -> (SimOpener, Vec<HidIface>, Params, Arc<Mutex<NeptuneState>>) {
    let (o, h) = SimOpener::new(NeptuneState { sent: vec![], preset: 0, sleep: 1 });
    (o, vec![iface(0x373B, 0x12D6, 65424, 1, 3)], catalog(0x373B, 0x12D6), h)
}

pub struct ViaState {
    version: u16,
    channel: Option<u8>,
    values: BTreeMap<u8, [u8; 2]>,
}
impl Model for ViaState {
    fn output(&mut self, d: &[u8]) -> Vec<Vec<u8>> {
        let mut r = d[1..33].to_vec();
        match r[0] {
            1 => r[1..3].copy_from_slice(&self.version.to_be_bytes()),
            7..=9 if Some(r[1]) != self.channel => r[0] = 0xFF,
            7 => {
                self.values.insert(r[2], [r[3], r[4]]);
            }
            8 => {
                let v = self.values.get(&r[2]).copied().unwrap_or_default();
                r[3..5].copy_from_slice(&v);
            }
            9 => {}
            _ => r[0] = 0xFF,
        }
        vec![r]
    }
}
pub fn via(version: u16, channel: Option<u8>) -> (SimOpener, Vec<HidIface>, Arc<Mutex<ViaState>>) {
    let (o, h) = SimOpener::new(ViaState { version, channel, values: BTreeMap::new() });
    (o, vec![iface(0x3434, 0x0361, 0xFF60, 0x61, 1)], h)
}
