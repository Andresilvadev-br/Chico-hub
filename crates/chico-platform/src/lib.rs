//! Ponte com o Windows. O contrato `System` permite testar o motor sem Windows.
use chico_core::model::{DriverInfo, HidIface};
use chico_core::{Error, Result, tr};
use chico_protocols::HidOpener;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub mod download;
pub mod edid;
pub mod rate;
pub mod mccs;
pub mod spectrum;
#[cfg(windows)]
pub mod win;

/// Um nó da árvore de dispositivos do Windows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Node {
    pub id: String,
    pub parent: Option<String>,
    /// Identifica o aparelho físico: todas as interfaces de um produto compartilham o mesmo.
    pub container: Option<String>,
    pub class: String,
    pub name: Option<String>,
    /// Nome gravado no próprio aparelho (descritor USB).
    pub bus_name: Option<String>,
    pub manufacturer: Option<String>,
    pub hardware_ids: Vec<String>,
    pub driver: DriverInfo,
    /// Bateria informada pelo Windows para aparelhos Bluetooth.
    pub battery: Option<u8>,
    /// Aparelho Bluetooth pareado que está de fato conectado. `None` quando não se aplica.
    pub bt_connected: Option<bool>,
}

/// Programa instalado, do registro ou da Microsoft Store.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct App {
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub location: Option<String>,
    pub store: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Signature {
    pub trusted: bool,
    pub signer: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Mode {
    pub w: u32,
    pub h: u32,
    pub hz: u32,
}

/// Como o Windows usa a tela agora.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Screen {
    pub mode: Mode,
    /// Só os modos que a placa de vídeo e o monitor aceitam.
    pub modes: Vec<Mode>,
    /// Quartos de volta: 0 paisagem, 1 retrato, 2 e 3 invertidos.
    pub rotation: u32,
    /// `None` quando a tela não tem HDR.
    pub hdr: Option<bool>,
    pub primary: bool,
    /// Quantas telas estão ligadas.
    pub total: usize,
    pub native: Option<(u32, u32)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScreenChange {
    /// `save` falso vale até reiniciar: o Windows não grava um modo ainda não confirmado.
    Mode { mode: Mode, rotation: u32, save: bool },
    Hdr(bool),
    Primary,
}

/// Ajuste extra declarado pelo próprio monitor.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Vcp {
    pub code: u8,
    pub current: u32,
    pub max: u32,
    pub values: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Monitor {
    /// Instância PnP, para ligar ao nó `DISPLAY\…`.
    pub instance: String,
    /// (atual, máximo). `None` quando o monitor não responde por DDC/CI.
    pub brightness: Option<(u32, u32)>,
    pub contrast: Option<(u32, u32)>,
    pub vcp: Vec<Vcp>,
    pub screen: Option<Screen>,
}

// Áudio -------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Endpoint {
    pub id: String,
    pub name: String,
    /// Nome da placa ou do aparelho USB.
    pub device: String,
    pub capture: bool,
    pub volume: u32,
    pub muted: bool,
    pub is_default: bool,
    pub format: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppAudio {
    /// Caminho do executável, igual para todas as sessões do mesmo programa.
    pub id: String,
    pub name: String,
    pub pids: Vec<u32>,
    pub volume: u32,
    pub muted: bool,
    /// Saída em que o programa toca agora.
    pub output: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AudioSnapshot {
    pub endpoints: Vec<Endpoint>,
    pub apps: Vec<AppAudio>,
}

/// Cópia de som em tempo real entre uma origem e uma saída.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RouteSource {
    /// Tudo o que o processo e os filhos dele tocam.
    Process(u32),
    Capture(String),
}

pub type Levels = HashMap<String, [f32; 2]>;

// Diagnóstico -------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InputEvent {
    /// Medição de taxa de envio de um mouse, a cada meio segundo de movimento.
    Rate { device: String, hz: u32, average: u32, peak: u32, jitter_us: u32, samples: u32 },
    Button { device: String, button: String, down: bool },
    /// Dois acionamentos do mesmo botão rápidos demais para um dedo.
    DoubleClick { device: String, button: String, ms: f32 },
    Wheel { device: String, delta: i32, horizontal: bool },
    Key { device: String, scan: u16, down: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Devices,
    Audio,
}

fn no<T>() -> Result<T> {
    Err(Error::unsupported(tr("recurso indisponível neste sistema")))
}

pub trait System: Send + Sync {
    fn nodes(&self) -> Result<Vec<Node>>;
    fn ifaces(&self) -> Result<Vec<HidIface>>;
    fn opener(&self) -> &dyn HidOpener;
    fn apps(&self) -> Result<Vec<App>> {
        Ok(vec![])
    }
    /// Chama `f` a cada mudança até o aplicativo encerrar.
    fn watch(&self, _f: Box<dyn Fn(Change) + Send + Sync>) -> Result<()> {
        Ok(())
    }
    fn verify(&self, _file: &std::path::Path) -> Result<Signature> {
        no()
    }
    /// Abre um instalador, com pedido de permissão do Windows, e espera terminar.
    fn install(&self, _file: &std::path::Path) -> Result<u32> {
        no()
    }
    /// Abre um endereço ou programa.
    fn open(&self, _target: &str) -> Result<()> {
        no()
    }
    /// Mostra um arquivo na pasta dele.
    fn reveal(&self, _file: &std::path::Path) -> Result<()> {
        no()
    }
    /// Nomes de executável em execução.
    fn running(&self) -> Result<Vec<String>> {
        Ok(vec![])
    }
    /// Caminho do programa em primeiro plano e PID.
    fn foreground(&self) -> Option<(u32, String)> {
        None
    }
    /// `full` também pergunta ao monitor o que ele aceita, o que leva um ou dois segundos na primeira vez.
    fn monitors(&self, _full: bool) -> Result<Vec<Monitor>> {
        Ok(vec![])
    }
    fn set_monitor(&self, _instance: &str, _control: &str, _value: u32) -> Result<()> {
        no()
    }
    fn set_screen(&self, _instance: &str, _change: ScreenChange) -> Result<()> {
        no()
    }
    fn audio(&self) -> Result<AudioSnapshot> {
        Ok(AudioSnapshot::default())
    }
    /// Ícone do programa em PNG, quando o executável traz um.
    fn icon(&self, _exe: &str) -> Option<Vec<u8>> {
        None
    }
    fn set_endpoint(&self, _id: &str, _volume: Option<u32>, _muted: Option<bool>) -> Result<()> {
        no()
    }
    fn set_default(&self, _id: &str) -> Result<()> {
        no()
    }
    fn set_app(&self, _pids: &[u32], _volume: Option<u32>, _muted: Option<bool>) -> Result<()> {
        no()
    }
    /// Troca a saída de um programa. `None` volta para a saída padrão.
    fn route_app(&self, _pids: &[u32], _output: Option<&str>) -> Result<()> {
        no()
    }
    /// Liga, ajusta ou desliga (`None`) uma cópia de som.
    fn route(&self, _from: &RouteSource, _output: &str, _gain: Option<f32>) -> Result<()> {
        no()
    }
    fn levels(&self) -> Result<Levels> {
        Ok(Levels::new())
    }
    /// Envia o espectro da saída padrão enquanto `on` for verdadeiro. Bloqueia a thread que chama.
    fn spectrum(&self, _on: &std::sync::atomic::AtomicBool, _sink: &dyn Fn(spectrum::Spectrum)) -> Result<()> {
        no()
    }
    fn input_test(&self, _on: Option<Box<dyn Fn(InputEvent) + Send>>) -> Result<()> {
        no()
    }
    fn autostart(&self, _on: bool) -> Result<()> {
        no()
    }
    /// Descrição do Windows para o relatório de compatibilidade.
    fn os(&self) -> String {
        std::env::consts::OS.into()
    }
}
