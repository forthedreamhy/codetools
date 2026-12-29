use base64::{Engine as _, engine::general_purpose};
use md5::{Digest as _, Md5};
use sha1::Sha1;
use sha2::{Sha256, Sha512};
use sm3::Sm3;

/// SM3 摘要（64 位小写 Hex）。
pub fn sm3_hash(input: &str) -> String {
    let sum = Sm3::digest(input.as_bytes());
    hex::encode(sum)
}

/// MD5 摘要（32 位小写 Hex）。
pub fn md5_hash(input: &str) -> String {
    let sum = Md5::digest(input.as_bytes());
    hex::encode(sum)
}

/// SHA 摘要（支持 SHA1 / SHA256 / SHA512）。
pub fn sha_hash(input: &str, sha_type: &str) -> Result<String, String> {
    match sha_type.trim().to_ascii_uppercase().as_str() {
        "1" | "SHA1" | "SHA-1" => Ok(hex::encode(Sha1::digest(input.as_bytes()))),
        "256" | "SHA256" | "SHA-256" => Ok(hex::encode(Sha256::digest(input.as_bytes()))),
        "512" | "SHA512" | "SHA-512" => Ok(hex::encode(Sha512::digest(input.as_bytes()))),
        _ => Err(format!("不支持的 SHA 算法类型: {sha_type}")),
    }
}

/// 标准 Base64 编码。
pub fn base64_encode(input: &str) -> String {
    general_purpose::STANDARD.encode(input.as_bytes())
}

/// 标准 Base64 解码（容错空白字符与省略填充符、URL-safe 变体）。
pub fn base64_decode(input: &str) -> Result<String, String> {
    let bytes = decode_base64_loose(input).map_err(|e| format!("Base64 解码失败: {e}"))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// 字符串按指定字符集转小写 Hex。
pub fn to_hex(input: &str, charset: &str) -> Result<String, String> {
    let bytes = encode_string_with_charset(input, charset)?;
    Ok(hex::encode(bytes))
}

/// 去除全部空白字符以及单次 `0x` / `0X` 前缀。
pub(crate) fn clean_hex_input(s: &str) -> String {
    let clean: String = s
        .chars()
        .filter(|&c| !matches!(c, ' ' | '\n' | '\r' | '\t'))
        .collect();
    if let Some(rest) = clean.strip_prefix("0x").or_else(|| clean.strip_prefix("0X")) {
        rest.to_string()
    } else {
        clean
    }
}

/// Hex 字符串按指定字符集解码为文本。
pub fn hex_to_string(hex_input: &str, charset: &str) -> Result<String, String> {
    let clean = clean_hex_input(hex_input);
    let bytes = hex::decode(&clean).map_err(|e| format!("不合法的 16 进制字符串: {e}"))?;
    decode_bytes_with_charset(&bytes, charset)
}

pub(crate) fn decode_base64_loose(s: &str) -> Result<Vec<u8>, String> {
    let clean: String = s
        .chars()
        .filter(|&c| !matches!(c, ' ' | '\n' | '\r' | '\t'))
        .collect();
    if let Ok(b) = general_purpose::STANDARD.decode(&clean) {
        return Ok(b);
    }
    if let Ok(b) = general_purpose::STANDARD_NO_PAD.decode(&clean) {
        return Ok(b);
    }
    if let Ok(b) = general_purpose::URL_SAFE.decode(&clean) {
        return Ok(b);
    }
    general_purpose::URL_SAFE_NO_PAD
        .decode(&clean)
        .map_err(|e| e.to_string())
}

fn normalize_charset(charset: &str) -> String {
    charset.trim().to_ascii_uppercase().replace('_', "-")
}

pub(crate) fn encode_string_with_charset(s: &str, charset: &str) -> Result<Vec<u8>, String> {
    let cs = normalize_charset(charset);
    match cs.as_str() {
        "" | "UTF-8" | "UTF8" => Ok(s.as_bytes().to_vec()),
        "US-ASCII" | "ASCII" => {
            let mut out = Vec::with_capacity(s.len());
            for ch in s.chars() {
                if (ch as u32) <= 0x7F {
                    out.push(ch as u8);
                } else {
                    out.push(b'?');
                }
            }
            Ok(out)
        }
        "ISO-8859-1" | "LATIN1" => {
            let mut out = Vec::with_capacity(s.len());
            for ch in s.chars() {
                let cp = ch as u32;
                if cp <= 0xFF {
                    out.push(cp as u8);
                } else {
                    return Err(format!("文本包含 {cs} 字符集不支持的字符"));
                }
            }
            Ok(out)
        }
        "UTF-16BE" => {
            let mut out = Vec::with_capacity(s.len() * 2);
            for unit in s.encode_utf16() {
                out.extend_from_slice(&unit.to_be_bytes());
            }
            Ok(out)
        }
        "UTF-16LE" => {
            let mut out = Vec::with_capacity(s.len() * 2);
            for unit in s.encode_utf16() {
                out.extend_from_slice(&unit.to_le_bytes());
            }
            Ok(out)
        }
        "UTF-16" => {
            // 对齐 Java UTF-16：编码时带 FE FF 大端 BOM
            let mut out = Vec::with_capacity(2 + s.len() * 2);
            out.extend_from_slice(&[0xFE, 0xFF]);
            for unit in s.encode_utf16() {
                out.extend_from_slice(&unit.to_be_bytes());
            }
            Ok(out)
        }
        _ => Err(format!("不支持的字符编码: {charset}")),
    }
}

pub(crate) fn decode_bytes_with_charset(b: &[u8], charset: &str) -> Result<String, String> {
    let cs = normalize_charset(charset);
    match cs.as_str() {
        "" | "UTF-8" | "UTF8" => Ok(String::from_utf8_lossy(b).into_owned()),
        "US-ASCII" | "ASCII" => Ok(b
            .iter()
            .map(|&ch| if ch <= 0x7F { ch as char } else { '\u{FFFD}' })
            .collect()),
        "ISO-8859-1" | "LATIN1" => Ok(b.iter().map(|&ch| ch as char).collect()),
        "UTF-16BE" => decode_utf16_bytes(b, true),
        "UTF-16LE" => decode_utf16_bytes(b, false),
        "UTF-16" => {
            if b.len() >= 2 && b[0] == 0xFE && b[1] == 0xFF {
                decode_utf16_bytes(&b[2..], true)
            } else if b.len() >= 2 && b[0] == 0xFF && b[1] == 0xFE {
                decode_utf16_bytes(&b[2..], false)
            } else {
                decode_utf16_bytes(b, true)
            }
        }
        _ => Err(format!("不支持的字符编码: {charset}")),
    }
}

fn decode_utf16_bytes(b: &[u8], big_endian: bool) -> Result<String, String> {
    if !b.len().is_multiple_of(2) {
        return Err("UTF-16 字节长度必须为偶数".to_string());
    }
    let units: Vec<u16> = b
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| {
            if big_endian {
                u16::from_be_bytes([c[0], c[1]])
            } else {
                u16::from_le_bytes([c[0], c[1]])
            }
        })
        .collect();
    Ok(String::from_utf16_lossy(&units))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hashes_and_codecs() {
        assert_eq!(
            sm3_hash("abc"),
            "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0"
        );
        assert_eq!(md5_hash("hello"), "5d41402abc4b2a76b9719d911017c592");
        assert_eq!(
            sha_hash("hello", "SHA1").unwrap(),
            "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d"
        );
        assert_eq!(
            sha_hash("hello", "SHA256").unwrap(),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        assert_eq!(sha_hash("hello", "SHA512").unwrap().len(), 128);

        let b64 = base64_encode("CodeTools 中文");
        assert_eq!(base64_decode(&b64).unwrap(), "CodeTools 中文");
        assert_eq!(
            base64_decode(b64.trim_end_matches('=')).unwrap(),
            "CodeTools 中文"
        );

        let h_utf16 = to_hex("AB", "UTF-16").unwrap();
        assert_eq!(h_utf16, "feff00410042");
        assert_eq!(hex_to_string(&format!("0x{h_utf16}"), "UTF-16").unwrap(), "AB");
        assert_eq!(to_hex("中A", "US-ASCII").unwrap(), "3f41");
    }
}
