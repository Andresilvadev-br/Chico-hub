//! Leitura do texto de capacidades que o monitor envia por DDC/CI (padrão VESA MCCS).
//! Só o que o próprio monitor declara vira ajuste.
use std::collections::BTreeMap;

pub const PRESET: u8 = 0x14;
pub const INPUT: u8 = 0x60;
pub const VOLUME: u8 = 0x62;
pub const SHARPNESS: u8 = 0x87;

/// Códigos VCP aceitos e, quando declarados, os valores de cada um.
pub fn parse(caps: &str) -> BTreeMap<u8, Vec<u8>> {
    let mut out = BTreeMap::new();
    let low = caps.to_ascii_lowercase();
    // `vcp(` também é o fim de nomes como `mccs_vcp(`; vale a primeira ocorrência solta.
    let Some(at) = low.match_indices("vcp").find(|(i, _)| !low[..*i].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_')).map(|(i, _)| i + 3) else { return out };
    let mut depth = 0;
    let mut last = None;
    let mut word = String::new();
    for c in low[at..].chars() {
        if c.is_ascii_hexdigit() && depth > 0 {
            word.push(c);
            // Alguns monitores mandam os códigos colados, sem espaço.
            if word.len() < 2 {
                continue;
            }
        }
        if !word.is_empty() {
            if let Ok(v) = u8::from_str_radix(&word, 16) {
                if depth == 1 {
                    out.entry(v).or_insert_with(Vec::new);
                    last = Some(v);
                } else if let Some(l) = last.and_then(|l| out.get_mut(&l)) {
                    l.push(v);
                }
            }
            word.clear();
        }
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth <= 0 {
                    break;
                }
            }
            _ => {}
        }
    }
    out
}

/// Nome dos valores definidos pelo padrão. Valor próprio do fabricante não recebe nome inventado.
pub fn name(code: u8, value: u8) -> Option<&'static str> {
    Some(match (code, value) {
        (INPUT, 0x01) => "VGA",
        (INPUT, 0x02) => "VGA 2",
        (INPUT, 0x03) => "DVI",
        (INPUT, 0x04) => "DVI 2",
        (INPUT, 0x0f) => "DisplayPort",
        (INPUT, 0x10) => "DisplayPort 2",
        (INPUT, 0x11) => "HDMI",
        (INPUT, 0x12) => "HDMI 2",
        (PRESET, 0x01) => "sRGB",
        (PRESET, 0x02) => "Nativa",
        (PRESET, 0x03) => "4000 K",
        (PRESET, 0x04) => "5000 K",
        (PRESET, 0x05) => "6500 K",
        (PRESET, 0x06) => "7500 K",
        (PRESET, 0x07) => "8200 K",
        (PRESET, 0x08) => "9300 K",
        (PRESET, 0x09) => "10000 K",
        (PRESET, 0x0a) => "11500 K",
        (PRESET, 0x0b) => "Usuário 1",
        (PRESET, 0x0c) => "Usuário 2",
        (PRESET, 0x0d) => "Usuário 3",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacidades_reais() {
        let c = "(prot(monitor)type(lcd)model(24G2)cmds(01 02 03 07 0C E3 F3)vcp(02 04 05 08 10 12 14(01 05 08 0B) 16 18 1A 60(01 11 12 0F) 62 AC DF)mccs_ver(2.2)asset_eep(40))";
        let p = parse(c);
        assert_eq!(p[&PRESET], [1, 5, 8, 0x0b]);
        assert_eq!(p[&INPUT], [1, 0x11, 0x12, 0x0f]);
        assert!(p.contains_key(&VOLUME) && p[&VOLUME].is_empty() && p.contains_key(&0xdf));
        assert!(!p.contains_key(&0x40) && !p.contains_key(&0xe3), "fora do bloco vcp não conta");
    }

    #[test]
    fn texto_colado_vazio_ou_quebrado() {
        assert_eq!(parse("vcp(101260(1112)62)")[&INPUT], [0x11, 0x12]);
        assert!(parse("").is_empty() && parse("vcp").is_empty() && parse("prot(monitor)").is_empty());
        assert_eq!(parse("vcp(10 12").len(), 2, "texto cortado aproveita o que chegou inteiro");
    }
}
