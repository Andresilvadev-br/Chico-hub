//! Logitech HID++ 2.0 (e o registro de pareamento HID++ 1.0 dos receptores).
//!
//! O protocolo é autodescritivo: a lista de recursos vem do dispositivo, então nada é presumido a
//! partir do modelo. Formatos conferidos com libratbag (MIT) e com a documentação do Solaar.
use crate::{Driver, HidIo, HidOpener, Info, Paired, Zone, help, pick, rate_choices};
use chico_core::control::{Access, Choice, Control, ControlType, DpiConfig, DpiStage, Rgb};
use chico_core::model::{Battery, DeviceKind, HidIface};
use chico_core::{Error, Result, tr};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::time::{Duration, Instant};

const SHORT: u8 = 0x10;
const LONG: u8 = 0x11;
/// Prazo de resposta. O rádio é rápido, mas um mouse saindo do modo de economia demora mais.
const WAIT: Duration = Duration::from_millis(1200);

/// Nome de venda pelo código do próprio aparelho (sem fio ou USB). Alguns se apresentam com um nome
/// curto que é igual ao de outro produto: o SUPERLIGHT 2 diz "PRO X 2", que também é um headset.
/// Códigos conferidos em leituras de aparelhos reais publicadas pelo Solaar.
fn retail(codes: &[u16]) -> Option<&'static str> {
    codes.iter().find_map(|c| match c {
        0x40A9 | 0xC09B => Some("PRO X SUPERLIGHT 2"),
        0x4093 | 0xC094 => Some("PRO X SUPERLIGHT"),
        _ => None,
    })
}

mod feat {
    pub const DEVICE_INFO: u16 = 0x0003;
    pub const NAME: u16 = 0x0005;
    pub const BATTERY_STATUS: u16 = 0x1000;
    pub const BATTERY_VOLTAGE: u16 = 0x1001;
    pub const UNIFIED_BATTERY: u16 = 0x1004;
    pub const ADC: u16 = 0x1F20;
    pub const DPI: u16 = 0x2201;
    pub const DPI_EXT: u16 = 0x2202;
    pub const RATE: u16 = 0x8060;
    pub const RATE_EXT: u16 = 0x8061;
    pub const COLOR_LED: u16 = 0x8070;
    pub const ONBOARD: u16 = 0x8100;
    pub const SIDETONE: u16 = 0x8300;
}

pub fn is_hidpp(i: &HidIface) -> bool {
    // Mouses e receptores: FF00/0001 (curto) e FF00/0002 (longo). Headsets: FF43/0202.
    (i.usage_page == 0xFF00 && matches!(i.usage, 1 | 2)) || (i.usage_page == 0xFF43 && i.usage & 0xFF == 0x02)
}

const BUSY: &str = "ocupado";

pub struct Link {
    long: Box<dyn HidIo>,
    /// No Windows cada tamanho de relatório é uma coleção separada.
    short: Option<Box<dyn HidIo>>,
    /// Muda a cada pedido (8–15): uma resposta atrasada não é confundida com a do pedido seguinte,
    /// nem a resposta destinada a outro programa com a nossa.
    sw: u8,
}

impl Link {
    pub fn open(ifaces: &[HidIface], opener: &dyn HidOpener) -> Result<Link> {
        let long = pick(ifaces, "HID++", |i| {
            (i.usage_page == 0xFF00 && i.usage == 2) || (i.usage_page == 0xFF43 && i.usage & 0xFF == 2)
        })?;
        let short = ifaces.iter().find(|i| i.usage_page == 0xFF00 && i.usage == 1 && i.interface == long.interface);
        Ok(Link { long: opener.open(long)?, short: short.map(|i| opener.open(i)).transpose()?, sw: 0x0B })
    }

    fn call(&mut self, dev: u8, index: u8, func: u8, params: &[u8]) -> Result<Vec<u8>> {
        // Ocupado: o aparelho pede para tentar de novo.
        for _ in 0..2 {
            match self.once(dev, index, func, params) {
                Err(Error::Device(e)) if e == BUSY => std::thread::sleep(Duration::from_millis(60)),
                r => return r,
            }
        }
        self.once(dev, index, func, params).map_err(|e| if matches!(&e, Error::Device(m) if m == BUSY) { Error::Timeout } else { e })
    }

    fn once(&mut self, dev: u8, index: u8, func: u8, params: &[u8]) -> Result<Vec<u8>> {
        self.sw = 8 | (self.sw + 1) & 7;
        let mut m = [0u8; 20];
        m[..4].copy_from_slice(&[LONG, dev, index, (func << 4) | self.sw]);
        m[4..4 + params.len()].copy_from_slice(params);
        self.long.write(&m)?;
        let deadline = Instant::now() + WAIT;
        let mut b = [0u8; 64];
        loop {
            let left = deadline.saturating_duration_since(Instant::now()).as_millis() as i32;
            if left <= 0 {
                return Err(Error::Timeout);
            }
            let slice = if self.short.is_some() { left.min(25) } else { left };
            let mut got = self.long.read(&mut b, slice);
            if matches!(got, Err(Error::Timeout))
                && let Some(s) = &mut self.short
            {
                got = s.read(&mut b, 1);
            }
            let n = match got {
                Ok(n) => n,
                Err(Error::Timeout) => continue,
                Err(e) => return Err(e),
            };
            let r = &b[..n];
            // Por Bluetooth a conexão direta (FF) responde como 00.
            if n < 7 || (r[1] != dev && !(dev == 0xFF && r[1] == 0)) {
                continue;
            }
            // Erro HID++ 2.0 (0xFF) ou 1.0 (0x8F) referente a esta chamada.
            if (r[2] == 0xFF || r[2] == 0x8F) && r[3] == index && r[4] == m[3] {
                return Err(match (r[2], r[5]) {
                    (0x8F, 0x01 | 0x08 | 0x09) => Error::Timeout,
                    (0xFF, 0x08) => Error::Device(BUSY.into()),
                    (_, code) => Error::Device(format!("{} (HID++ {code:#04x})", tr("o dispositivo recusou o comando"))),
                });
            }
            if r[2] == index && r[3] == m[3] {
                return Ok(r[4..].to_vec());
            }
        }
    }

    /// Leitura de registro HID++ 1.0 (receptor).
    fn register(&mut self, long_answer: bool, reg: u8, params: [u8; 3]) -> Result<Vec<u8>> {
        let sub = if long_answer { 0x83 } else { 0x81 };
        let m = [SHORT, 0xFF, sub, reg, params[0], params[1], params[2]];
        match &mut self.short {
            Some(s) => s.write(&m)?,
            None => self.long.write(&m)?,
        }
        let deadline = Instant::now() + Duration::from_millis(400);
        let mut b = [0u8; 64];
        while Instant::now() < deadline {
            let mut got = self.long.read(&mut b, 20);
            if matches!(got, Err(Error::Timeout))
                && let Some(s) = &mut self.short
            {
                got = s.read(&mut b, 20);
            }
            let n = match got {
                Ok(n) => n,
                Err(Error::Timeout) => continue,
                Err(e) => return Err(e),
            };
            if n >= 7 && b[1] == 0xFF {
                if b[2] == 0x8F && b[3] == sub && b[4] == reg {
                    return Err(Error::Device(tr("posição vazia no receptor").into()));
                }
                if b[2] == sub && b[3] == reg && (!long_answer || b[4] == params[0]) {
                    return Ok(b[4..n].to_vec());
                }
            }
        }
        Err(Error::Timeout)
    }
}

/// Lista os dispositivos pareados sem acordá-los: lê a memória do próprio receptor.
pub fn paired(ifaces: &[HidIface], opener: &dyn HidOpener, bolt: bool) -> Result<Vec<Paired>> {
    let mut link = Link::open(ifaces, opener)?;
    let mut out = vec![];
    for slot in 1..=6u8 {
        let (info, name) = if bolt {
            let info = link.register(true, 0xB5, [0x50 + slot, 0, 0]);
            let name = link.register(true, 0xB5, [0x60 + slot, 1, 0]);
            let name = name.ok().and_then(|n| {
                let len = *n.get(2)? as usize;
                text(n.get(3..(3 + len).min(n.len()))?)
            });
            (info, name)
        } else {
            let info = link.register(true, 0xB5, [0x20 + slot - 1, 0, 0]);
            let name = link.register(true, 0xB5, [0x40 + slot - 1, 0, 0]).ok().and_then(|n| {
                let len = *n.get(1)? as usize;
                text(n.get(2..(2 + len).min(n.len()))?)
            });
            (info, name)
        };
        let info = match info {
            Ok(i) => i,
            Err(Error::Device(_)) => continue,
            // Receptores antigos sem este registro: descobre por resposta direta.
            Err(Error::Timeout) if slot == 1 => return Ok(vec![]),
            Err(Error::Timeout) => continue,
            Err(e) => return Err(e),
        };
        let kind = info.get(if bolt { 1 } else { 7 }).map(|k| k & 0x0F).and_then(|k| match k {
            1 => Some(DeviceKind::Keyboard),
            2 => Some(DeviceKind::Mouse),
            0x0D | 0x0E => Some(DeviceKind::Headset),
            _ => None,
        });
        let unit = if bolt {
            info.get(4..8).map(hexs)
        } else {
            link.register(true, 0xB5, [0x30 + slot - 1, 0, 0]).ok().and_then(|s| s.get(1..5).map(hexs))
        };
        // O código sem fio diz qual é o modelo mesmo com o aparelho dormindo.
        let code = if bolt { info.get(2..4).map(|c| u16::from_le_bytes([c[0], c[1]])) } else { info.get(3..5).map(|c| be(c, 0)) };
        let name = code.and_then(|c| retail(&[c])).map(str::to_string).or(name);
        // Ping HID++ 2.0: root.getProtocolVersion.
        let online = link.call(slot, 0, 1, &[0, 0, 0x5A]).is_ok_and(|r| r.get(2) == Some(&0x5A));
        out.push(Paired { slot, name, kind, online, unit });
    }
    Ok(out)
}

fn hexs(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02X}")).collect()
}
fn text(b: &[u8]) -> Option<String> {
    let s = String::from_utf8_lossy(b).trim_matches(['\0', ' ']).to_string();
    (!s.is_empty()).then_some(s)
}
fn be(b: &[u8], i: usize) -> u16 {
    u16::from_be_bytes([b.get(i).copied().unwrap_or(0), b.get(i + 1).copied().unwrap_or(0)])
}

pub struct Hidpp {
    link: Link,
    dev: u8,
    index: HashMap<u16, Option<u8>>,
    dpi: Option<Vec<u16>>,
    led_effects: Option<Vec<Led>>,
}

#[derive(Clone)]
struct Led {
    location: u16,
    /// Posição do efeito "cor fixa" na tabela da zona.
    fixed: Option<u8>,
}

impl Hidpp {
    /// `dev` é 0xFF para conexão direta ou a posição (1–6) em um receptor.
    pub fn open(ifaces: &[HidIface], opener: &dyn HidOpener, dev: u8) -> Result<Hidpp> {
        let mut h = Hidpp { link: Link::open(ifaces, opener)?, dev, index: HashMap::new(), dpi: None, led_effects: None };
        let v = h.link.call(dev, 0, 1, &[0, 0, 0x5A])?;
        if v.get(2) != Some(&0x5A) || v[0] < 2 {
            return Err(Error::unsupported(tr("este dispositivo usa uma versão antiga do HID++")));
        }
        Ok(h)
    }

    /// Falha de um recurso isolado vira ausência. Sem resposta, confere se o aparelho ainda está lá.
    fn soft<T>(&mut self, r: Result<T>) -> Result<Option<T>> {
        match r {
            Ok(v) => return Ok(Some(v)),
            Err(Error::Timeout) => {
                self.link.call(self.dev, 0, 1, &[0, 0, 0x5A])?;
                log::warn!("HID++: um recurso não respondeu");
            }
            Err(Error::Disconnected) => return Err(Error::Disconnected),
            Err(e) => log::warn!("HID++: {e}"),
        }
        Ok(None)
    }

    fn feature(&mut self, id: u16) -> Result<Option<u8>> {
        if let Some(i) = self.index.get(&id) {
            return Ok(*i);
        }
        let r = self.link.call(self.dev, 0, 0, &id.to_be_bytes())?;
        let i = r.first().copied().filter(|i| *i != 0);
        self.index.insert(id, i);
        Ok(i)
    }

    fn call(&mut self, id: u16, func: u8, p: &[u8]) -> Result<Vec<u8>> {
        let i = self
            .feature(id)?
            .ok_or_else(|| Error::Unsupported(format!("{} ({id:#06x})", tr("recurso ausente neste dispositivo"))))?;
        self.link.call(self.dev, i, func, p)
    }

    /// Valores discretos anunciados pelo sensor (2201 função 1, 2202 função 2).
    fn dpi_list(&mut self) -> Result<Vec<u16>> {
        if let Some(l) = &self.dpi {
            return Ok(l.clone());
        }
        let ext = self.feature(feat::DPI_EXT)?.is_some();
        // A lista é um fluxo de bytes: um valor pode começar numa página e terminar na seguinte.
        let mut raw: Vec<u8> = vec![];
        let mut last = vec![];
        for page in 0..32u8 {
            let (r, skip) = if ext {
                (self.call(feat::DPI_EXT, 2, &[0, 0, page])?, 3)
            } else {
                (self.call(feat::DPI, 1, &[0, 0, page])?, 1)
            };
            let body = r.get(skip..).unwrap_or(&[]);
            // Sensor que ignora o número da página devolve sempre a mesma.
            if !ext && body == last {
                break;
            }
            raw.extend_from_slice(body);
            if raw.as_chunks::<2>().0.contains(&[0, 0]) {
                break;
            }
            last = body.to_vec();
        }
        let l = parse_dpi(&raw);
        if l.is_empty() {
            return Err(Error::Device(tr("o sensor não informou os DPIs aceitos").into()));
        }
        self.dpi = Some(l.clone());
        Ok(l)
    }

    /// 0 = modo do computador, 1 = memória interna.
    fn onboard(&mut self) -> Result<Option<bool>> {
        if self.feature(feat::ONBOARD)?.is_none() {
            return Ok(None);
        }
        Ok(Some(self.call(feat::ONBOARD, 2, &[])?.first() == Some(&1)))
    }

    /// No modo de memória interna o firmware ignora DPI e taxa vindos do computador.
    fn host_mode(&mut self) -> Result<()> {
        if self.onboard()? == Some(true) {
            self.call(feat::ONBOARD, 1, &[2])?;
        }
        Ok(())
    }

    fn name(&mut self) -> Result<Option<String>> {
        let len = self.call(feat::NAME, 0, &[])?.first().copied().unwrap_or(0) as usize;
        let mut name = vec![];
        while name.len() < len {
            let r = self.call(feat::NAME, 1, &[name.len() as u8])?;
            if r.is_empty() {
                break;
            }
            name.extend_from_slice(&r[..r.len().min(len - name.len())]);
        }
        Ok(text(&name))
    }

    fn firmware(&mut self, info: &mut Info, code: &mut [u16; 3]) -> Result<()> {
        if self.feature(feat::DEVICE_INFO)?.is_none() {
            return Ok(());
        }
        let r = self.call(feat::DEVICE_INFO, 0, &[])?;
        let entities = r.first().copied().unwrap_or(0).min(8);
        info.hardware = r.get(7..13).map(hexs).filter(|s| s.chars().any(|c| c != '0'));
        info.serial = r.get(1..5).map(hexs).filter(|s| s.chars().any(|c| c != '0'));
        *code = [be(&r, 7), be(&r, 9), be(&r, 11)];
        for e in 0..entities {
            let f = self.call(feat::DEVICE_INFO, 1, &[e])?;
            if f.first().map(|t| t & 0x0F) == Some(0) && f.len() >= 8 {
                let p = text(&f[1..4]).unwrap_or_default();
                info.firmware = Some(format!("{p} {:02X}.{:02X}.B{:04X}", f[4], f[5], be(&f, 6)).trim().to_string());
                break;
            }
        }
        Ok(())
    }

    fn dpi_controls(&mut self) -> Result<Vec<Control>> {
        let mut out = vec![];
        let ext = self.feature(feat::DPI_EXT)?.is_some();
        if ext || self.feature(feat::DPI)?.is_some() {
            let list = self.dpi_list()?;
            let (xy, lod, cur) = if ext {
                let caps = self.call(feat::DPI_EXT, 1, &[0])?;
                let r = self.call(feat::DPI_EXT, 5, &[0])?;
                let x = if be(&r, 1) == 0 { be(&r, 3) } else { be(&r, 1) };
                let has_y = caps.get(2).is_some_and(|f| f & 1 != 0);
                let y = if !has_y {
                    x
                } else if be(&r, 5) == 0 {
                    be(&r, 7)
                } else {
                    be(&r, 5)
                };
                let lod = caps.get(2).is_some_and(|f| f & 2 != 0).then(|| r.get(9).copied().unwrap_or(0));
                (has_y, lod, (x, y))
            } else {
                let r = self.call(feat::DPI, 2, &[0])?;
                let x = if be(&r, 1) == 0 { be(&r, 3) } else { be(&r, 1) };
                (false, None, (x, x))
            };
            let ty = ControlType::DpiStages {
                min: list[0],
                max: *list.last().unwrap(),
                step: common_step(&list),
                max_stages: 1,
                min_stages: 1,
                xy,
                colors: false,
            };
            let v = DpiConfig { active: 0, stages: vec![DpiStage { x: cur.0, y: cur.1, color: None }] };
            out.push(Control::new("dpi", "sensor", "DPI", help::DPI, ty, json!(v)));
            if let Some(l) = lod {
                let options =
                    vec![Choice::new(0, tr("Baixa")), Choice::new(1, tr("Média")), Choice::new(2, tr("Alta"))];
                out.push(Control::new(
                    "lod",
                    "sensor",
                    tr("Distância de levantamento"),
                    help::LOD,
                    ControlType::Choice { options },
                    json!(l),
                ));
            }
        }
        Ok(out)
    }

    fn rate_control(&mut self) -> Result<Vec<Control>> {
        let mut out = vec![];
        if self.feature(feat::RATE_EXT)?.is_some() {
            let flags = be(&self.call(feat::RATE_EXT, 1, &[])?, 0);
            let cur = self.call(feat::RATE_EXT, 2, &[])?.first().copied().unwrap_or(0) as usize;
            let rates: Vec<u32> = (0..7).filter(|i| flags & (1 << i) != 0).map(|i| EXT_RATES[i]).collect();
            let v = EXT_RATES.get(cur).map(|r| json!(r)).unwrap_or(Value::Null);
            let ty = ControlType::Choice { options: rate_choices(&rates) };
            out.push(Control::new("polling_rate", "sensor", tr("Taxa de resposta"), help::RATE, ty, v));
        } else if self.feature(feat::RATE)?.is_some() {
            let flags = self.call(feat::RATE, 0, &[])?.first().copied().unwrap_or(0);
            let cur = self.call(feat::RATE, 1, &[])?.first().copied().unwrap_or(0) as u32;
            let mut rates: Vec<u32> =
                (0..8u32).filter(|i| flags & (1 << i) != 0 && 1000 % (i + 1) == 0).map(|i| 1000 / (i + 1)).collect();
            rates.sort_unstable();
            let v = 1000u32.checked_div(cur).map_or(Value::Null, Value::from);
            let ty = ControlType::Choice { options: rate_choices(&rates) };
            out.push(Control::new("polling_rate", "sensor", tr("Taxa de resposta"), help::RATE, ty, v));
        }
        Ok(out)
    }

    fn leds(&mut self) -> Result<Vec<Led>> {
        if let Some(l) = &self.led_effects {
            return Ok(l.clone());
        }
        let mut out = vec![];
        if self.feature(feat::COLOR_LED)?.is_some() {
            let zones = self.call(feat::COLOR_LED, 0, &[])?.first().copied().unwrap_or(0).min(16);
            for z in 0..zones {
                let i = self.call(feat::COLOR_LED, 1, &[z])?;
                let n = i.get(3).copied().unwrap_or(0).min(16);
                let mut fixed = None;
                for e in 0..n {
                    if be(&self.call(feat::COLOR_LED, 2, &[z, e])?, 2) == 0x0001 {
                        fixed = Some(e);
                        break;
                    }
                }
                out.push(Led { location: be(&i, 1), fixed });
            }
        }
        self.led_effects = Some(out.clone());
        Ok(out)
    }
}

/// Sequência de u16; valores com os três bits altos ligados são o passo entre o anterior e o próximo.
pub fn parse_dpi(raw: &[u8]) -> Vec<u16> {
    let v: Vec<u16> = raw.as_chunks().0.iter().map(|c| u16::from_be_bytes(*c)).take_while(|v| *v != 0).collect();
    let mut out: Vec<u16> = vec![];
    let mut i = 0;
    while i < v.len() {
        if v[i] >> 13 == 0b111 {
            let step = (v[i] & 0x1FFF) as u32;
            if let (Some(&from), Some(&to)) = (out.last(), v.get(i + 1))
                && step > 0
            {
                let mut x = from as u32 + step;
                while x <= to as u32 {
                    out.push(x as u16);
                    x += step;
                }
            }
            i += 2;
        } else {
            out.push(v[i]);
            i += 1;
        }
    }
    out.dedup();
    out
}

fn common_step(l: &[u16]) -> u16 {
    fn gcd(a: u16, b: u16) -> u16 {
        if b == 0 { a } else { gcd(b, a % b) }
    }
    l.windows(2).fold(0, |g, w| gcd(g, w[1] - w[0])).max(1)
}

const EXT_RATES: [u32; 7] = [125, 250, 500, 1000, 2000, 4000, 8000];

impl Driver for Hidpp {
    fn family(&self) -> &'static str {
        "hidpp"
    }

    fn info(&mut self) -> Result<Info> {
        let mut info = Info::default();
        let mut code = [0u16; 3];
        // Uma parte que falhe não apaga as outras; só a perda do aparelho interrompe.
        let r = self.firmware(&mut info, &mut code);
        self.soft(r)?;
        if self.feature(feat::NAME)?.is_some() {
            let r = self.name();
            info.name = self.soft(r)?.flatten();
        }
        // Só troca o nome curto; o que o aparelho diz por extenso continua valendo.
        if let Some(n) = retail(&code) {
            info.name = Some(n.into());
        }
        Ok(info)
    }

    fn battery(&mut self) -> Result<Option<Battery>> {
        if self.feature(feat::UNIFIED_BATTERY)?.is_some() {
            let r = self.call(feat::UNIFIED_BATTERY, 1, &[])?;
            let charging = matches!(r.get(2), Some(1..=3));
            // Alguns modelos só informam a faixa (cheia, boa, baixa, crítica): sem percentual inventado.
            let percent = r.first().copied().filter(|p| (1..=100).contains(p));
            return Ok(Some(Battery { percent, charging, millivolts: None, from_voltage: false }));
        }
        if self.feature(feat::BATTERY_STATUS)?.is_some() {
            let r = self.call(feat::BATTERY_STATUS, 0, &[])?;
            let percent = r.first().copied().filter(|p| (1..=100).contains(p));
            return Ok(Some(Battery {
                percent,
                charging: matches!(r.get(2), Some(1..=4)),
                millivolts: None,
                from_voltage: false,
            }));
        }
        if self.feature(feat::BATTERY_VOLTAGE)?.is_some() {
            let r = self.call(feat::BATTERY_VOLTAGE, 0, &[])?;
            let mv = be(&r, 0);
            let charging = r.get(2).is_some_and(|f| f & 0x80 != 0);
            return Ok(Some(Battery {
                percent: if charging { None } else { percent_from_mv(mv) },
                charging,
                millivolts: Some(mv),
                from_voltage: true,
            }));
        }
        if self.feature(feat::ADC)?.is_some() {
            let r = self.call(feat::ADC, 0, &[])?;
            let (mv, f) = (be(&r, 0), r.get(2).copied().unwrap_or(0));
            if f & 1 == 0 {
                return Err(Error::Timeout); // headset desligado
            }
            let charging = f & 2 != 0;
            return Ok(Some(Battery {
                percent: if charging { None } else { percent_from_mv(mv) },
                charging,
                millivolts: Some(mv),
                from_voltage: true,
            }));
        }
        Ok(None)
    }

    fn controls(&mut self) -> Result<Vec<Control>> {
        let mut out = vec![];
        let r = self.onboard();
        let onboard = self.soft(r)?.flatten();
        if let Some(on) = onboard {
            out.push(
                Control::new(
                    "onboard",
                    "memory",
                    tr("Memória interna"),
                    tr("Ligada, o mouse usa os perfis gravados nele e ignora as alterações do computador. Desligada, o CHICO HUB controla DPI e taxa de resposta."),
                    ControlType::Toggle,
                    json!(on),
                )
                .note(tr("Ao aplicar DPI ou taxa de resposta, o CHICO HUB desliga a memória interna automaticamente.")),
            );
        }
        let r = self.dpi_controls();
        if let Some(c) = self.soft(r)? {
            out.extend(c);
        }
        let r = self.rate_control();
        if let Some(c) = self.soft(r)? {
            out.extend(c);
        }
        if self.feature(feat::SIDETONE)?.is_some() {
            let r = self.call(feat::SIDETONE, 0, &[]);
            let v = self.soft(r)?.and_then(|r| r.first().copied()).unwrap_or(0);
            let ty = ControlType::Range { min: 0, max: 100, step: 1, unit: "%".into() };
            let c = Control::new("sidetone", "microphone", tr("Retorno do microfone"), help::SIDETONE, ty, json!(v));
            out.push(c);
        }
        if onboard.is_some() {
            out.push(
                Control::new(
                    "buttons",
                    "buttons",
                    tr("Remapeamento de botões"),
                    tr("Reatribuir botões neste modelo exige gravar a memória interna do mouse."),
                    ControlType::Buttons { buttons: vec![], actions: vec![] },
                    Value::Null,
                )
                .access(Access::External)
                .note(tr("Disponível no G HUB ou no Onboard Memory Manager da Logitech.")),
            );
        }
        Ok(out)
    }

    fn fit(&mut self, id: &str, v: &Value) -> Result<Value> {
        if id != "dpi" {
            return Ok(v.clone());
        }
        // O passo do sensor aumenta com o DPI: vale o valor aceito mais próximo do pedido.
        let mut c: DpiConfig = serde_json::from_value(v.clone())?;
        let list = self.dpi_list()?;
        let near = |d: u16| list.iter().copied().min_by_key(|x| x.abs_diff(d)).unwrap_or(d);
        for s in &mut c.stages {
            (s.x, s.y) = (near(s.x), near(s.y));
        }
        Ok(json!(c))
    }

    fn set(&mut self, id: &str, v: &Value) -> Result<()> {
        match id {
            "onboard" => {
                let m = if v.as_bool() == Some(true) { 1 } else { 2 };
                self.call(feat::ONBOARD, 1, &[m])?;
            }
            "dpi" => {
                let c: DpiConfig = serde_json::from_value(v.clone())?;
                let s = c.stages[0];
                let list = self.dpi_list()?;
                if !list.contains(&s.x) || !list.contains(&s.y) {
                    return Err(Error::Invalid(format!("{} DPI: {}", s.x, tr("valor não aceito por este sensor"))));
                }
                self.host_mode()?;
                let (x, y) = (s.x.to_be_bytes(), s.y.to_be_bytes());
                if self.feature(feat::DPI_EXT)?.is_some() {
                    let caps = self.call(feat::DPI_EXT, 1, &[0])?.get(2).copied().unwrap_or(0);
                    let lod = self.call(feat::DPI_EXT, 5, &[0])?.get(9).copied().unwrap_or(0);
                    let y = if caps & 1 != 0 { y } else { [0, 0] };
                    let lod = if caps & 2 != 0 { lod } else { 0 };
                    self.call(feat::DPI_EXT, 6, &[0, x[0], x[1], y[0], y[1], lod])?;
                } else {
                    self.call(feat::DPI, 3, &[0, x[0], x[1]])?;
                }
            }
            "lod" => {
                let l = v.as_u64().unwrap_or(0) as u8;
                self.host_mode()?;
                let r = self.call(feat::DPI_EXT, 5, &[0])?;
                self.call(feat::DPI_EXT, 6, &[0, r[1], r[2], r[5], r[6], l])?;
            }
            "polling_rate" => {
                let hz = v.as_u64().unwrap_or(0) as u32;
                self.host_mode()?;
                if self.feature(feat::RATE_EXT)?.is_some() {
                    let i = EXT_RATES.iter().position(|r| *r == hz).unwrap_or(3) as u8;
                    self.call(feat::RATE_EXT, 3, &[i])?;
                } else {
                    self.call(feat::RATE, 2, &[(1000 / hz.max(125)) as u8])?;
                }
            }
            "sidetone" => {
                self.call(feat::SIDETONE, 1, &[v.as_u64().unwrap_or(0) as u8])?;
            }
            _ => return Err(Error::Unsupported(id.into())),
        }
        Ok(())
    }

    fn zones(&mut self) -> Result<Vec<Zone>> {
        let l = self.leds()?;
        Ok(l.iter()
            .enumerate()
            .filter(|(_, l)| l.fixed.is_some())
            .map(|(i, l)| {
                let name = match l.location {
                    1 => tr("Principal").to_string(),
                    2 => tr("Logotipo").to_string(),
                    3 => tr("Lateral esquerda").to_string(),
                    4 => tr("Lateral direita").to_string(),
                    5 => tr("Frente").to_string(),
                    _ => format!("Zona {}", i + 1),
                };
                Zone { id: i.to_string(), name, leds: 1 }
            })
            .collect())
    }

    fn paint(&mut self, colors: &[Rgb]) -> Result<()> {
        let l = self.leds()?;
        for ((z, led), c) in l.iter().enumerate().filter(|(_, l)| l.fixed.is_some()).zip(colors) {
            // Último byte 0: aplica sem gravar na memória, para não desgastar a flash.
            let mut p = [0u8; 13];
            p[..5].copy_from_slice(&[z as u8, led.fixed.unwrap(), c.0, c.1, c.2]);
            self.call(feat::COLOR_LED, 3, &p)?;
        }
        Ok(())
    }
}

/// Curva de descarga de célula Li-Po usada por mouses e headsets LIGHTSPEED.
pub fn percent_from_mv(mv: u16) -> Option<u8> {
    const C: [(u16, u8); 13] = [
        (4186, 100),
        (4067, 90),
        (3989, 80),
        (3922, 70),
        (3859, 60),
        (3811, 50),
        (3778, 40),
        (3751, 30),
        (3717, 20),
        (3671, 10),
        (3646, 5),
        (3579, 2),
        (3500, 0),
    ];
    if !(3000..=4500).contains(&mv) {
        return None;
    }
    if mv >= C[0].0 {
        return Some(100);
    }
    C.windows(2)
        .find(|w| mv >= w[1].0)
        .map(|w| {
            let ((h, ph), (l, pl)) = (w[0], w[1]);
            (pl as f32 + (ph - pl) as f32 * (mv - l) as f32 / (h - l) as f32).round() as u8
        })
        .or(Some(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{self, SimOpener};

    fn mouse() -> (SimOpener, Vec<HidIface>, sim::HidppHandle) {
        sim::superlight2()
    }

    #[test]
    fn reads_identity_from_device() {
        let (o, i, _) = mouse();
        let mut d = Hidpp::open(&i, &o, 0xFF).unwrap();
        let info = d.info().unwrap();
        assert_eq!(info.name.as_deref(), Some("PRO X SUPERLIGHT 2"), "o aparelho diz PRO X 2, o mesmo nome do headset");
        assert_eq!(info.firmware.as_deref(), Some("MPM 27.01.B0012"));
        let b = d.battery().unwrap().unwrap();
        assert_eq!((b.percent, b.charging), (Some(76), false));
    }

    #[test]
    fn dpi_ranges_with_steps() {
        let raw: Vec<u8> =
            [100u16, 0xE000 | 1, 200, 0xE000 | 50, 400, 0].iter().flat_map(|v| v.to_be_bytes()).collect();
        let l = parse_dpi(&raw);
        assert_eq!(l.first(), Some(&100));
        assert!(l.contains(&157) && l.contains(&250) && !l.contains(&251));
        assert_eq!(l.last(), Some(&400));
        assert!(parse_dpi(&[0xE0, 0x32, 0, 0]).is_empty(), "passo sem início não gera valores");
    }

    #[test]
    fn writes_dpi_and_rate_leaving_onboard_mode() {
        let (o, i, h) = mouse();
        let mut d = Hidpp::open(&i, &o, 0xFF).unwrap();
        assert!(h.lock().onboard);
        d.set("dpi", &json!({"active":0,"stages":[{"x":1600,"y":1600}]})).unwrap();
        d.set("polling_rate", &json!(4000)).unwrap();
        let s = h.lock().clone();
        assert!(!s.onboard);
        assert_eq!((s.dpi_x, s.rate), (1600, 5));
        let c = d.controls().unwrap();
        assert_eq!(c.iter().find(|c| c.id == "polling_rate").unwrap().value, json!(4000));
        assert_eq!(c.iter().find(|c| c.id == "dpi").unwrap().value["stages"][0]["x"], 1600);
    }

    #[test]
    fn dpi_list_survives_page_breaks() {
        let (o, i, h) = mouse();
        let mut d = Hidpp::open(&i, &o, 0xFF).unwrap();
        let l = d.dpi_list().unwrap();
        assert_eq!((l.first(), l.last()), (Some(&100), Some(&32000)));
        assert!([800, 1600, 3200, 9950].iter().all(|x| l.contains(x)) && !l.contains(&1603));
        // 1603 não existe neste sensor: vai o mais próximo.
        let want = json!({"active":0,"stages":[{"x":1603,"y":1603}]});
        let v = d.fit("dpi", &want).unwrap();
        assert_eq!(v["stages"][0]["x"], 1600);
        d.set("dpi", &v).unwrap();
        assert_eq!(h.lock().dpi_x, 1600);
    }

    /// Lista usada nos testes do próprio Solaar, com valores partidos entre as páginas.
    #[test]
    fn dpi_stream_matches_solaar() {
        let hex = |s: &str| (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect::<Vec<_>>();
        let raw = [hex("0064E0100084E02000C4E02000"), hex("E4E0400124E0400164E06001C4"), hex("00000000000000000000000000")].concat();
        assert_eq!(parse_dpi(&raw), [0x64, 0x74, 0x84, 0xA4, 0xC4, 0xE4, 0x124, 0x164, 0x1C4]);
    }

    #[test]
    fn one_broken_feature_does_not_hide_the_rest() {
        let (o, i, h) = mouse();
        h.lock().broken = 0x2202;
        let mut d = Hidpp::open(&i, &o, 0xFF).unwrap();
        let ids: Vec<String> = d.controls().unwrap().into_iter().map(|c| c.id).collect();
        assert_eq!(ids, ["onboard", "polling_rate", "buttons"]);
        h.lock().broken = 0x0003;
        assert_eq!(d.info().unwrap().name.as_deref(), Some("PRO X 2"));
    }

    #[test]
    fn sleeping_device_is_timeout_not_garbage() {
        let (o, i, h) = mouse();
        let mut d = Hidpp::open(&i, &o, 0xFF).unwrap();
        h.lock().asleep = true;
        assert!(matches!(d.battery(), Err(Error::Timeout)));
    }

    #[test]
    fn receiver_lists_paired_units() {
        let (o, i, _) = sim::lightspeed_receiver();
        let p = paired(&i, &o, false).unwrap();
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].name.as_deref(), Some("PRO X SUPERLIGHT 2"), "pelo código sem fio, sem acordar o mouse");
        assert_eq!((p[0].slot, p[0].kind, p[0].online), (1, Some(DeviceKind::Mouse), true));
        let mut d = Hidpp::open(&i, &o, p[0].slot).unwrap();
        assert_eq!(d.info().unwrap().name.as_deref(), Some("PRO X SUPERLIGHT 2"));
    }

    #[test]
    fn voltage_curve_bounds() {
        assert_eq!(percent_from_mv(4200), Some(100));
        assert_eq!(percent_from_mv(3811), Some(50));
        assert_eq!(percent_from_mv(3400), Some(0));
        assert_eq!(percent_from_mv(0), None);
        assert_eq!(percent_from_mv(9000), None);
    }
}
