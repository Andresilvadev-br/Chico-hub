//! Taxa de envio do mouse a partir dos instantes de chegada dos relatórios.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rate {
    pub hz: u32,
    pub jitter_us: u32,
    pub samples: u32,
}

/// Intervalos maiores que isto são o mouse parado, não a taxa dele.
const PAUSE_US: u64 = 20_000;

/// `t` em microssegundos, em ordem. `None` sem movimento contínuo suficiente para medir.
pub fn measure(t: &[u64]) -> Option<Rate> {
    let gaps: Vec<u64> = t.windows(2).map(|w| w[1].saturating_sub(w[0])).filter(|g| *g < PAUSE_US).collect();
    let total: u64 = gaps.iter().sum();
    if gaps.len() < 20 || total < 100_000 {
        return None;
    }
    // A média não sofre com relatórios entregues em lote pelo Windows; cada intervalo isolado, sim.
    let mean = total as f64 / gaps.len() as f64;
    let var = gaps.iter().map(|g| (*g as f64 - mean).powi(2)).sum::<f64>() / gaps.len() as f64;
    Some(Rate { hz: (1e6 / mean).round() as u32, jitter_us: var.sqrt().round() as u32, samples: gaps.len() as u32 })
}

/// Taxa nominal mais próxima, para comparar com o que está configurado.
pub fn nominal(hz: u32) -> u32 {
    [125u32, 250, 500, 1000, 2000, 4000, 8000]
        .into_iter()
        .min_by_key(|n| ((*n as f64).ln() - (hz.max(1) as f64).ln()).abs().mul_add(1e6, 0.0) as u64)
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steady_and_batched_reports_agree() {
        let steady: Vec<u64> = (0..500).map(|i| i * 1000).collect();
        assert_eq!(measure(&steady).unwrap().hz, 1000);
        // Quatro relatórios chegando juntos a cada 4 ms continuam sendo 1000 Hz.
        let batched: Vec<u64> = (0..500u64).map(|i| i / 4 * 4000 + i % 4).collect();
        let r = measure(&batched).unwrap();
        assert!((990..=1015).contains(&r.hz), "{r:?}");
        assert!(r.jitter_us > 1000);
    }

    #[test]
    fn pauses_do_not_lower_the_rate() {
        let mut t: Vec<u64> = (0..300).map(|i| i * 2000).collect();
        let last = *t.last().unwrap();
        t.extend((1..300).map(|i| last + 3_000_000 + i * 2000));
        assert_eq!(measure(&t).unwrap().hz, 500);
    }

    #[test]
    fn too_little_movement_is_not_a_measure() {
        assert_eq!(measure(&[]), None);
        assert_eq!(measure(&(0..10).map(|i| i * 1000).collect::<Vec<_>>()), None);
        assert_eq!(measure(&(0..50).map(|i| i * 500_000).collect::<Vec<_>>()), None);
    }

    #[test]
    fn nominal_rates() {
        for (m, n) in [(118, 125), (240, 250), (985, 1000), (3890, 4000), (7600, 8000)] {
            assert_eq!(nominal(m), n);
        }
    }
}
