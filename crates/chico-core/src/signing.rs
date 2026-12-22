//! Envelope assinado (Ed25519) para catálogo, pacotes de dispositivo e manifesto de atualização.
use crate::{Error, Result, tr};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope {
    /// Conteúdo JSON original em base64, para que a assinatura cubra bytes exatos.
    pub payload: String,
    pub key: String,
    pub signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustedKey {
    pub id: String,
    pub public: String,
}

/// Chaves embutidas no binário. Vazio desativa atualizações remotas (falha fechada).
pub fn embedded_keys() -> Vec<TrustedKey> {
    serde_json::from_str(include_str!("../../../catalog/trusted_keys.json")).expect("trusted_keys.json inválido")
}

pub fn generate() -> (String, String) {
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).expect("gerador aleatório do sistema indisponível");
    let k = SigningKey::from_bytes(&seed);
    (B64.encode(seed), B64.encode(k.verifying_key().to_bytes()))
}

pub fn sign(payload: &[u8], key_id: &str, secret_b64: &str) -> Result<Envelope> {
    let seed: [u8; 32] = B64
        .decode(secret_b64.trim())
        .ok()
        .and_then(|v| v.try_into().ok())
        .ok_or_else(|| Error::invalid(tr("chave privada inválida")))?;
    let sig = SigningKey::from_bytes(&seed).sign(payload);
    Ok(Envelope { payload: B64.encode(payload), key: key_id.into(), signature: B64.encode(sig.to_bytes()) })
}

pub fn open(env: &Envelope, keys: &[TrustedKey]) -> Result<Vec<u8>> {
    let deny = |m: &str| Error::Untrusted(m.to_string());
    let key = keys.iter().find(|k| k.id == env.key).ok_or_else(|| deny(tr("assinado por uma chave desconhecida")))?;
    let public: [u8; 32] =
        B64.decode(&key.public).ok().and_then(|v| v.try_into().ok()).ok_or_else(|| deny(tr("chave pública inválida")))?;
    let vk = VerifyingKey::from_bytes(&public).map_err(|_| deny(tr("chave pública inválida")))?;
    let payload = B64.decode(&env.payload).map_err(|_| deny(tr("conteúdo corrompido")))?;
    let sig = B64
        .decode(&env.signature)
        .ok()
        .and_then(|v| Signature::from_slice(&v).ok())
        .ok_or_else(|| deny(tr("assinatura corrompida")))?;
    vk.verify_strict(&payload, &sig).map_err(|_| deny(tr("a assinatura não corresponde ao conteúdo")))?;
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_tampering() {
        let (sk, pk) = generate();
        let keys = vec![TrustedKey { id: "k1".into(), public: pk }];
        let env = sign(b"{\"a\":1}", "k1", &sk).unwrap();
        assert_eq!(open(&env, &keys).unwrap(), b"{\"a\":1}");
        let mut bad = env.clone();
        bad.payload = B64.encode(b"{\"a\":2}");
        assert!(open(&bad, &keys).is_err());
        assert!(open(&env, &[]).is_err(), "sem chaves confiáveis tudo é recusado");
    }
}
