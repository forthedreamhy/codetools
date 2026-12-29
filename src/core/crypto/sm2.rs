use base64::{Engine as _, engine::general_purpose};
use der::pem::decode_vec as decode_pem_vec;
use pkcs8::{DecodePrivateKey, DecodePublicKey};
use serde::{Deserialize, Serialize};
use sm2::{
    PublicKey, SecretKey,
    elliptic_curve::{
        Generate,
        common::getrandom::SysRng,
        sec1::{FromSec1Point, Sec1Point, ToSec1Point},
    },
    pke::{DecryptingKey, EncryptingKey, Mode},
};

use super::codec::{
    clean_hex_input, decode_base64_loose, decode_bytes_with_charset, encode_string_with_charset,
};

/// 生成的 SM2 密钥对（Hex 编码，兼容 Hutool / BouncyCastle）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sm2KeyPair {
    pub public_key: String,
    pub private_key: String,
}

/// 生成一对 SM2 密钥（未压缩公钥带 04 前缀 130 位 Hex，私钥 64 位 Hex）。
pub fn generate_sm2_key_pair() -> Result<Sm2KeyPair, String> {
    let secret = SecretKey::generate();
    let pub_key = secret.public_key();
    let sec1 = pub_key.to_sec1_point(false);
    let priv_bytes = secret.to_bytes();

    Ok(Sm2KeyPair {
        public_key: hex::encode(sec1.as_bytes()),
        private_key: hex::encode(priv_bytes.as_slice()),
    })
}

fn parse_sm2_public_key_sec1(raw: &[u8]) -> Option<PublicKey> {
    let bytes = if raw.len() == 64 {
        let mut v = Vec::with_capacity(65);
        v.push(0x04);
        v.extend_from_slice(raw);
        v
    } else if (raw.len() == 65 && raw[0] == 0x04)
        || (raw.len() == 33 && (raw[0] == 0x02 || raw[0] == 0x03))
    {
        raw.to_vec()
    } else {
        return None;
    };

    let pt = Sec1Point::<sm2::Sm2>::from_bytes(&bytes).ok()?;
    Option::<PublicKey>::from(PublicKey::from_sec1_point(&pt))
}

fn parse_sm2_public_key(pub_str: &str) -> Result<PublicKey, String> {
    let s = pub_str.trim();
    if s.is_empty() {
        return Err("公钥不能为空".to_string());
    }

    // 1. 支持 PEM (SubjectPublicKeyInfo)
    if s.contains("-----BEGIN ") {
        if let Ok(pk) = PublicKey::from_public_key_pem(s) {
            return Ok(pk);
        }
        if let Ok((_label, der_bytes)) = decode_pem_vec(s.as_bytes())
            && let Ok(pk) = PublicKey::from_public_key_der(&der_bytes)
        {
            return Ok(pk);
        }
        return Err("不合法的 SM2 PEM 公钥（请确认是 SM2 P-256 曲线）".to_string());
    }

    // 2. 尝试 Hex（64/65/33 字节点或 DER）
    let clean_hex = clean_hex_input(s);
    if let Ok(raw) = hex::decode(&clean_hex) {
        if let Some(pk) = parse_sm2_public_key_sec1(&raw) {
            return Ok(pk);
        }
        if let Ok(pk) = PublicKey::from_public_key_der(&raw) {
            return Ok(pk);
        }
    }

    // 3. 尝试 Base64 编码的 X.509 DER 或未压缩/压缩点
    if let Ok(raw) = decode_base64_loose(s) {
        if let Ok(pk) = PublicKey::from_public_key_der(&raw) {
            return Ok(pk);
        }
        if let Some(pk) = parse_sm2_public_key_sec1(&raw) {
            return Ok(pk);
        }
    }

    Err("不合法的 SM2 公钥（需 128/130 位或 66 位压缩 Hex，或 SM2 X.509/PEM 格式）".to_string())
}

fn parse_sm2_private_key_der(der_bytes: &[u8]) -> Result<SecretKey, String> {
    if let Ok(sk) = SecretKey::from_pkcs8_der(der_bytes) {
        return Ok(sk);
    }
    if let Ok(sk) = SecretKey::from_sec1_der(der_bytes) {
        return Ok(sk);
    }
    Err("不合法的 SM2 DER 私钥".to_string())
}

fn parse_sm2_private_key(priv_str: &str) -> Result<SecretKey, String> {
    let s = priv_str.trim();
    if s.is_empty() {
        return Err("私钥不能为空".to_string());
    }

    if s.contains("-----BEGIN ") {
        if let Ok(sk) = SecretKey::from_pkcs8_pem(s) {
            return Ok(sk);
        }
        if let Ok(sk) = SecretKey::from_sec1_pem(s) {
            return Ok(sk);
        }
        if let Ok((_label, der_bytes)) = decode_pem_vec(s.as_bytes()) {
            return parse_sm2_private_key_der(&der_bytes);
        }
        return Err("不合法的 SM2 PEM 私钥".to_string());
    }

    let clean_hex = clean_hex_input(s);
    if let Ok(mut raw) = hex::decode(&clean_hex) {
        // 兼容 Java BigInteger.toByteArray() 产生的 33 字节带前导 0x00 私钥
        if raw.len() == 33 && raw[0] == 0x00 {
            raw.remove(0);
        }
        if !raw.is_empty() && raw.len() <= 32 {
            let mut padded = [0u8; 32];
            padded[32 - raw.len()..].copy_from_slice(&raw);
            return SecretKey::from_slice(&padded).map_err(|e| format!("不合法的私钥: {e}"));
        }
        if let Ok(sk) = parse_sm2_private_key_der(&raw) {
            return Ok(sk);
        }
    }

    if let Ok(raw) = decode_base64_loose(s)
        && let Ok(sk) = parse_sm2_private_key_der(&raw)
    {
        return Ok(sk);
    }

    Err("不合法的私钥（需 64 位 Hex 或 PKCS#8/PEM 格式）".to_string())
}

fn resolve_sm2_mode(cipher_mode: &str) -> Mode {
    let m = cipher_mode.trim();
    if m.eq_ignore_ascii_case("C1C2C3") || m == "2" {
        Mode::C1C2C3
    } else {
        Mode::C1C3C2
    }
}

/// SM2 公钥加密。
/// output_mode: "hex" (0) | "bcd" (1) | "base64" (2)
/// cipher_mode: "C1C3C2" (1) | "C1C2C3" (2)
pub fn sm2_encrypt(
    pub_key_hex: &str,
    plaintext: &str,
    output_mode: &str,
    cipher_mode: &str,
    charset: &str,
) -> Result<String, String> {
    let pub_key = parse_sm2_public_key(pub_key_hex)?;
    let data = encode_string_with_charset(plaintext, charset)?;
    if data.is_empty() {
        return Err("待加密内容不能为空".to_string());
    }

    let mode = resolve_sm2_mode(cipher_mode);
    let enc_key = EncryptingKey::new_with_mode(pub_key, mode);
    let cipher_bytes = enc_key
        .encrypt(&mut SysRng, &data)
        .map_err(|e| format!("SM2 加密失败: {e}"))?;

    match output_mode.trim().to_ascii_lowercase().as_str() {
        "" | "0" | "hex" => Ok(hex::encode(&cipher_bytes)),
        "1" | "bcd" => Ok(hex::encode_upper(&cipher_bytes)),
        "2" | "base64" => Ok(general_purpose::STANDARD.encode(&cipher_bytes)),
        _ => Err(format!("不支持的输出模式: {output_mode}")),
    }
}

/// SM2 私钥解密。
/// input_mode: "hex" (0) | "bcd" (1) | "base64" (2)
/// cipher_mode: "C1C3C2" (1) | "C1C2C3" (2)
pub fn sm2_decrypt(
    priv_key_hex: &str,
    ciphertext: &str,
    input_mode: &str,
    cipher_mode: &str,
    charset: &str,
) -> Result<String, String> {
    let secret = parse_sm2_private_key(priv_key_hex)?;
    let ct_str = ciphertext.trim();
    if ct_str.is_empty() {
        return Err("密文不能为空".to_string());
    }

    let cipher_bytes = match input_mode.trim().to_ascii_lowercase().as_str() {
        "" | "0" | "hex" | "1" | "bcd" => {
            hex::decode(clean_hex_input(ct_str)).map_err(|e| format!("不合法的 Hex/BCD 密文: {e}"))?
        }
        "2" | "base64" => {
            decode_base64_loose(ct_str).map_err(|e| format!("不合法的 Base64 密文: {e}"))?
        }
        _ => return Err(format!("不支持的输入模式: {input_mode}")),
    };

    let mode = resolve_sm2_mode(cipher_mode);
    let dec_key = DecryptingKey::new_with_mode(secret.to_nonzero_scalar(), mode);

    let mut plain_res = dec_key.decrypt(&cipher_bytes);

    // 兼容 ASN.1 DER 编码密文
    if plain_res.is_err() && cipher_bytes.first() == Some(&0x30)
        && let Ok(p) = dec_key.decrypt_der(&cipher_bytes)
    {
        plain_res = Ok(p);
    }

    // 无条件兼容省略 04 前缀的密文（消除 C1.X 首字节恰为 02/03/04/30 时的随机解密失败）
    if plain_res.is_err() && cipher_bytes.len() >= 96 {
        let mut prefixed = Vec::with_capacity(cipher_bytes.len() + 1);
        prefixed.push(0x04);
        prefixed.extend_from_slice(&cipher_bytes);
        if let Ok(p) = dec_key.decrypt(&prefixed) {
            plain_res = Ok(p);
        }
    }

    let plain_bytes = plain_res
        .map_err(|_| "SM2 解密失败，请检查密文、私钥与 C1C3C2/C1C2C3 模式是否匹配".to_string())?;
    decode_bytes_with_charset(&plain_bytes, charset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sm2_roundtrip_modes_and_fallbacks() {
        let kp = generate_sm2_key_pair().unwrap();
        assert_eq!(kp.public_key.len(), 130);
        assert!(kp.public_key.starts_with("04"));
        assert_eq!(kp.private_key.len(), 64);

        let msg = "Hello 国密 SM2 2026!";

        // C1C3C2 hex & missing 04 prefix fallback
        let ct = sm2_encrypt(&kp.public_key, msg, "hex", "C1C3C2", "UTF-8").unwrap();
        assert_eq!(
            sm2_decrypt(&kp.private_key, &ct, "hex", "C1C3C2", "UTF-8").unwrap(),
            msg
        );
        // Strip leading "04" from ciphertext and verify fallback works
        assert_eq!(
            sm2_decrypt(&kp.private_key, &ct[2..], "hex", "C1C3C2", "UTF-8").unwrap(),
            msg
        );

        // C1C2C3 base64 & 64-byte raw pubkey (no 04) & 33-byte 00-prefixed privkey
        let ct_old = sm2_encrypt(&kp.public_key[2..], msg, "base64", "C1C2C3", "UTF-8").unwrap();
        let java_priv = format!("00{}", kp.private_key);
        assert_eq!(
            sm2_decrypt(&java_priv, &ct_old, "base64", "C1C2C3", "UTF-8").unwrap(),
            msg
        );
    }
}
