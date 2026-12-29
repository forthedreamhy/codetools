use num_bigint::{BigInt, Sign};
use num_rational::BigRational;
use num_traits::{Signed, ToPrimitive, Zero};
use serde::{Deserialize, Serialize};

const BASE62_ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

/// 单个目标进制的转换结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RadixItem {
    pub base: u32,
    pub label: String,
    pub value: String,
    pub grouped: Option<String>,
}

/// 进制换算全部结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RadixResult {
    pub from_base: u32,
    pub negative: bool,
    pub bit_length: u64,
    pub byte_length: u64,
    pub items: Vec<RadixItem>,
}

/// 将任意精度整数（支持 2/8/10/16/32/36/62 进制）转换为全部常用进制。
pub fn convert_radix(input: &str, from_base: u32) -> Result<RadixResult, String> {
    let raw = input.trim();
    if raw.is_empty() {
        return Err("请输入待转换的数值".to_string());
    }

    // 去掉空格、下划线、逗号等可读分隔符
    let cleaned_owned: String = raw
        .chars()
        .filter(|&c| !matches!(c, ' ' | '_' | ','))
        .collect();
    if cleaned_owned.len() > 4096 {
        return Err("输入长度超出限制（最多支持 4096 位字符）".to_string());
    }

    let mut cleaned = cleaned_owned.as_str();
    let mut negative = false;
    if let Some(rest) = cleaned.strip_prefix('-') {
        negative = true;
        cleaned = rest;
    } else if let Some(rest) = cleaned.strip_prefix('+') {
        cleaned = rest;
    }

    // 单次剥离常见进制前缀（避免重复剥离如 0x0Xff）
    cleaned = match from_base {
        2 => cleaned
            .strip_prefix("0b")
            .or_else(|| cleaned.strip_prefix("0B"))
            .unwrap_or(cleaned),
        8 => cleaned
            .strip_prefix("0o")
            .or_else(|| cleaned.strip_prefix("0O"))
            .unwrap_or(cleaned),
        16 => cleaned
            .strip_prefix("0x")
            .or_else(|| cleaned.strip_prefix("0X"))
            .unwrap_or(cleaned),
        _ => cleaned,
    };

    if cleaned.is_empty() {
        return Err("请输入有效的数字内容".to_string());
    }

    let abs_val = parse_bigint_with_base(cleaned, from_base)?;
    let is_neg = negative && !abs_val.is_zero();

    let bit_len = abs_val.bits().max(1);
    let byte_len = bit_len.div_ceil(8);
    let sign_prefix = if is_neg { "-" } else { "" };

    let bin_str = abs_val.to_str_radix(2);
    let oct_str = abs_val.to_str_radix(8);
    let dec_str = abs_val.to_str_radix(10);
    let hex_lower = abs_val.to_str_radix(16);
    let hex_upper = hex_lower.to_ascii_uppercase();
    let b32_str = abs_val.to_str_radix(32).to_ascii_uppercase();
    let b36_str = abs_val.to_str_radix(36).to_ascii_uppercase();
    let b62_str = encode_base62(&abs_val);

    let items = vec![
        RadixItem {
            base: 2,
            label: "二进制 (BIN)".to_string(),
            value: format!("{sign_prefix}{bin_str}"),
            grouped: Some(format!("{sign_prefix}{}", group_from_right(&bin_str, 4, " "))),
        },
        RadixItem {
            base: 8,
            label: "八进制 (OCT)".to_string(),
            value: format!("{sign_prefix}{oct_str}"),
            grouped: None,
        },
        RadixItem {
            base: 10,
            label: "十进制 (DEC)".to_string(),
            value: format!("{sign_prefix}{dec_str}"),
            grouped: Some(format!("{sign_prefix}{}", group_from_right(&dec_str, 3, ","))),
        },
        RadixItem {
            base: 16,
            label: "十六进制大写 (HEX)".to_string(),
            value: format!("{sign_prefix}{hex_upper}"),
            grouped: Some(format!("{sign_prefix}0x{hex_upper}")),
        },
        RadixItem {
            base: 16,
            label: "十六进制小写 (hex)".to_string(),
            value: format!("{sign_prefix}{hex_lower}"),
            grouped: Some(format!("{sign_prefix}0x{hex_lower}")),
        },
        RadixItem {
            base: 32,
            label: "32 进制 (Base32)".to_string(),
            value: format!("{sign_prefix}{b32_str}"),
            grouped: None,
        },
        RadixItem {
            base: 36,
            label: "36 进制 (Base36)".to_string(),
            value: format!("{sign_prefix}{b36_str}"),
            grouped: None,
        },
        RadixItem {
            base: 62,
            label: "62 进制 (0-9A-Za-z)".to_string(),
            value: format!("{sign_prefix}{b62_str}"),
            grouped: None,
        },
    ];

    Ok(RadixResult {
        from_base,
        negative: is_neg,
        bit_length: bit_len,
        byte_length: byte_len,
        items,
    })
}

fn parse_bigint_with_base(s: &str, base: u32) -> Result<BigInt, String> {
    match base {
        2 | 8 | 10 | 16 | 32 | 36 => {
            // 禁止内嵌符号字符，避免 BigInt::parse_bytes 接受 "+/-"
            if s.starts_with('+') || s.starts_with('-') {
                return Err(format!("输入内容不是合法的 {base} 进制数"));
            }
            BigInt::parse_bytes(s.as_bytes(), base)
                .ok_or_else(|| format!("输入内容不是合法的 {base} 进制数"))
        }
        62 => decode_base62(s),
        _ => Err(format!(
            "不支持的进制：{base}（支持 2 / 8 / 10 / 16 / 32 / 36 / 62）"
        )),
    }
}

fn decode_base62(s: &str) -> Result<BigInt, String> {
    let mut res = BigInt::zero();
    let base = BigInt::from(62u32);
    for ch in s.chars() {
        let idx = if ch.is_ascii() {
            BASE62_ALPHABET.iter().position(|&b| b == ch as u8)
        } else {
            None
        };
        let Some(idx) = idx else {
            return Err(format!(
                "62 进制包含非法字符：{ch}（仅允许 0-9、A-Z、a-z）"
            ));
        };
        res = res * &base + BigInt::from(idx as u32);
    }
    Ok(res)
}

fn encode_base62(v: &BigInt) -> String {
    if v.is_zero() {
        return "0".to_string();
    }
    let mut tmp = v.clone();
    let base = BigInt::from(62u32);
    let mut chars = Vec::new();
    while !tmp.is_zero() {
        let rem = (&tmp % &base).to_usize().unwrap_or(0);
        tmp /= &base;
        chars.push(BASE62_ALPHABET[rem] as char);
    }
    chars.reverse();
    chars.into_iter().collect()
}

fn group_from_right(s: &str, size: usize, sep: &str) -> String {
    if s.len() <= size {
        return s.to_string();
    }
    let mut parts = Vec::new();
    let rem = s.len() % size;
    if rem > 0 {
        parts.push(&s[..rem]);
    }
    let mut i = rem;
    while i < s.len() {
        parts.push(&s[i..i + size]);
        i += size;
    }
    parts.join(sep)
}

// ==================== 字节单位换算 ====================

/// 单个单位的换算值。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ByteUnitItem {
    pub unit: String,
    pub label: String,
    pub group: String, // bit | iec | si
    pub value: String,
}

/// 完整的字节单位换算表。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ByteUnitResult {
    pub input_value: String,
    pub input_unit: String,
    pub human_iec: String,
    pub human_si: String,
    pub total_bytes: String,
    pub total_bits: String,
    pub items: Vec<ByteUnitItem>,
}

struct UnitDef {
    unit: &'static str,
    label: &'static str,
    group: &'static str,
    bits: BigInt,
}

fn build_unit_defs() -> Vec<UnitDef> {
    let pow = |base: u64, exp: u32| -> BigInt { BigInt::from(base).pow(exp) };
    let mul8 = |n: BigInt| -> BigInt { n * BigInt::from(8u32) };
    vec![
        // 比特类
        UnitDef { unit: "bit", label: "比特 (bit)", group: "bit", bits: BigInt::from(1u32) },
        UnitDef { unit: "Kbit", label: "千比特 (Kbit / Kb)", group: "bit", bits: pow(1000, 1) },
        UnitDef { unit: "Mbit", label: "兆比特 (Mbit / Mb)", group: "bit", bits: pow(1000, 2) },
        UnitDef { unit: "Gbit", label: "吉比特 (Gbit / Gb)", group: "bit", bits: pow(1000, 3) },
        UnitDef { unit: "Tbit", label: "太比特 (Tbit / Tb)", group: "bit", bits: pow(1000, 4) },
        // 字节与二进制 IEC (1024 制)
        UnitDef { unit: "B", label: "字节 (Byte)", group: "iec", bits: BigInt::from(8u32) },
        UnitDef { unit: "KiB", label: "KiB (1024 B)", group: "iec", bits: mul8(pow(1024, 1)) },
        UnitDef { unit: "MiB", label: "MiB (1024² B)", group: "iec", bits: mul8(pow(1024, 2)) },
        UnitDef { unit: "GiB", label: "GiB (1024³ B)", group: "iec", bits: mul8(pow(1024, 3)) },
        UnitDef { unit: "TiB", label: "TiB (1024⁴ B)", group: "iec", bits: mul8(pow(1024, 4)) },
        UnitDef { unit: "PiB", label: "PiB (1024⁵ B)", group: "iec", bits: mul8(pow(1024, 5)) },
        // 十进制 SI (1000 制)
        UnitDef { unit: "KB", label: "KB (1000 B)", group: "si", bits: mul8(pow(1000, 1)) },
        UnitDef { unit: "MB", label: "MB (1000² B)", group: "si", bits: mul8(pow(1000, 2)) },
        UnitDef { unit: "GB", label: "GB (1000³ B)", group: "si", bits: mul8(pow(1000, 3)) },
        UnitDef { unit: "TB", label: "TB (1000⁴ B)", group: "si", bits: mul8(pow(1000, 4)) },
        UnitDef { unit: "PB", label: "PB (1000⁵ B)", group: "si", bits: mul8(pow(1000, 5)) },
    ]
}

/// 使用高精度有理数进行 bit / Byte / IEC(1024) / SI(1000) 全量换算。
pub fn convert_bytes(value_str: &str, unit: &str) -> Result<ByteUnitResult, String> {
    let cleaned: String = value_str
        .trim()
        .chars()
        .filter(|&c| !matches!(c, ' ' | '_' | ','))
        .collect();
    if cleaned.is_empty() {
        return Err("请输入待换算的数值".to_string());
    }
    if cleaned.len() > 128 {
        return Err("输入数值过长（最多 128 位字符）".to_string());
    }
    if cleaned.contains('/') {
        return Err("请输入十进制整数或小数（不支持分数格式）".to_string());
    }

    let input_rat = parse_decimal_rational(&cleaned)?;
    if input_rat.is_negative() {
        return Err("存储容量数值不能为负数".to_string());
    }

    let defs = build_unit_defs();
    let src_def = resolve_byte_unit(&defs, unit.trim())
        .ok_or_else(|| format!("不支持的单位：{unit}"))?;

    let total_bits = &input_rat * BigRational::from_integer(src_def.bits.clone());
    let total_bytes = &total_bits / BigRational::from_integer(BigInt::from(8u32));

    let items = defs
        .iter()
        .map(|d| {
            let val = &total_bits / BigRational::from_integer(d.bits.clone());
            ByteUnitItem {
                unit: d.unit.to_string(),
                label: d.label.to_string(),
                group: d.group.to_string(),
                value: format_rat(&val, 8),
            }
        })
        .collect();

    Ok(ByteUnitResult {
        input_value: cleaned,
        input_unit: src_def.unit.to_string(),
        human_iec: format_human_bytes(&total_bytes, 1024, &["B", "KiB", "MiB", "GiB", "TiB", "PiB"]),
        human_si: format_human_bytes(&total_bytes, 1000, &["B", "KB", "MB", "GB", "TB", "PB"]),
        total_bytes: format_rat(&total_bytes, 6),
        total_bits: format_rat(&total_bits, 6),
        items,
    })
}

fn parse_decimal_rational(s: &str) -> Result<BigRational, String> {
    let mut rest = s;
    let mut neg = false;
    if let Some(r) = rest.strip_prefix('-') {
        neg = true;
        rest = r;
    } else if let Some(r) = rest.strip_prefix('+') {
        rest = r;
    }

    let (mantissa, exp_val): (&str, i64) = if let Some(idx) = rest.find(['e', 'E']) {
        let m = &rest[..idx];
        let exp_str = &rest[idx + 1..];
        if exp_str.is_empty() || exp_str.len() > 6 {
            return Err("科学计数法指数超出合理范围（允许 -1000 至 1000）".to_string());
        }
        let e: i64 = exp_str
            .parse()
            .map_err(|_| "科学计数法指数超出合理范围（允许 -1000 至 1000）".to_string())?;
        if !(-1000..=1000).contains(&e) {
            return Err("科学计数法指数超出合理范围（允许 -1000 至 1000）".to_string());
        }
        (m, e)
    } else {
        (rest, 0)
    };

    if mantissa.is_empty() {
        return Err("请输入合法的数字（支持整数与小数）".to_string());
    }

    let parts: Vec<&str> = mantissa.split('.').collect();
    if parts.len() > 2 {
        return Err("请输入合法的数字（支持整数与小数）".to_string());
    }
    let int_part = parts[0];
    let frac_part = if parts.len() == 2 { parts[1] } else { "" };
    if int_part.is_empty() && frac_part.is_empty() {
        return Err("请输入合法的数字（支持整数与小数）".to_string());
    }
    if !int_part.bytes().all(|b| b.is_ascii_digit())
        || !frac_part.bytes().all(|b| b.is_ascii_digit())
    {
        return Err("请输入合法的数字（支持整数与小数）".to_string());
    }

    let digits = format!("{int_part}{frac_part}");
    let mut num = BigInt::parse_bytes(digits.as_bytes(), 10)
        .ok_or_else(|| "请输入合法的数字（支持整数与小数）".to_string())?;
    if neg && !num.is_zero() {
        num = -num;
    }

    let total_exp = exp_val - (frac_part.len() as i64);
    let ten = BigInt::from(10u32);
    let rat = if total_exp >= 0 {
        BigRational::from_integer(num * ten.pow(total_exp as u32))
    } else {
        BigRational::new(num, ten.pow((-total_exp) as u32))
    };
    Ok(rat)
}

fn format_human_bytes(bytes_rat: &BigRational, step: u64, units: &[&str]) -> String {
    let mut cur = bytes_rat.clone();
    let divisor = BigRational::from_integer(BigInt::from(step));
    let mut idx = 0usize;
    while idx + 1 < units.len() && cur >= divisor {
        cur /= &divisor;
        idx += 1;
    }
    format!("{} {}", format_rat(&cur, 4), units[idx])
}

fn format_rat(r: &BigRational, max_decimals: usize) -> String {
    if r.is_zero() {
        return "0".to_string();
    }
    if r.is_integer() {
        return r.numer().to_string();
    }
    let sign = if r.is_negative() { "-" } else { "" };
    let abs_r = r.abs();

    // scaled = round(abs_r * 10^max_decimals)
    let scale = BigInt::from(10u32).pow(max_decimals as u32);
    let shifted = &abs_r * BigRational::from_integer(scale.clone());
    let numer = shifted.numer();
    let denom = shifted.denom();
    let mut q = numer / denom;
    let rem = numer % denom;
    if &rem * BigInt::from(2u32) >= *denom {
        q += BigInt::from(1u32);
    }

    let int_part = &q / &scale;
    let frac_part = &q % &scale;

    let mut s = if frac_part.is_zero() {
        int_part.to_string()
    } else {
        let mut frac_str = frac_part.to_string();
        if frac_str.len() < max_decimals {
            frac_str = format!("{}{}", "0".repeat(max_decimals - frac_str.len()), frac_str);
        }
        let trimmed = frac_str.trim_end_matches('0');
        format!("{int_part}.{trimmed}")
    };

    if s == "0" && r.numer().sign() == Sign::Plus {
        if let Some(f) = abs_r.to_f64() {
            if f == 0.0 {
                return "< 1e-300".to_string();
            }
            return format!("{f:.6e}");
        }
        return "< 1e-300".to_string();
    }

    if !sign.is_empty() && s != "0" {
        s.insert_str(0, sign);
    }
    s
}

/// 优先按区分大小写精确匹配，避免 Kb(比特) 误匹配 KB(字节) 造成 8 倍错误。
fn resolve_byte_unit<'a>(defs: &'a [UnitDef], u: &str) -> Option<&'a UnitDef> {
    if u.is_empty() {
        return None;
    }
    // 1. 精确区分大小写匹配
    if let Some(d) = defs.iter().find(|d| d.unit == u) {
        return Some(d);
    }
    // 2. 明确区分大小写的常见简写别名（小写 b 表示比特）
    let alias = match u {
        "b" => Some("bit"),
        "Kb" | "kb" | "kbit" => Some("Kbit"),
        "Mb" | "mb" | "mbit" => Some("Mbit"),
        "Gb" | "gb" | "gbit" => Some("Gbit"),
        "Tb" | "tb" | "tbit" => Some("Tbit"),
        "Byte" | "byte" | "bytes" => Some("B"),
        "kib" => Some("KiB"),
        "mib" => Some("MiB"),
        "gib" => Some("GiB"),
        "tib" => Some("TiB"),
        "pib" => Some("PiB"),
        _ => None,
    };
    if let Some(target) = alias {
        return defs.iter().find(|d| d.unit == target);
    }
    // 3. 其余非歧义形式做忽略大小写回退
    defs.iter().find(|d| d.unit.eq_ignore_ascii_case(u))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_radix_bigint_and_base62() {
        let res = convert_radix("1868482910384729184", 10).unwrap();
        let b62 = res.items.iter().find(|it| it.base == 62).unwrap().value.clone();
        let hex_upper = res
            .items
            .iter()
            .find(|it| it.label == "十六进制大写 (HEX)")
            .unwrap()
            .value
            .clone();

        let back = convert_radix(&b62, 62).unwrap();
        let dec = back.items.iter().find(|it| it.base == 10).unwrap();
        assert_eq!(dec.value, "1868482910384729184");
        assert_eq!(hex_upper, "19EE2F4EAE5EAC60");

        assert!(convert_radix("0x0Xff", 16).is_err());
    }

    #[test]
    fn test_convert_bytes_precision() {
        let res = convert_bytes("1", "GiB").unwrap();
        assert_eq!(res.total_bytes, "1073741824");
        assert_eq!(res.total_bits, "8589934592");

        assert!(convert_bytes("1e99999999", "B").is_err());

        let kb_bit = convert_bytes("8", "Kb").unwrap();
        assert_eq!(kb_bit.total_bytes, "1000");
    }
}
