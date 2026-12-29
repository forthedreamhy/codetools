use base64::{Engine as _, engine::general_purpose};
use der::pem::decode_vec as decode_pem_vec;
use pkcs8::{DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey};
use rsa::{
    PrivateKey, PublicKey,
    pkcs1::{DecodeRsaPrivateKey, DecodeRsaPublicKey},
    traits::PublicKeyParts,
};
use serde::{Deserialize, Serialize};
use sm2::elliptic_curve::common::getrandom::SysRng;

use super::codec::{
    clean_hex_input, decode_base64_loose, decode_bytes_with_charset, encode_string_with_charset,
};

/// 生成的 RSA 密钥对（裸 Base64，兼容 Hutool / X.509 + PKCS#8）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RsaKeyPair {
    pub public_key: String,
    pub private_key: String,
    pub bits: usize,
}

/// 生成指定位数的 RSA 密钥对（默认 2048 位，支持 1024/2048/3072/4096）。
pub fn generate_rsa_key_pair(bits: usize) -> Result<RsaKeyPair, String> {
    let bits = match bits {
        1024 | 2048 | 3072 | 4096 => bits,
        _ => 2048,
    };
    let priv_key =
        PrivateKey::new(&mut SysRng, bits).map_err(|e| format!("生成 RSA 密钥对失败: {e}"))?;
    let pub_key = priv_key.to_public_key();

    let pub_der = pub_key
        .to_public_key_der()
        .map_err(|e| format!("编码 RSA 公钥失败: {e}"))?;
    let priv_der = priv_key
        .to_pkcs8_der()
        .map_err(|e| format!("编码 RSA 私钥失败: {e}"))?;

    Ok(RsaKeyPair {
        public_key: general_purpose::STANDARD.encode(pub_der.as_bytes()),
        private_key: general_purpose::STANDARD.encode(priv_der.as_bytes()),
        bits,
    })
}

fn parse_rsa_public_key(pub_str: &str) -> Result<PublicKey, String> {
    let s = pub_str.trim();
    if s.is_empty() {
        return Err("RSA 公钥不能为空".to_string());
    }

    let der_bytes = if s.contains("-----BEGIN ") {
        if let Ok((_label, bytes)) = decode_pem_vec(s.as_bytes()) {
            bytes
        } else {
            decode_base64_loose(s).map_err(|e| format!("RSA 公钥 Base64 解码失败: {e}"))?
        }
    } else {
        decode_base64_loose(s).map_err(|e| format!("RSA 公钥 Base64 解码失败: {e}"))?
    };

    if let Ok(pk) = PublicKey::from_public_key_der(&der_bytes) {
        return Ok(pk);
    }
    if let Ok(pk) = PublicKey::from_pkcs1_der(&der_bytes) {
        return Ok(pk);
    }
    Err("无法解析 RSA 公钥（支持 X.509 / PKCS#1 的 Base64 或 PEM 格式）".to_string())
}

fn parse_rsa_private_key(priv_str: &str) -> Result<PrivateKey, String> {
    let s = priv_str.trim();
    if s.is_empty() {
        return Err("RSA 私钥不能为空".to_string());
    }

    let der_bytes = if s.contains("-----BEGIN ") {
        if let Ok((_label, bytes)) = decode_pem_vec(s.as_bytes()) {
            bytes
        } else {
            decode_base64_loose(s).map_err(|e| format!("RSA 私钥 Base64 解码失败: {e}"))?
        }
    } else {
        decode_base64_loose(s).map_err(|e| format!("RSA 私钥 Base64 解码失败: {e}"))?
    };

    if let Ok(sk) = PrivateKey::from_pkcs8_der(&der_bytes) {
        return Ok(sk);
    }
    if let Ok(sk) = PrivateKey::from_pkcs1_der(&der_bytes) {
        return Ok(sk);
    }
    Err("无法解析 RSA 私钥（支持 PKCS#8 / PKCS#1 的 Base64 或 PEM 格式）".to_string())
}

/// RSA 公钥（PKCS1v15）自动分段加密。
/// output_mode: "hex" (0) | "bcd" (1) | "base64" (2)
pub fn rsa_encrypt(
    pub_key_str: &str,
    plaintext: &str,
    output_mode: &str,
    charset: &str,
) -> Result<String, String> {
    let pub_key = parse_rsa_public_key(pub_key_str)?;
    let data = encode_string_with_charset(plaintext, charset)?;

    let key_size = pub_key.size();
    if key_size <= 11 {
        return Err("RSA 密钥长度过短".to_string());
    }
    let max_block = key_size - 11;

    let mut out = Vec::new();
    if data.is_empty() {
        let enc = pub_key
            .pkcs1v15_encrypt(&[])
            .map_err(|e| format!("RSA 加密失败: {e}"))?;
        out.extend_from_slice(&enc);
    } else {
        for chunk in data.chunks(max_block) {
            let enc = pub_key
                .pkcs1v15_encrypt(chunk)
                .map_err(|e| format!("RSA 加密失败: {e}"))?;
            out.extend_from_slice(&enc);
        }
    }

    match output_mode.trim().to_ascii_lowercase().as_str() {
        "" | "0" | "hex" => Ok(hex::encode(&out)),
        "1" | "bcd" => Ok(hex::encode_upper(&out)),
        "2" | "base64" => Ok(general_purpose::STANDARD.encode(&out)),
        _ => Err(format!("不支持的输出模式: {output_mode}")),
    }
}

/// RSA 私钥（PKCS1v15）自动分段解密。
/// input_mode: "hex" (0) | "bcd" (1) | "base64" (2)
pub fn rsa_decrypt(
    priv_key_str: &str,
    ciphertext: &str,
    input_mode: &str,
    charset: &str,
) -> Result<String, String> {
    let priv_key = parse_rsa_private_key(priv_key_str)?;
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

    let block_size = priv_key.size();
    if !cipher_bytes.len().is_multiple_of(block_size) {
        return Err(format!(
            "RSA 密文字节长度({})不是密钥块大小({})的整数倍",
            cipher_bytes.len(),
            block_size
        ));
    }

    let mut out = Vec::new();
    for chunk in cipher_bytes.chunks_exact(block_size) {
        let dec = priv_key
            .pkcs1v15_decrypt(chunk)
            .map_err(|e| format!("RSA 解密失败: {e}"))?;
        out.extend_from_slice(&dec);
    }

    decode_bytes_with_charset(&out, charset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rsa_segmented_roundtrip() {
        let kp = generate_rsa_key_pair(1024).unwrap();
        assert_eq!(kp.bits, 1024);

        // Longer than 1024/8 - 11 = 117 bytes to verify automatic chunk segmentation
        let long_msg = "CodeTools RSA 分段加密测试-".repeat(12);
        let ct = rsa_encrypt(&kp.public_key, &long_msg, "base64", "UTF-8").unwrap();
        let pt = rsa_decrypt(&kp.private_key, &ct, "base64", "UTF-8").unwrap();
        assert_eq!(pt, long_msg);

        let ct_hex = rsa_encrypt(&kp.public_key, "hello", "bcd", "UTF-8").unwrap();
        assert_eq!(
            rsa_decrypt(&kp.private_key, &ct_hex, "bcd", "UTF-8").unwrap(),
            "hello"
        );
    }
}
