use aes::{Aes128, Aes192, Aes256};
use base64::{Engine as _, engine::general_purpose};
use cipher::{Array, BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
use rand::RngExt;
use sm4::Sm4;

use super::codec::{
    clean_hex_input, decode_base64_loose, decode_bytes_with_charset, encode_string_with_charset,
};

const BLOCK_SIZE: usize = 16;

enum BlockCipherKind {
    Sm4(Sm4),
    Aes128(Aes128),
    Aes192(Aes192),
    Aes256(Aes256),
}

impl BlockCipherKind {
    fn new(algo: &str, key: &[u8]) -> Result<Self, String> {
        match algo.trim().to_ascii_uppercase().as_str() {
            "SM4" => {
                if key.len() != BLOCK_SIZE {
                    return Err(format!(
                        "不合法的 SM4 key（需 16 字节，当前 {} 字节）",
                        key.len()
                    ));
                }
                Ok(Self::Sm4(Sm4::new_from_slice(key).map_err(|e| e.to_string())?))
            }
            "AES" => match key.len() {
                16 => Ok(Self::Aes128(
                    Aes128::new_from_slice(key).map_err(|e| e.to_string())?,
                )),
                24 => Ok(Self::Aes192(
                    Aes192::new_from_slice(key).map_err(|e| e.to_string())?,
                )),
                32 => Ok(Self::Aes256(
                    Aes256::new_from_slice(key).map_err(|e| e.to_string())?,
                )),
                _ => Err(format!(
                    "不合法的 AES key（需 16/24/32 字节，当前 {} 字节）",
                    key.len()
                )),
            },
            _ => Err(format!("不支持的对称算法: {algo}")),
        }
    }

    fn encrypt_block(&self, block: &mut [u8; BLOCK_SIZE]) {
        let mut arr = Array::from(*block);
        match self {
            Self::Sm4(c) => c.encrypt_block(&mut arr),
            Self::Aes128(c) => c.encrypt_block(&mut arr),
            Self::Aes192(c) => c.encrypt_block(&mut arr),
            Self::Aes256(c) => c.encrypt_block(&mut arr),
        }
        block.copy_from_slice(arr.as_slice());
    }

    fn decrypt_block(&self, block: &mut [u8; BLOCK_SIZE]) {
        let mut arr = Array::from(*block);
        match self {
            Self::Sm4(c) => c.decrypt_block(&mut arr),
            Self::Aes128(c) => c.decrypt_block(&mut arr),
            Self::Aes192(c) => c.decrypt_block(&mut arr),
            Self::Aes256(c) => c.decrypt_block(&mut arr),
        }
        block.copy_from_slice(arr.as_slice());
    }
}

/// 统一的 SM4 / AES 加密入口。
/// algo: "SM4" | "AES"
/// mode: "CBC" | "ECB" | "CFB" | "OFB" | "CTR"
/// padding: "ZeroPadding" | "PKCS5Padding" | "PKCS7Padding" | "NoPadding" | "ISO10126Padding"
/// output_format: "hex" | "base64"
#[allow(clippy::too_many_arguments)]
pub fn symmetric_encrypt(
    algo: &str,
    plaintext: &str,
    key: &str,
    iv: &str,
    mode: &str,
    padding: &str,
    output_format: &str,
    charset: &str,
) -> Result<String, String> {
    if key.is_empty() {
        return Err("key 不能为空".to_string());
    }
    let cipher = BlockCipherKind::new(algo, key.as_bytes())?;
    let plain_bytes = encode_string_with_charset(plaintext, charset)?;

    let upper_mode = {
        let m = mode.trim().to_ascii_uppercase();
        if m.is_empty() {
            "CBC".to_string()
        } else {
            m
        }
    };

    // 流模式（CFB/OFB/CTR）不需要块填充；CBC/ECB 按 padding 处理
    let data_to_encrypt = if upper_mode == "CBC" || upper_mode == "ECB" {
        pad_block(&plain_bytes, BLOCK_SIZE, padding)?
    } else {
        plain_bytes
    };

    let cipher_bytes = encrypt_with_mode(&cipher, &data_to_encrypt, iv.as_bytes(), &upper_mode)?;

    match output_format.trim().to_ascii_lowercase().as_str() {
        "" | "0" | "hex" => Ok(hex::encode(&cipher_bytes)),
        "1" | "base64" => Ok(general_purpose::STANDARD.encode(&cipher_bytes)),
        _ => Err(format!("不支持的输出格式: {output_format}")),
    }
}

/// 统一的 SM4 / AES 解密入口。
#[allow(clippy::too_many_arguments)]
pub fn symmetric_decrypt(
    algo: &str,
    ciphertext: &str,
    key: &str,
    iv: &str,
    mode: &str,
    padding: &str,
    input_format: &str,
    charset: &str,
) -> Result<String, String> {
    if key.is_empty() {
        return Err("key 不能为空".to_string());
    }
    let ct_str = ciphertext.trim();
    if ct_str.is_empty() {
        return Err("密文不能为空".to_string());
    }

    let cipher = BlockCipherKind::new(algo, key.as_bytes())?;
    let cipher_bytes = match input_format.trim().to_ascii_lowercase().as_str() {
        "" | "0" | "hex" => {
            hex::decode(clean_hex_input(ct_str)).map_err(|e| format!("不合法的 Hex 密文: {e}"))?
        }
        "1" | "base64" => {
            decode_base64_loose(ct_str).map_err(|e| format!("不合法的 Base64 密文: {e}"))?
        }
        _ => return Err(format!("不支持的输入格式: {input_format}")),
    };

    let upper_mode = {
        let m = mode.trim().to_ascii_uppercase();
        if m.is_empty() {
            "CBC".to_string()
        } else {
            m
        }
    };

    let plain_padded = decrypt_with_mode(&cipher, &cipher_bytes, iv.as_bytes(), &upper_mode)?;
    let plain_bytes = if upper_mode == "CBC" || upper_mode == "ECB" {
        unpad_block(&plain_padded, BLOCK_SIZE, padding)?
    } else {
        plain_padded
    };

    decode_bytes_with_charset(&plain_bytes, charset)
}

fn require_iv(iv: &[u8], mode: &str) -> Result<[u8; BLOCK_SIZE], String> {
    if iv.len() != BLOCK_SIZE {
        return Err(format!(
            "不合法的 iv（{mode} 模式需 {BLOCK_SIZE} 字节，当前 {} 字节）",
            iv.len()
        ));
    }
    let mut arr = [0u8; BLOCK_SIZE];
    arr.copy_from_slice(iv);
    Ok(arr)
}

fn encrypt_with_mode(
    cipher: &BlockCipherKind,
    src: &[u8],
    iv: &[u8],
    mode: &str,
) -> Result<Vec<u8>, String> {
    match mode {
        "ECB" => {
            if !src.len().is_multiple_of(BLOCK_SIZE) {
                return Err(format!("ECB 加密数据长度必须是 {BLOCK_SIZE} 的整数倍"));
            }
            let mut dst = Vec::with_capacity(src.len());
            for chunk in src.as_chunks::<BLOCK_SIZE>().0 {
                let mut blk = *chunk;
                cipher.encrypt_block(&mut blk);
                dst.extend_from_slice(&blk);
            }
            Ok(dst)
        }
        "CBC" => {
            let mut prev = require_iv(iv, "CBC")?;
            if !src.len().is_multiple_of(BLOCK_SIZE) {
                return Err(format!("CBC 加密数据长度必须是 {BLOCK_SIZE} 的整数倍"));
            }
            let mut dst = Vec::with_capacity(src.len());
            for chunk in src.as_chunks::<BLOCK_SIZE>().0 {
                let mut blk = [0u8; BLOCK_SIZE];
                for i in 0..BLOCK_SIZE {
                    blk[i] = chunk[i] ^ prev[i];
                }
                cipher.encrypt_block(&mut blk);
                prev = blk;
                dst.extend_from_slice(&blk);
            }
            Ok(dst)
        }
        "CFB" => {
            // 对齐 Go crypto/cipher.NewCFBEncrypter（全分组 128-bit CFB）
            let mut feedback = require_iv(iv, "CFB")?;
            let mut dst = Vec::with_capacity(src.len());
            for chunk in src.chunks(BLOCK_SIZE) {
                let mut ks = feedback;
                cipher.encrypt_block(&mut ks);
                let mut next_fb = [0u8; BLOCK_SIZE];
                for (i, &b) in chunk.iter().enumerate() {
                    let c = b ^ ks[i];
                    dst.push(c);
                    next_fb[i] = c;
                }
                feedback = next_fb;
            }
            Ok(dst)
        }
        "OFB" => {
            let mut state = require_iv(iv, "OFB")?;
            let mut dst = Vec::with_capacity(src.len());
            for chunk in src.chunks(BLOCK_SIZE) {
                cipher.encrypt_block(&mut state);
                for (i, &b) in chunk.iter().enumerate() {
                    dst.push(b ^ state[i]);
                }
            }
            Ok(dst)
        }
        "CTR" => {
            let mut ctr = require_iv(iv, "CTR")?;
            let mut dst = Vec::with_capacity(src.len());
            for chunk in src.chunks(BLOCK_SIZE) {
                let mut ks = ctr;
                cipher.encrypt_block(&mut ks);
                inc_be128(&mut ctr);
                for (i, &b) in chunk.iter().enumerate() {
                    dst.push(b ^ ks[i]);
                }
            }
            Ok(dst)
        }
        _ => Err(format!("不支持的加密模式: {mode}")),
    }
}

fn decrypt_with_mode(
    cipher: &BlockCipherKind,
    src: &[u8],
    iv: &[u8],
    mode: &str,
) -> Result<Vec<u8>, String> {
    match mode {
        "ECB" => {
            if src.is_empty() || !src.len().is_multiple_of(BLOCK_SIZE) {
                return Err(format!("ECB 密文长度必须是 {BLOCK_SIZE} 的整数倍"));
            }
            let mut dst = Vec::with_capacity(src.len());
            for chunk in src.as_chunks::<BLOCK_SIZE>().0 {
                let mut blk = *chunk;
                cipher.decrypt_block(&mut blk);
                dst.extend_from_slice(&blk);
            }
            Ok(dst)
        }
        "CBC" => {
            let mut prev = require_iv(iv, "CBC")?;
            if src.is_empty() || !src.len().is_multiple_of(BLOCK_SIZE) {
                return Err(format!("CBC 密文长度必须是 {BLOCK_SIZE} 的整数倍"));
            }
            let mut dst = Vec::with_capacity(src.len());
            for chunk in src.as_chunks::<BLOCK_SIZE>().0 {
                let mut blk = *chunk;
                let ct = blk;
                cipher.decrypt_block(&mut blk);
                for i in 0..BLOCK_SIZE {
                    blk[i] ^= prev[i];
                }
                prev = ct;
                dst.extend_from_slice(&blk);
            }
            Ok(dst)
        }
        "CFB" => {
            // 对齐 Go crypto/cipher.NewCFBDecrypter（全分组 128-bit CFB）
            let mut feedback = require_iv(iv, "CFB")?;
            let mut dst = Vec::with_capacity(src.len());
            for chunk in src.chunks(BLOCK_SIZE) {
                let mut ks = feedback;
                cipher.encrypt_block(&mut ks);
                let mut next_fb = [0u8; BLOCK_SIZE];
                for (i, &c) in chunk.iter().enumerate() {
                    dst.push(c ^ ks[i]);
                    next_fb[i] = c;
                }
                feedback = next_fb;
            }
            Ok(dst)
        }
        "OFB" => encrypt_with_mode(cipher, src, iv, "OFB"),
        "CTR" => encrypt_with_mode(cipher, src, iv, "CTR"),
        _ => Err(format!("不支持的加密模式: {mode}")),
    }
}

fn inc_be128(ctr: &mut [u8; BLOCK_SIZE]) {
    for b in ctr.iter_mut().rev() {
        let (val, carry) = b.overflowing_add(1);
        *b = val;
        if !carry {
            break;
        }
    }
}

fn normalize_padding(padding: &str) -> &str {
    match padding.trim().to_ascii_lowercase().as_str() {
        "0" | "nopadding" => "NoPadding",
        "" | "1" | "zeropadding" => "ZeroPadding",
        "2" | "iso10126padding" => "ISO10126Padding",
        "5" | "pkcs5padding" | "pkcs7padding" => "PKCS5Padding",
        _ => padding,
    }
}

fn pad_block(src: &[u8], block_size: usize, padding: &str) -> Result<Vec<u8>, String> {
    match normalize_padding(padding) {
        "NoPadding" => {
            if !src.len().is_multiple_of(block_size) {
                return Err(format!(
                    "NoPadding 模式下明文字节长度({})必须是 {} 的整数倍",
                    src.len(),
                    block_size
                ));
            }
            Ok(src.to_vec())
        }
        "ZeroPadding" => {
            // 对齐 Hutool SymmetricCrypto ZeroPadding：长度不是 blockSize 倍数时补 0x00；空串补一个块，整块倍数不额外补块
            let rem = src.len() % block_size;
            if !src.is_empty() && rem == 0 {
                return Ok(src.to_vec());
            }
            let pad_len = block_size - rem;
            let mut dst = Vec::with_capacity(src.len() + pad_len);
            dst.extend_from_slice(src);
            dst.resize(src.len() + pad_len, 0u8);
            Ok(dst)
        }
        "PKCS5Padding" => {
            let pad_len = block_size - (src.len() % block_size);
            let mut dst = Vec::with_capacity(src.len() + pad_len);
            dst.extend_from_slice(src);
            dst.resize(src.len() + pad_len, pad_len as u8);
            Ok(dst)
        }
        "ISO10126Padding" => {
            let pad_len = block_size - (src.len() % block_size);
            let mut dst = Vec::with_capacity(src.len() + pad_len);
            dst.extend_from_slice(src);
            if pad_len > 1 {
                let mut rng = rand::rng();
                for _ in 0..(pad_len - 1) {
                    dst.push(rng.random());
                }
            }
            dst.push(pad_len as u8);
            Ok(dst)
        }
        _ => Err(format!("对称分组加密不支持填充模式: {padding}")),
    }
}

fn unpad_block(src: &[u8], block_size: usize, padding: &str) -> Result<Vec<u8>, String> {
    if src.is_empty() {
        return Ok(Vec::new());
    }
    match normalize_padding(padding) {
        "NoPadding" => Ok(src.to_vec()),
        "ZeroPadding" => {
            let mut end = src.len();
            while end > 0 && src[end - 1] == 0x00 {
                end -= 1;
            }
            Ok(src[..end].to_vec())
        }
        "PKCS5Padding" => {
            let pad_len = *src.last().unwrap() as usize;
            if pad_len == 0 || pad_len > block_size || pad_len > src.len() {
                return Err(
                    "PKCS5/PKCS7 解密去填充失败，请检查密钥、IV、模式或填充方式".to_string(),
                );
            }
            for &b in &src[src.len() - pad_len..] {
                if b as usize != pad_len {
                    return Err(
                        "PKCS5/PKCS7 解密去填充校验失败，请检查密钥、IV、模式或填充方式"
                            .to_string(),
                    );
                }
            }
            Ok(src[..src.len() - pad_len].to_vec())
        }
        "ISO10126Padding" => {
            let pad_len = *src.last().unwrap() as usize;
            if pad_len == 0 || pad_len > block_size || pad_len > src.len() {
                return Err(
                    "ISO10126 解密去填充失败，请检查密钥、IV、模式或填充方式".to_string(),
                );
            }
            Ok(src[..src.len() - pad_len].to_vec())
        }
        _ => Err(format!("对称分组解密不支持填充模式: {padding}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sm4_and_aes_all_modes_and_paddings() {
        let key16 = "1234567890123456";
        let key32 = "12345678901234567890123456789012";
        let iv = "abcdef0123456789";
        let msg = "CodeTools SM4/AES 测试数据 1234567890!";

        for algo in ["SM4", "AES"] {
            for mode in ["CBC", "ECB", "CFB", "OFB", "CTR"] {
                for pad in ["ZeroPadding", "PKCS5Padding", "ISO10126Padding"] {
                    for fmt in ["hex", "base64"] {
                        let ct = symmetric_encrypt(algo, msg, key16, iv, mode, pad, fmt, "UTF-8")
                            .unwrap();
                        let pt = symmetric_decrypt(algo, &ct, key16, iv, mode, pad, fmt, "UTF-8")
                            .unwrap();
                        assert_eq!(pt, msg, "failed for {algo}/{mode}/{pad}/{fmt}");
                    }
                }
            }
        }

        // AES-256 + NoPadding (exact 16 bytes)
        let exact16 = "0123456789abcdef";
        let ct = symmetric_encrypt(
            "AES",
            exact16,
            key32,
            iv,
            "CBC",
            "NoPadding",
            "hex",
            "UTF-8",
        )
        .unwrap();
        let pt =
            symmetric_decrypt("AES", &ct, key32, iv, "CBC", "NoPadding", "hex", "UTF-8").unwrap();
        assert_eq!(pt, exact16);
    }
}
