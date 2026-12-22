//! Controles descrevem uma capacidade real do dispositivo. A interface só desenha o que o
//! driver devolveu, e todo valor passa por `validate` antes de virar um comando.
use crate::{Error, Result, tr};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Access {
    /// Lido do dispositivo e gravável.
    #[default]
    ReadWrite,
    Read,
    /// Gravável, mas o dispositivo não permite ler o valor atual.
    Write,
    External,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub value: Value,
    pub label: String,
}

impl Choice {
    pub fn new(value: impl Into<Value>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ControlType {
    Range { min: i64, max: i64, step: i64, unit: String },
    Choice { options: Vec<Choice> },
    Toggle,
    /// Lista de estágios de DPI. `xy` habilita eixos independentes.
    DpiStages { min: u16, max: u16, step: u16, max_stages: u8, min_stages: u8, xy: bool, colors: bool },
    Color,
    /// Resolução com as taxas que cada uma aceita. O valor é `{w, h, hz}`.
    DisplayMode { sizes: Vec<Size>, native: Option<[u32; 2]> },
    /// Remapeamento: cada alvo recebe uma das ações.
    Keymap { rows: u8, cols: u8, layers: u8 },
    Buttons { buttons: Vec<Choice>, actions: Vec<Choice> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Size {
    pub w: u32,
    pub h: u32,
    pub hz: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Control {
    pub id: String,
    pub label: String,
    pub help: String,
    pub group: String,
    pub access: Access,
    #[serde(default)]
    pub experimental: bool,
    #[serde(flatten)]
    pub ty: ControlType,
    /// `Null` quando o dispositivo não informa o valor atual.
    pub value: Value,
    /// Valor de fábrica, ponto de partida quando o atual não pode ser lido.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub factory: Option<Value>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DpiStage {
    pub x: u16,
    pub y: u16,
    #[serde(default)]
    pub color: Option<Rgb>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DpiConfig {
    pub active: u8,
    pub stages: Vec<DpiStage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn parse(s: &str) -> Option<Rgb> {
        let h = s.trim().strip_prefix('#')?;
        if h.len() != 6 || !h.is_ascii() {
            return None;
        }
        let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
        Some(Rgb(p(0)?, p(2)?, p(4)?))
    }
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
    pub fn scale(self, k: f32) -> Rgb {
        let f = |v: u8| (v as f32 * k.clamp(0.0, 1.0)).round() as u8;
        Rgb(f(self.0), f(self.1), f(self.2))
    }
}

impl Serialize for Rgb {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.hex())
    }
}
impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Rgb::parse(&s).ok_or_else(|| serde::de::Error::custom("cor inválida, use #RRGGBB"))
    }
}

impl Control {
    pub fn new(id: &str, group: &str, label: &str, help: &str, ty: ControlType, value: Value) -> Self {
        Control {
            id: id.into(),
            label: label.into(),
            help: help.into(),
            group: group.into(),
            access: Access::ReadWrite,
            experimental: false,
            ty,
            value,
            factory: None,
            note: None,
        }
    }
    pub fn access(mut self, a: Access) -> Self {
        self.access = a;
        self
    }
    pub fn factory(mut self, v: Value) -> Self {
        self.factory = Some(v);
        self
    }
    pub fn note(mut self, n: &str) -> Self {
        self.note = Some(n.into());
        self
    }
    pub fn experimental(mut self) -> Self {
        self.experimental = true;
        self
    }

    /// Recusa qualquer valor fora do que o dispositivo declarou aceitar.
    pub fn validate(&self, v: &Value) -> Result<()> {
        if !matches!(self.access, Access::ReadWrite | Access::Write) {
            return Err(Error::unsupported(format!("{}: este recurso é somente leitura", self.label)));
        }
        let bad = |why: String| Err(Error::Invalid(format!("{}: {why}", self.label)));
        match &self.ty {
            ControlType::Range { min, max, step, unit } => {
                let Some(n) = v.as_i64() else { return bad("esperado um número inteiro".into()) };
                if n < *min || n > *max {
                    return bad(format!("use um valor entre {min} e {max} {unit}").trim_end().to_string());
                }
                if *step > 1 && (n - min) % step != 0 {
                    return bad(format!("use passos de {step}"));
                }
            }
            ControlType::Choice { options } => {
                if !options.iter().any(|o| &o.value == v) {
                    return bad("opção não suportada por este dispositivo".into());
                }
            }
            ControlType::Toggle => {
                if !v.is_boolean() {
                    return bad("esperado ligado ou desligado".into());
                }
            }
            ControlType::Color => {
                if v.as_str().and_then(Rgb::parse).is_none() {
                    return bad("cor inválida, use #RRGGBB".into());
                }
            }
            ControlType::DisplayMode { sizes, .. } => {
                let n = |k: &str| v[k].as_u64().unwrap_or(0) as u32;
                if !sizes.iter().any(|s| s.w == n("w") && s.h == n("h") && s.hz.contains(&n("hz"))) {
                    return bad(tr("esta tela não aceita essa combinação de resolução e taxa").into());
                }
            }
            ControlType::DpiStages { min, max, step, max_stages, min_stages, xy, .. } => {
                let c: DpiConfig = serde_json::from_value(v.clone())?;
                if c.stages.len() < *min_stages as usize || c.stages.len() > *max_stages as usize {
                    return bad(if min_stages == max_stages {
                        format!("este dispositivo usa {max_stages} estágio(s)")
                    } else {
                        format!("use de {min_stages} a {max_stages} estágios")
                    });
                }
                if c.active as usize >= c.stages.len() {
                    return bad("o estágio ativo não existe".into());
                }
                for s in &c.stages {
                    for d in [s.x, s.y] {
                        if d < *min || d > *max || !(d - min).is_multiple_of((*step).max(1)) {
                            return bad(format!("{d} DPI não é aceito (de {min} a {max}, em passos de {step})"));
                        }
                    }
                    if !xy && s.x != s.y {
                        return bad("este sensor não aceita eixos X e Y independentes".into());
                    }
                }
            }
            ControlType::Keymap { rows, cols, layers } => {
                let a: Vec<KeyAssign> = serde_json::from_value(v.clone())?;
                if a.iter().any(|k| k.layer >= *layers || k.row >= *rows || k.col >= *cols) {
                    return bad("posição de tecla inexistente".into());
                }
            }
            ControlType::Buttons { buttons, actions } => {
                let Some(m) = v.as_object() else { return bad("mapa de botões inválido".into()) };
                for (b, act) in m {
                    if !buttons.iter().any(|c| c.value.as_str() == Some(b)) || !actions.iter().any(|c| &c.value == act) {
                        return bad("botão ou ação não suportados".into());
                    }
                }
                // Sem clique esquerdo o usuário perde o controle do sistema.
                if m.contains_key("left") && !m.values().any(|a| a == "left") {
                    return bad(tr("mantenha ao menos um botão como clique esquerdo").into());
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyAssign {
    pub layer: u8,
    pub row: u8,
    pub col: u8,
    pub code: u16,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn dpi() -> Control {
        let ty = ControlType::DpiStages { min: 100, max: 30000, step: 50, max_stages: 6, min_stages: 1, xy: false, colors: true };
        Control::new("dpi", "sensor", "DPI", "", ty, Value::Null)
    }

    #[test]
    fn rejects_out_of_contract_values() {
        let c = dpi();
        assert!(c.validate(&json!({"active":0,"stages":[{"x":800,"y":800}]})).is_ok());
        for bad in [
            json!({"active":1,"stages":[{"x":800,"y":800}]}),
            json!({"active":0,"stages":[]}),
            json!({"active":0,"stages":[{"x":825,"y":825}]}),
            json!({"active":0,"stages":[{"x":50,"y":50}]}),
            json!({"active":0,"stages":[{"x":800,"y":1600}]}),
            json!({"active":0,"stages":[{"x":40000,"y":40000}]}),
            json!("800"),
        ] {
            assert!(c.validate(&bad).is_err(), "aceitou {bad}");
        }
    }

    #[test]
    fn left_click_cannot_be_lost() {
        let b = |s: &str| Choice::new(s, s);
        let ty = ControlType::Buttons { buttons: vec![b("left"), b("right")], actions: vec![b("left"), b("right")] };
        let c = Control::new("buttons", "buttons", "Botões", "", ty, Value::Null);
        assert!(c.validate(&json!({"left":"right","right":"left"})).is_ok());
        assert!(c.validate(&json!({"left":"right","right":"right"})).is_err());
    }

    #[test]
    fn read_only_controls_refuse_writes() {
        assert!(dpi().access(Access::Read).validate(&json!({"active":0,"stages":[{"x":800,"y":800}]})).is_err());
    }
}
