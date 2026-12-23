//! Protocolos de fabricantes. Cada família só é aberta para um dispositivo que o catálogo associa a
//! ela ou que se identifica por um protocolo autodescritivo.
use chico_core::catalog::Protocol;
use chico_core::control::{Control, Rgb};
use chico_core::model::{Battery, HidIface};
use chico_core::{Error, Result, tr};
use serde_json::Value;

pub mod attackshark;
pub mod compx;
pub mod declarative;
pub mod delux;
#[cfg(windows)]
pub mod hid;
pub mod hidpp;
pub mod hyperx;
pub mod razer;
#[cfg(feature = "sim")]
pub mod sim;
pub mod via;

/// Acesso bruto a uma interface HID. O primeiro byte é sempre o report id.
pub trait HidIo: Send {
    fn write(&mut self, data: &[u8]) -> Result<()>;
    /// Devolve `Timeout` se nada chegar no prazo.
    fn read(&mut self, buf: &mut [u8], timeout_ms: i32) -> Result<usize>;
    fn send_feature(&mut self, data: &[u8]) -> Result<()>;
    fn get_feature(&mut self, id: u8, len: usize) -> Result<Vec<u8>>;
    /// Consulta síncrona de um relatório de entrada.
    fn get_input(&mut self, id: u8, len: usize) -> Result<Vec<u8>>;
}

pub trait HidOpener: Send + Sync {
    fn open(&self, iface: &HidIface) -> Result<Box<dyn HidIo>>;
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    pub name: Option<String>,
    pub firmware: Option<String>,
    pub serial: Option<String>,
    pub hardware: Option<String>,
    /// Código de modelo que o aparelho manda de si, quando o protocolo tem um.
    pub code: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Zone {
    pub id: String,
    pub name: String,
    pub leds: u16,
}

/// Sessão aberta com um dispositivo.
pub trait Driver: Send {
    fn family(&self) -> &'static str;
    fn info(&mut self) -> Result<Info> {
        Ok(Info::default())
    }
    fn battery(&mut self) -> Result<Option<Battery>> {
        Ok(None)
    }
    fn controls(&mut self) -> Result<Vec<Control>>;
    /// Aproxima o pedido do valor que o aparelho aceita, quando os valores aceitos não têm passo fixo.
    fn fit(&mut self, _id: &str, value: &Value) -> Result<Value> {
        Ok(value.clone())
    }
    /// Conjunto completo que o aparelho deve ter, para quem não deixa ler e recebe vários ajustes num pacote só.
    fn recall(&mut self, _values: &serde_json::Map<String, Value>) {}
    /// Por que não há ajustes agora, em palavras para quem usa.
    fn trouble(&self) -> Option<String> {
        None
    }
    /// Recebe apenas valores que passaram por `Control::validate`.
    fn set(&mut self, id: &str, value: &Value) -> Result<()>;
    fn zones(&mut self) -> Result<Vec<Zone>> {
        Ok(vec![])
    }
    /// Cor única por zona, na ordem de `zones`.
    fn paint(&mut self, _colors: &[Rgb]) -> Result<()> {
        Err(Error::unsupported(tr("este dispositivo não aceita controle direto de iluminação")))
    }
    fn restore_defaults(&mut self) -> Result<()> {
        Err(Error::unsupported(tr("este dispositivo não oferece restauração de fábrica por software")))
    }
}

/// Dispositivo pareado a um receptor.
#[derive(Debug, Clone, PartialEq)]
pub struct Paired {
    pub slot: u8,
    pub name: Option<String>,
    pub kind: Option<chico_core::model::DeviceKind>,
    pub online: bool,
    pub unit: Option<String>,
}

pub const RECEIVER_FAMILY: &str = "hidpp_receiver";

/// Famílias que este binário sabe falar; pacotes que citam outra são recusados com mensagem clara.
pub const FAMILIES: &[&str] =
    &["hidpp", RECEIVER_FAMILY, "razer", "compx", "attackshark", "delux", "hyperx_mouse", "hyperx_headset", "via", "declarative"];

/// Escuta o aparelho para saber quem ele é. Pode valer antes de o modelo exato ser conhecido, porque nada é
/// enviado até o próprio aparelho dizer que é um modelo cujos ajustes são conhecidos.
pub fn passive(family: &str) -> bool {
    family == "delux"
}

/// O aparelho manda a bateria quando quer; não há como perguntar.
pub fn announces(family: &str) -> bool {
    passive(family) || family == "attackshark"
}

/// Protocolos autodescritivos reconhecíveis pela usage page, sem entrada de catálogo.
pub fn autodetect(vid: u16, ifaces: &[HidIface]) -> Option<Protocol> {
    let family = if vid == 0x046D && ifaces.iter().any(hidpp::is_hidpp) {
        "hidpp"
    } else if ifaces.iter().any(|i| i.usage_page == 0xFF60 && i.usage == 0x61) {
        "via"
    } else if ifaces.iter().any(delux::is_event) {
        "delux"
    } else {
        return None;
    };
    Some(Protocol { family: family.into(), params: Default::default() })
}

pub fn open(p: &Protocol, ifaces: &[HidIface], opener: &dyn HidOpener) -> Result<Box<dyn Driver>> {
    Ok(match p.family.as_str() {
        "hidpp" => Box::new(hidpp::Hidpp::open(ifaces, opener, 0xFF)?),
        "razer" => Box::new(razer::Razer::open(&p.params, ifaces, opener)?),
        "compx" => Box::new(compx::Compx::open(&p.params, ifaces, opener)?),
        "attackshark" => Box::new(attackshark::AttackShark::open(&p.params, ifaces, opener)?),
        "delux" => Box::new(delux::Delux::open(&p.params, ifaces, opener)?),
        "hyperx_mouse" => Box::new(hyperx::Mouse::open(&p.params, ifaces, opener)?),
        "hyperx_headset" => Box::new(hyperx::Headset::open(&p.params, ifaces, opener)?),
        "via" => Box::new(via::Via::open(ifaces, opener)?),
        "declarative" => Box::new(declarative::Declarative::open(&p.params, ifaces, opener)?),
        other => return Err(Error::Unsupported(format!("{}: {other}", tr("protocolo não suportado por esta versão")))),
    })
}

pub(crate) fn pick<'a>(ifaces: &'a [HidIface], what: &str, f: impl Fn(&HidIface) -> bool) -> Result<&'a HidIface> {
    ifaces.iter().find(|i| f(i)).ok_or_else(|| {
        Error::Device(format!("{} ({what})", tr("a interface de configuração do dispositivo não está disponível")))
    })
}

pub(crate) fn param_u64(p: &std::collections::BTreeMap<String, Value>, k: &str) -> Option<u64> {
    p.get(k).and_then(Value::as_u64)
}

pub(crate) fn param_str<'a>(p: &'a std::collections::BTreeMap<String, Value>, k: &str) -> Option<&'a str> {
    p.get(k).and_then(Value::as_str)
}

pub(crate) fn rate_choices(rates: &[u32]) -> Vec<chico_core::control::Choice> {
    rates.iter().map(|r| chico_core::control::Choice::new(*r, format!("{r} Hz"))).collect()
}

pub(crate) mod help {
    use chico_core::tr;
    pub const DPI: &str = tr(
        "Sensibilidade gravada no sensor do mouse. É diferente da velocidade do ponteiro do Windows: aqui muda quantos pontos o sensor registra por polegada.",
    );
    pub const RATE: &str = tr(
        "Quantas vezes por segundo o mouse envia a posição. Valores altos deixam o movimento mais contínuo e gastam mais bateria e CPU.",
    );
    pub const DEBOUNCE: &str = tr(
        "Tempo que o mouse espera antes de aceitar outro clique. Valores baixos respondem mais rápido; baixos demais podem gerar clique duplo em botões gastos.",
    );
    pub const LOD: &str =
        tr("Altura em que o sensor para de ler ao levantar o mouse. Mais baixo evita movimento ao reposicionar.");
    pub const SLEEP: &str = tr("Tempo parado até o dispositivo dormir para poupar bateria.");
    pub const MOTION_SYNC: &str =
        tr("Sincroniza a leitura do sensor com o envio USB. O rastreamento fica mais uniforme, com pequeno atraso extra.");
    pub const SNAP: &str = tr("Corrige movimentos quase retos. Costuma atrapalhar a mira; deixe desligado para jogos.");
    pub const RIPPLE: &str = tr("Suaviza tremores do sensor em DPI alto. Pode adicionar um leve atraso.");
    pub const SIDETONE: &str = tr("Quanto da sua própria voz você ouve no headset.");
}

/// Uma leitura sem resposta continua pendente depois do prazo e pertence à thread que a começou; quando essa
/// thread acaba, a próxima chamada recebe o cancelamento dela. Não é falha do aparelho: basta ler de novo.
#[cfg(any(windows, test))]
fn resumed<T, E>(timeout: i32, aborted: impl Fn(&E) -> bool, mut read: impl FnMut(i32) -> std::result::Result<T, E>) -> std::result::Result<T, E> {
    match read(timeout) {
        Err(e) if aborted(&e) => read(timeout),
        r => r,
    }
}

#[cfg(test)]
mod resumed_tests {
    #[test]
    fn a_read_cancelled_by_a_finished_thread_is_repeated_once() {
        let run = |answers: &[Result<usize, u32>]| {
            let mut n = 0;
            let r = super::resumed(400, |e| *e == 0x3E3, |_| {
                n += 1;
                answers[n - 1]
            });
            (r, n)
        };
        assert_eq!(run(&[Err(0x3E3), Ok(5)]), (Ok(5), 2));
        assert_eq!(run(&[Err(0x3E3), Err(0x3E3)]), (Err(0x3E3), 2), "não insiste para sempre");
        assert_eq!(run(&[Err(0x48F)]), (Err(0x48F), 1), "aparelho retirado não é lido de novo");
    }
}

