//! Catálogo de fabricantes, modelos e softwares oficiais, mais os pacotes de dispositivo.
use crate::model::{CompatLevel, Connection, DeviceKind};
use crate::signing::{self, TrustedKey};
use crate::{Error, Result, tr};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const SCHEMA: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Vendor {
    pub id: String,
    pub name: String,
    #[serde(with = "hex16_vec")]
    pub vids: Vec<u16>,
    /// VIDs de fabricantes de chip usados por várias marcas não identificam a marca.
    #[serde(with = "hex16_vec")]
    pub shared_vids: Vec<u16>,
    pub site: Option<String>,
    pub software: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Software {
    pub id: String,
    pub name: String,
    pub vendor: String,
    /// `app`, `driver`, `firmware` ou `web`.
    pub kind: String,
    /// Página oficial. Sempre presente; é o caminho quando não há download direto verificado.
    pub page: String,
    pub download: Option<Download>,
    /// Prefixos de DisplayName no registro de desinstalação.
    pub detect: Vec<String>,
    pub executable: Option<String>,
    /// Processos que disputam o controle do mesmo hardware.
    pub conflicts: Vec<String>,
    /// Aviso do fabricante que o usuário deve ler antes de baixar.
    pub notice: Option<String>,
    pub evidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Download {
    pub url: String,
    pub file: String,
    pub version: String,
    /// Presente apenas em URLs versionadas; nas "sempre a última" vale a assinatura Authenticode.
    pub sha256: Option<String>,
    /// Trechos aceitos no nome do assinante Authenticode.
    pub signers: Vec<String>,
    /// `exe`, `msi` ou `zip`.
    pub format: String,
    pub min_build: u32,
    /// Arquiteturas aceitas (`x64`, `arm64`).
    pub arch: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Protocol {
    pub family: String,
    pub params: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Validation {
    pub date: String,
    pub firmware: String,
    pub by: String,
    /// Controles confirmados em hardware físico.
    pub controls: Vec<String>,
    pub complete: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DeviceEntry {
    pub vendor: String,
    pub name: String,
    pub kind: DeviceKind,
    #[serde(with = "hex16")]
    pub vid: u16,
    #[serde(with = "hex16_vec")]
    pub pids: Vec<u16>,
    pub connection: Option<Connection>,
    pub protocol: Option<Protocol>,
    pub software: Vec<String>,
    pub evidence: String,
    pub validated: Option<Validation>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Catalog {
    pub schema: u32,
    /// Data no formato AAAAMMDDNN; só avança.
    pub version: u64,
    pub vendors: Vec<Vendor>,
    pub software: Vec<Software>,
    pub devices: Vec<DeviceEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DevicePack {
    pub schema: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub vendors: Vec<Vendor>,
    pub devices: Vec<DeviceEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PackStatus {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub file: String,
    pub sha256: String,
    /// `signed`, `approved`, `pending` ou `invalid`.
    pub trust: String,
    pub devices: usize,
    pub error: Option<String>,
}

impl Catalog {
    pub fn embedded() -> Catalog {
        let mut c: Catalog =
            serde_json::from_str(include_str!("../../../catalog/catalog.json")).expect("catalog.json inválido");
        let d: Vec<DeviceEntry> =
            serde_json::from_str(include_str!("../../../catalog/devices.json")).expect("devices.json inválido");
        c.devices.extend(d);
        c
    }

    /// Aceita um catálogo remoto somente assinado, mais novo e estruturalmente válido.
    pub fn from_signed(bytes: &[u8], keys: &[TrustedKey], current: u64) -> Result<Catalog> {
        let env: signing::Envelope = serde_json::from_slice(bytes)?;
        let c: Catalog = serde_json::from_slice(&signing::open(&env, keys)?)?;
        c.check()?;
        if c.version <= current {
            return Err(Error::invalid(tr("o catálogo recebido não é mais novo que o atual")));
        }
        Ok(c)
    }

    pub fn check(&self) -> Result<()> {
        if self.schema != SCHEMA {
            return Err(Error::invalid(tr("versão de catálogo não suportada; atualize o CHICO HUB")));
        }
        let soft: std::collections::HashSet<_> = self.software.iter().map(|s| s.id.as_str()).collect();
        let vend: std::collections::HashSet<_> = self.vendors.iter().map(|s| s.id.as_str()).collect();
        for s in &self.software {
            let urls = std::iter::once(&s.page).chain(s.download.iter().map(|d| &d.url));
            for u in urls {
                if !u.starts_with("https://") {
                    return Err(Error::Invalid(format!("{}: endereço sem HTTPS: {u}", s.id)));
                }
            }
            if let Some(d) = &s.download
                && d.signers.is_empty()
                && d.sha256.is_none()
            {
                return Err(Error::Invalid(format!("{}: download sem assinante nem SHA-256", s.id)));
            }
        }
        for id in self.vendors.iter().flat_map(|v| &v.software).chain(self.devices.iter().flat_map(|d| &d.software)) {
            if !soft.contains(id.as_str()) {
                return Err(Error::Invalid(format!("software inexistente no catálogo: {id}")));
            }
        }
        for d in &self.devices {
            check_device(d)?;
            if !vend.contains(d.vendor.as_str()) {
                return Err(Error::Invalid(format!("{}: fabricante inexistente: {}", d.name, d.vendor)));
            }
        }
        Ok(())
    }

    pub fn lookup(&self, vid: u16, pid: u16) -> Vec<&DeviceEntry> {
        self.devices.iter().filter(|d| d.vid == vid && d.pids.contains(&pid)).collect()
    }
    pub fn vendor(&self, id: &str) -> Option<&Vendor> {
        self.vendors.iter().find(|v| v.id == id)
    }
    /// Só responde quando o VID pertence a uma única marca.
    pub fn vendor_by_vid(&self, vid: u16) -> Option<&Vendor> {
        self.vendors.iter().find(|v| v.vids.contains(&vid))
    }
    pub fn vendor_by_name(&self, text: &str) -> Option<&Vendor> {
        let t = text.to_lowercase();
        self.vendors.iter().find(|v| t.split(|c: char| !c.is_alphanumeric()).any(|w| w == v.name.to_lowercase()))
    }
    pub fn software(&self, id: &str) -> Option<&Software> {
        self.software.iter().find(|s| s.id == id)
    }

    pub fn add_pack(&mut self, p: DevicePack) {
        for v in p.vendors {
            if self.vendor(&v.id).is_none() {
                self.vendors.push(v);
            }
        }
        // O pacote substitui a entrada embutida do mesmo VID/PID.
        for d in p.devices {
            for e in self.devices.iter_mut().filter(|e| e.vid == d.vid) {
                e.pids.retain(|pid| !d.pids.contains(pid));
            }
            self.devices.push(d);
        }
        self.devices.retain(|d| !d.pids.is_empty());
    }
}

fn check_device(d: &DeviceEntry) -> Result<()> {
    if d.name.trim().is_empty() || d.vid == 0 || d.pids.is_empty() {
        return Err(Error::Invalid(format!("entrada de dispositivo incompleta: {:?}", d.name)));
    }
    if d.protocol.is_some() && d.evidence.trim().is_empty() {
        return Err(Error::Invalid(format!("{}: protocolo sem fonte declarada", d.name)));
    }
    Ok(())
}

/// Lê um pacote e decide a confiança. Pacotes sem assinatura exigem aprovação explícita pelo hash.
pub fn read_pack(file: &str, bytes: &[u8], keys: &[TrustedKey], approved: &[String]) -> (PackStatus, Option<DevicePack>) {
    let sha = hex::encode(<sha2::Sha256 as sha2::Digest>::digest(bytes));
    let mut st = PackStatus {
        id: String::new(),
        name: file.into(),
        version: String::new(),
        author: String::new(),
        file: file.into(),
        sha256: sha.clone(),
        trust: "invalid".into(),
        devices: 0,
        error: None,
    };
    let parsed = (|| -> Result<(DevicePack, bool)> {
        let (raw, signed) = match serde_json::from_slice::<signing::Envelope>(bytes) {
            Ok(env) => (signing::open(&env, keys)?, true),
            Err(_) => (bytes.to_vec(), false),
        };
        let p: DevicePack = serde_json::from_slice(&raw)?;
        if p.schema != SCHEMA {
            return Err(Error::invalid(tr("versão de pacote não suportada")));
        }
        for d in &p.devices {
            check_device(d)?;
        }
        Ok((p, signed))
    })();
    match parsed {
        Err(e) => {
            st.error = Some(e.to_string());
            (st, None)
        }
        Ok((p, signed)) => {
            st.id = p.id.clone();
            st.name = p.name.clone();
            st.version = p.version.clone();
            st.author = p.author.clone();
            st.devices = p.devices.len();
            let ok = signed || approved.contains(&sha);
            st.trust = if signed { "signed" } else if ok { "approved" } else { "pending" }.into();
            (st, ok.then_some(p))
        }
    }
}

/// Nível exibido na Central de Compatibilidade. Verde exige registro de validação física completa.
pub fn level(entry: Option<&DeviceEntry>, has_native: bool, known: bool) -> CompatLevel {
    match entry {
        Some(e) if has_native && e.validated.as_ref().is_some_and(|v| v.complete) => CompatLevel::Green,
        _ if has_native => CompatLevel::Yellow,
        Some(_) => CompatLevel::Blue,
        None if known => CompatLevel::Blue,
        None => CompatLevel::Gray,
    }
}

mod hex16 {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &u16, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("{v:04X}"))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
        let s = String::deserialize(d)?;
        u16::from_str_radix(&s, 16).map_err(serde::de::Error::custom)
    }
}
mod hex16_vec {
    use serde::{Deserialize, Deserializer, Serializer, ser::SerializeSeq};
    pub fn serialize<S: Serializer>(v: &[u16], s: S) -> Result<S::Ok, S::Error> {
        let mut q = s.serialize_seq(Some(v.len()))?;
        for x in v {
            q.serialize_element(&format!("{x:04X}"))?;
        }
        q.end()
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u16>, D::Error> {
        Vec::<String>::deserialize(d)?
            .iter()
            .map(|s| u16::from_str_radix(s, 16).map_err(serde::de::Error::custom))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_catalog_is_consistent() {
        let c = Catalog::embedded();
        c.check().unwrap();
        assert!(c.vendors.len() >= 40);
        // Nenhum VID exclusivo pode pertencer a duas marcas.
        let mut seen = std::collections::HashMap::new();
        for v in &c.vendors {
            for vid in &v.vids {
                assert!(seen.insert(vid, &v.id).is_none(), "VID {vid:04X} duplicado");
            }
        }
    }

    #[test]
    fn nothing_is_green_without_physical_evidence() {
        let c = Catalog::embedded();
        for d in &c.devices {
            let l = level(Some(d), d.protocol.is_some(), true);
            assert_eq!(l == CompatLevel::Green, d.validated.as_ref().is_some_and(|v| v.complete), "{}", d.name);
        }
    }

    #[test]
    fn remote_catalog_must_be_signed_and_newer() {
        let (sk, pk) = signing::generate();
        let keys = vec![TrustedKey { id: "k".into(), public: pk }];
        let mut c = Catalog { schema: SCHEMA, version: 10, ..Default::default() };
        let make = |c: &Catalog| {
            serde_json::to_vec(&signing::sign(&serde_json::to_vec(c).unwrap(), "k", &sk).unwrap()).unwrap()
        };
        assert!(Catalog::from_signed(&make(&c), &keys, 9).is_ok());
        assert!(Catalog::from_signed(&make(&c), &keys, 10).is_err());
        assert!(Catalog::from_signed(&make(&c), &[], 9).is_err());
        assert!(Catalog::from_signed(&serde_json::to_vec(&c).unwrap(), &keys, 9).is_err());
        c.software.push(Software { id: "x".into(), page: "http://x".into(), ..Default::default() });
        assert!(Catalog::from_signed(&make(&c), &keys, 9).is_err());
    }

    #[test]
    fn unsigned_pack_waits_for_approval() {
        let p = DevicePack {
            schema: SCHEMA,
            id: "t".into(),
            name: "T".into(),
            devices: vec![DeviceEntry { name: "M".into(), vid: 1, pids: vec![2], ..Default::default() }],
            ..Default::default()
        };
        let bytes = serde_json::to_vec(&p).unwrap();
        let (st, pack) = read_pack("t.json", &bytes, &[], &[]);
        assert_eq!(st.trust, "pending");
        assert!(pack.is_none());
        let (st, pack) = read_pack("t.json", &bytes, &[], &[st.sha256]);
        assert_eq!(st.trust, "approved");
        assert!(pack.is_some());
        assert_eq!(read_pack("t.json", b"lixo", &[], &[]).0.trust, "invalid");
    }
}
