//! Perfis locais e a regra que decide qual está valendo.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const GLOBAL: &str = "global";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    /// Caminho completo ou apenas o nome do executável.
    pub executables: Vec<String>,
    pub priority: i32,
    pub enabled: bool,
    /// dispositivo → controle → valor
    pub devices: BTreeMap<String, BTreeMap<String, Value>>,
    pub audio: Option<Value>,
    pub microphone: Option<Value>,
    pub rgb: Option<Value>,
    pub pointer: Option<Value>,
    pub updated: i64,
}

impl Profile {
    pub fn matches(&self, exe: &str) -> bool {
        let exe = norm(exe);
        let base = exe.rsplit('\\').next().unwrap_or(&exe).to_string();
        self.executables.iter().map(|e| norm(e)).any(|e| if e.contains('\\') { e == exe } else { e == base })
    }
}

fn norm(s: &str) -> String {
    s.trim().trim_matches('"').replace('/', "\\").to_lowercase()
}

/// Processo monitorado, na ordem em que ganhou o foco pela última vez.
#[derive(Debug, Clone, PartialEq)]
pub struct Running {
    pub pid: u32,
    pub exe: String,
    pub focused_at: i64,
}

/// Maior prioridade vence; empate vai para o aplicativo focado mais recentemente.
pub fn select<'a>(profiles: &'a [Profile], running: &[Running]) -> Option<(&'a Profile, u32)> {
    let mut best: Option<(&Profile, &Running)> = None;
    for r in running {
        for p in profiles.iter().filter(|p| p.enabled && p.id != GLOBAL && p.matches(&r.exe)) {
            let better = best.is_none_or(|(bp, br)| (p.priority, r.focused_at) > (bp.priority, br.focused_at));
            if better {
                best = Some((p, r));
            }
        }
    }
    best.map(|(p, r)| (p, r.pid))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(id: &str, exe: &str, priority: i32) -> Profile {
        Profile { id: id.into(), executables: vec![exe.into()], priority, enabled: true, ..Default::default() }
    }
    fn r(pid: u32, exe: &str, t: i64) -> Running {
        Running { pid, exe: exe.into(), focused_at: t }
    }

    #[test]
    fn matches_name_or_full_path() {
        let a = p("a", "VALORANT-Win64-Shipping.exe", 0);
        assert!(a.matches(r"C:\Riot Games\VALORANT\live\valorant-win64-shipping.exe"));
        let b = p("b", r"C:/Jogos/cs2.exe", 0);
        assert!(b.matches(r"c:\jogos\CS2.exe"));
        assert!(!b.matches(r"d:\jogos\cs2.exe"));
    }

    #[test]
    fn priority_then_recency() {
        let ps = [p("low", "a.exe", 0), p("high", "b.exe", 5), p("low2", "c.exe", 0)];
        assert_eq!(select(&ps, &[r(1, "a.exe", 9), r(2, "b.exe", 1)]).unwrap().0.id, "high");
        assert_eq!(select(&ps, &[r(1, "a.exe", 9), r(3, "c.exe", 10)]).unwrap().0.id, "low2");
        assert!(select(&ps, &[r(4, "x.exe", 1)]).is_none());
        let mut off = ps.to_vec();
        off[1].enabled = false;
        assert_eq!(select(&off, &[r(1, "a.exe", 9), r(2, "b.exe", 1)]).unwrap().0.id, "low");
    }
}
