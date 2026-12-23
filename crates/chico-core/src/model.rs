//! Modelo de dispositivo compartilhado por todas as camadas.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    Mouse,
    Keyboard,
    Headset,
    Headphones,
    Microphone,
    Controller,
    Webcam,
    Monitor,
    Mousepad,
    AudioInterface,
    Receiver,
    #[default]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Connection {
    Usb,
    Wireless,
    Bluetooth,
    Display,
    Internal,
    #[default]
    Unknown,
}

/// De onde veio o nome do modelo. A interface pede confirmação quando é `Ambiguous`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Identification {
    /// O próprio dispositivo informou o modelo por protocolo.
    Device,
    /// VID/PID corresponde a exatamente uma entrada do catálogo.
    Catalog,
    /// Nome informado pelo sistema (descritor USB ou driver).
    System,
    /// O usuário confirmou.
    User,
    #[default]
    Ambiguous,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CompatLevel {
    #[default]
    Gray,
    Blue,
    Yellow,
    Green,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct DriverInfo {
    pub description: Option<String>,
    pub provider: Option<String>,
    pub version: Option<String>,
    pub date: Option<String>,
    pub inf: Option<String>,
    /// Código de problema do Gerenciador de Dispositivos (0 = funcionando).
    pub problem: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Battery {
    /// `None` quando o dispositivo só informa que está carregando.
    pub percent: Option<u8>,
    pub charging: bool,
    pub millivolts: Option<u16>,
    /// O percentual foi derivado da tensão por curva de descarga, não lido diretamente.
    pub from_voltage: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatteryReading {
    #[serde(flatten)]
    pub battery: Battery,
    pub at: i64,
    /// `protocol` ou `windows`.
    pub source: String,
}

/// Interface HID aberta pelo sistema, já normalizada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct HidIface {
    pub path: String,
    pub vid: u16,
    pub pid: u16,
    pub usage_page: u16,
    pub usage: u16,
    pub interface: i32,
    pub serial: Option<String>,
    pub product: Option<String>,
    pub manufacturer: Option<String>,
    pub release: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Device {
    /// Chave estável entre reinicializações (container + VID/PID, ou unidade pareada no receptor).
    pub id: String,
    pub kind: DeviceKind,
    pub vendor: String,
    pub model: String,
    pub nickname: Option<String>,
    pub identification: Identification,
    /// Modelos possíveis quando a identificação é ambígua.
    #[serde(default)]
    pub candidates: Vec<String>,
    pub vid: Option<u16>,
    pub pid: Option<u16>,
    pub serial: Option<String>,
    pub hardware_rev: Option<String>,
    pub firmware: Option<String>,
    pub driver: DriverInfo,
    pub connection: Connection,
    pub connected: bool,
    pub battery: Option<BatteryReading>,
    /// Dispositivo receptor por meio do qual este está conectado.
    pub receiver: Option<String>,
    /// Família de protocolo em uso, quando existe integração nativa.
    pub protocol: Option<String>,
    pub level: CompatLevel,
    /// Ids do catálogo de softwares oficiais.
    #[serde(default)]
    pub software: Vec<String>,
    #[serde(default)]
    pub interfaces: Vec<HidIface>,
    #[serde(default)]
    pub instance_ids: Vec<String>,
    /// Endpoints de áudio, monitor etc. ligados a este dispositivo.
    #[serde(default)]
    pub links: Vec<String>,
    /// Por que não há controle nativo, quando for o caso.
    pub note: Option<String>,
    /// Como o próprio aparelho se apresentou, com o código que ele manda.
    #[serde(default)]
    pub announced: Option<String>,
}

impl Device {
    pub fn title(&self) -> &str {
        self.nickname.as_deref().unwrap_or(&self.model)
    }

    /// Cópia sem dados que identificam a unidade física ou a máquina.
    pub fn redacted(&self) -> Device {
        let mut d = self.clone();
        let hide = |s: &str| format!("oculto-{}", &hex::encode(<sha2::Sha256 as sha2::Digest>::digest(s.as_bytes()))[..8]);
        d.serial = d.serial.as_deref().map(|_| "oculto".into());
        d.nickname = None;
        d.id = hide(&d.id);
        d.receiver = d.receiver.as_deref().map(hide);
        for i in &mut d.interfaces {
            i.serial = i.serial.as_ref().map(|_| "oculto".into());
            i.path = redact_instance(&i.path);
        }
        d.instance_ids = d.instance_ids.iter().map(|s| redact_instance(s)).collect();
        d.links = d.links.iter().map(|s| hide(s)).collect();
        d
    }
}

/// Mantém barramento e VID/PID e remove o sufixo único da instância.
fn redact_instance(s: &str) -> String {
    let sep = if s.contains('#') { '#' } else { '\\' };
    let mut it = s.trim_start_matches("\\\\?\\").splitn(3, sep);
    let a = it.next().unwrap_or("");
    let b = it.next().unwrap_or("");
    let b = if a.eq_ignore_ascii_case("BTHENUM") || a.eq_ignore_ascii_case("BTHLE") { "…" } else { b };
    format!("{a}{sep}{b}{sep}…")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redaction_removes_unit_identifiers() {
        let d = Device {
            id: "c:{abc}:046d:c094".into(),
            nickname: Some("Mouse do André".into()),
            serial: Some("SN123456".into()),
            interfaces: vec![HidIface {
                path: r"\\?\HID#VID_046D&PID_C094&MI_02#8&1a2b3c&0&0000#{guid}".into(),
                serial: Some("SN123456".into()),
                ..Default::default()
            }],
            instance_ids: vec![r"USB\VID_046D&PID_C094\SN123456".into(), r"BTHLE\DEV_AABBCCDDEEFF\7&1".into()],
            ..Default::default()
        };
        let out = serde_json::to_string(&d.redacted()).unwrap();
        for secret in ["SN123456", "André", "1a2b3c", "AABBCCDDEEFF", "{abc}"] {
            assert!(!out.contains(secret), "vazou {secret}: {out}");
        }
        assert!(out.contains("VID_046D&PID_C094"));
    }
}
