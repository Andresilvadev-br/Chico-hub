//! Nome do monitor gravado no EDID.

/// Lê o descritor 0xFC. `None` se o bloco for inválido ou o fabricante não gravou nome.
pub fn name(e: &[u8]) -> Option<String> {
    if e.len() < 128 || e[..8] != [0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0] {
        return None;
    }
    if e[..128].iter().fold(0u8, |a, b| a.wrapping_add(*b)) != 0 {
        return None;
    }
    let d = e[54..126].as_chunks::<18>().0.iter().find(|d| d[..4] == [0, 0, 0, 0xFC])?;
    let s: String = d[5..].iter().take_while(|c| **c != b'\n').map(|c| *c as char).collect();
    let s = s.trim().to_string();
    (!s.is_empty()).then_some(s)
}

/// Marca a partir do código PnP de três letras (`DISPLAY\GSM5B7F`).
pub fn vendor(code: &str) -> Option<&'static str> {
    Some(match code.get(..3)? {
        "ACI" | "AUS" => "ASUS",
        "ACR" => "Acer",
        "AOC" => "AOC",
        "BNQ" => "BenQ",
        "DEL" => "Dell",
        "GBT" => "Gigabyte",
        "GSM" => "LG",
        "HPN" | "HWP" => "HP",
        "LEN" => "Lenovo",
        "MSI" => "MSI",
        "PHL" => "Philips",
        "SAM" => "Samsung",
        "SNY" => "Sony",
        "VSC" => "ViewSonic",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_name_and_rejects_damage() {
        let mut e = vec![0u8; 128];
        e[1..7].fill(0xFF);
        e[72..77].copy_from_slice(&[0, 0, 0, 0xFC, 0]);
        e[77..90].copy_from_slice(b"24G2\n        ");
        let s = e.iter().fold(0u8, |a, b| a.wrapping_add(*b));
        e[127] = 0u8.wrapping_sub(s);
        assert_eq!(name(&e).as_deref(), Some("24G2"));
        e[80] ^= 1;
        assert_eq!(name(&e), None);
        assert_eq!(name(&[]), None);
        assert_eq!(vendor("GSM5B7F"), Some("LG"));
    }
}
