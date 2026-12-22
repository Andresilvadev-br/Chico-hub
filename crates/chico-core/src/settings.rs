use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: String,
    pub theme: String,
    pub accent: String,
    pub autostart: bool,
    pub start_minimized: bool,
    pub close_to_tray: bool,
    pub notifications: Notifications,
    /// 0 desliga, 1 é o padrão. "Reduzir movimento" do Windows sempre prevalece.
    pub motion: f32,
    pub intro: bool,
    /// Nível de efeitos: auto, eco, balanced, high ou ultra.
    pub quality: String,
    pub eco: bool,
    pub battery_alerts: Vec<u8>,
    pub check_updates: bool,
    pub catalog_updates: bool,
    pub auto_profiles: bool,
    pub ignored_updates: Vec<String>,
    /// Pacotes de dispositivo sem assinatura aprovados pelo usuário (SHA-256).
    pub approved_packs: Vec<String>,
    pub openrgb: bool,
    pub openrgb_port: u16,
    pub battery_history_days: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Notifications {
    pub battery: bool,
    pub connection: bool,
    pub downloads: bool,
    pub profiles: bool,
}

impl Default for Notifications {
    fn default() -> Self {
        Self { battery: true, connection: false, downloads: true, profiles: false }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "pt-BR".into(),
            theme: "dark".into(),
            accent: "#2f6bff".into(),
            autostart: false,
            start_minimized: true,
            close_to_tray: true,
            notifications: Notifications::default(),
            motion: 1.0,
            intro: true,
            quality: "auto".into(),
            eco: false,
            battery_alerts: vec![20, 10],
            check_updates: true,
            catalog_updates: true,
            auto_profiles: true,
            ignored_updates: vec![],
            approved_packs: vec![],
            openrgb: false,
            openrgb_port: 6742,
            battery_history_days: 180,
        }
    }
}

impl Settings {
    /// Corrige valores importados ou editados à mão para dentro do que o app aceita.
    pub fn sanitized(mut self) -> Self {
        let d = Settings::default();
        self.language = d.language;
        if !["dark", "light"].contains(&self.theme.as_str()) {
            self.theme = d.theme;
        }
        if crate::control::Rgb::parse(&self.accent).is_none() {
            self.accent = d.accent;
        }
        if !["auto", "eco", "balanced", "high", "ultra"].contains(&self.quality.as_str()) {
            self.quality = d.quality;
        }
        self.motion = if self.motion.is_finite() { self.motion.clamp(0.0, 1.5) } else { 1.0 };
        self.battery_alerts.retain(|v| [30, 20, 10, 5].contains(v));
        self.battery_alerts.sort_unstable_by(|a, b| b.cmp(a));
        self.battery_alerts.dedup();
        self.battery_history_days = self.battery_history_days.clamp(7, 730);
        self
    }
}
