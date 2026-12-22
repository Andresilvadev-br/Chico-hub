//! Espectro do som que está saindo: FFT de 2048 pontos agrupada em bandas logarítmicas.
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

pub const SIZE: usize = 2048;
pub const BANDS: usize = 56;
const LOW: f32 = 30.0;
const HIGH: f32 = 18_000.0;
/// Faixa mostrada: −78 dBFS vira 0 e 0 dBFS vira 1.
const FLOOR: f32 = -78.0;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Spectrum {
    pub bands: Vec<f32>,
    /// Pico de amostra por canal, 1.0 = 0 dBFS.
    pub peak: [f32; 2],
}

pub struct Analyzer {
    hz: f32,
    window: Vec<f32>,
    ring: Vec<f32>,
    at: usize,
    peak: [f32; 2],
}

/// Frequência central da banda `i`.
pub fn center(i: usize) -> f32 {
    LOW * (HIGH / LOW).powf((i as f32 + 0.5) / BANDS as f32)
}

impl Analyzer {
    pub fn new(hz: u32) -> Self {
        let window = (0..SIZE).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / SIZE as f32).cos()).collect();
        Self { hz: hz as f32, window, ring: vec![0.0; SIZE], at: 0, peak: [0.0; 2] }
    }

    /// Amostras intercaladas em estéreo.
    pub fn push(&mut self, stereo: &[f32]) {
        for s in stereo.as_chunks::<2>().0 {
            self.ring[self.at] = (s[0] + s[1]) * 0.5;
            self.at = (self.at + 1) % SIZE;
            self.peak = [self.peak[0].max(s[0].abs()), self.peak[1].max(s[1].abs())];
        }
    }

    pub fn silence(&mut self) {
        self.ring.fill(0.0);
    }

    /// Lê o estado atual e zera os picos.
    pub fn read(&mut self) -> Spectrum {
        let mut re: Vec<f32> = (0..SIZE).map(|i| self.ring[(self.at + i) % SIZE] * self.window[i]).collect();
        let mut im = vec![0.0; SIZE];
        fft(&mut re, &mut im);
        // A janela de Hann divide a amplitude por dois; o espectro real, por mais dois.
        let mag = |k: usize| (re[k] * re[k] + im[k] * im[k]).sqrt() * 4.0 / SIZE as f32;
        let bin = self.hz / SIZE as f32;
        let edge = |i: usize| LOW * (HIGH / LOW).powf(i as f32 / BANDS as f32) / bin;
        let bands = (0..BANDS)
            .map(|i| {
                let (a, b) = (edge(i), edge(i + 1));
                let m = if b - a < 1.0 {
                    // Nos graves há menos de uma raia por banda: interpola entre as vizinhas.
                    let c = (a + b) * 0.5;
                    let k = c.floor() as usize;
                    mag(k) + (mag(k + 1) - mag(k)) * c.fract()
                } else {
                    (a.round() as usize..=(b.round() as usize).min(SIZE / 2 - 1)).map(mag).fold(0.0, f32::max)
                };
                (1.0 - 20.0 * m.max(1e-9).log10() / FLOOR).clamp(0.0, 1.0)
            })
            .collect();
        Spectrum { bands, peak: std::mem::take(&mut self.peak) }
    }
}

fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * PI / len as f32;
        for k in 0..len / 2 {
            let (s, c) = (ang * k as f32).sin_cos();
            let mut i = k;
            while i < n {
                let o = i + len / 2;
                let (x, y) = (re[o] * c - im[o] * s, re[o] * s + im[o] * c);
                (re[o], im[o]) = (re[i] - x, im[i] - y);
                re[i] += x;
                im[i] += y;
                i += len;
            }
        }
        len *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32, amp: f32) -> Spectrum {
        let mut a = Analyzer::new(48_000);
        let s: Vec<f32> = (0..SIZE).flat_map(|i| [amp * (2.0 * PI * hz * i as f32 / 48_000.0).sin(); 2]).collect();
        a.push(&s);
        a.read()
    }

    #[test]
    fn tom_puro_aparece_na_banda_certa_com_o_nivel_certo() {
        for hz in [100.0, 440.0, 1000.0, 8000.0] {
            let s = tone(hz, 1.0);
            let top = (0..BANDS).max_by(|a, b| s.bands[*a].total_cmp(&s.bands[*b])).unwrap();
            assert!((center(top) / hz).log2().abs() < 0.35, "{hz} Hz caiu em {}", center(top));
            assert!(s.bands[top] > 0.96, "0 dBFS deve encostar no topo: {}", s.bands[top]);
        }
        // −39 dBFS é metade da faixa de 78 dB.
        let s = tone(1000.0, 10f32.powf(-39.0 / 20.0));
        let top = s.bands.iter().copied().fold(0.0, f32::max);
        assert!((top - 0.5).abs() < 0.03, "{top}");
    }

    #[test]
    fn silencio_e_zero_e_pico_e_por_canal() {
        let mut a = Analyzer::new(48_000);
        assert!(a.read().bands.iter().all(|b| *b == 0.0));
        a.push(&[0.25, -1.0, 0.1, 0.5]);
        assert_eq!(a.read().peak, [0.25, 1.0]);
        assert_eq!(a.read().peak, [0.0, 0.0]);
    }
}
