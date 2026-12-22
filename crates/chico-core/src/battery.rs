//! Autonomia calculada somente com descarga observada.
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Sample {
    pub at: i64,
    pub percent: u8,
    pub charging: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Default)]
pub struct Analysis {
    /// Pontos percentuais por hora de uso.
    pub drain_per_hour: Option<f64>,
    pub hours_left: Option<f64>,
    /// Uso efetivamente observado, em horas.
    pub observed_hours: f64,
    pub observed_drop: u32,
    /// Quanto falta observar para haver estimativa (0..1).
    pub confidence: f64,
}

/// Leituras mais distantes que isto não provam que o dispositivo estava em uso.
const MAX_GAP_MS: i64 = 45 * 60 * 1000;
const MIN_DROP: u32 = 3;
const MIN_HOURS: f64 = 1.0;

pub fn analyze(samples: &[Sample]) -> Analysis {
    let mut ms = 0i64;
    let mut drop = 0u32;
    for w in samples.windows(2) {
        let (a, b) = (w[0], w[1]);
        let dt = b.at - a.at;
        if a.charging || b.charging || dt <= 0 || dt > MAX_GAP_MS || b.percent > a.percent {
            continue;
        }
        ms += dt;
        drop += (a.percent - b.percent) as u32;
    }
    let hours = ms as f64 / 3_600_000.0;
    let confidence = (hours / MIN_HOURS).min(drop as f64 / MIN_DROP as f64).min(1.0);
    let mut out = Analysis { observed_hours: hours, observed_drop: drop, confidence, ..Default::default() };
    if drop >= MIN_DROP && hours >= MIN_HOURS {
        let rate = drop as f64 / hours;
        out.drain_per_hour = Some(rate);
        if let Some(last) = samples.last().filter(|s| !s.charging) {
            out.hours_left = Some(last.percent as f64 / rate);
        }
    }
    out
}

/// Limiar que acabou de ser cruzado para baixo. Devolve o menor, para não empilhar avisos.
pub fn crossed(prev: Option<u8>, now: u8, thresholds: &[u8]) -> Option<u8> {
    let prev = prev.unwrap_or(100);
    thresholds.iter().copied().filter(|t| prev > *t && now <= *t).min()
}

#[cfg(test)]
mod tests {
    use super::*;
    const MIN: i64 = 60_000;

    fn s(min: i64, percent: u8, charging: bool) -> Sample {
        Sample { at: min * MIN, percent, charging }
    }

    #[test]
    fn no_estimate_without_history() {
        assert_eq!(analyze(&[]).hours_left, None);
        assert_eq!(analyze(&[s(0, 80, false), s(30, 79, false)]).hours_left, None);
    }

    #[test]
    fn estimates_from_observed_drain() {
        let v: Vec<_> = (0..=8).map(|i| s(i * 30, 80 - i as u8, false)).collect();
        let a = analyze(&v);
        assert!((a.drain_per_hour.unwrap() - 2.0).abs() < 1e-9);
        assert!((a.hours_left.unwrap() - 36.0).abs() < 1e-9);
    }

    #[test]
    fn ignores_charging_and_gaps() {
        let mut v: Vec<_> = (0..=8).map(|i| s(i * 30, 80 - i as u8, false)).collect();
        v.push(s(5000, 20, false)); // dias desligado: não conta como uso
        v.push(s(5010, 21, true));
        v.push(s(5040, 60, true));
        let a = analyze(&v);
        assert!((a.drain_per_hour.unwrap() - 2.0).abs() < 1e-9);
        assert_eq!(a.hours_left, None, "não há autonomia enquanto carrega");
    }

    #[test]
    fn alerts_once_per_crossing() {
        let t = [30, 20, 10, 5];
        assert_eq!(crossed(Some(31), 30, &t), Some(30));
        assert_eq!(crossed(Some(30), 29, &t), None);
        assert_eq!(crossed(Some(50), 8, &t), Some(10));
        assert_eq!(crossed(None, 100, &t), None);
    }
}
