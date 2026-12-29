use serde::{Deserialize, Serialize};

/// 单个捕获组的信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchGroup {
    pub index: usize,
    pub name: String,
    pub value: String,
    pub matched: bool,
    pub byte_start: Option<usize>,
    pub byte_end: Option<usize>,
    pub start: isize, // UTF-16 码元偏移，-1 表示未参与匹配
    pub end: isize,
}

/// 一次完整匹配及其所有捕获组。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchItem {
    pub index: usize,
    pub value: String,
    pub byte_start: usize,
    pub byte_end: usize,
    pub start: isize, // UTF-16 码元偏移
    pub end: isize,
    pub groups: Vec<MatchGroup>,
}

/// 正则引擎类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegexEngine {
    /// Fancy Regex（支持前后瞻、反向引用等高级语法）
    Fancy,
    /// Rust Regex（RE2 风格线性时间引擎）
    Rust,
}

/// 正则测试结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestResult {
    pub engine: String,
    pub match_count: usize,
    pub truncated: bool,
    pub matches: Vec<MatchItem>,
    pub replaced: String,
}

const MAX_MATCHES: usize = 2000;

/// 执行正则匹配与替换。
/// flags 支持: g (全局匹配), i (忽略大小写), m (多行 ^/$), s (单行点号匹配换行), u (Unicode)。
pub fn test_regex(
    pattern: &str,
    flags: &str,
    text: &str,
    replacement: &str,
    engine: RegexEngine,
) -> Result<TestResult, String> {
    if pattern.is_empty() {
        return Err("正则表达式不能为空".to_string());
    }

    let mut global = false;
    let mut flag_prefix = String::new();
    for ch in flags.chars() {
        match ch {
            'g' => global = true,
            'i' | 'm' | 's' => {
                if !flag_prefix.contains(ch) {
                    flag_prefix.push(ch);
                }
            }
            'u' => {}
            _ => return Err(format!("正则引擎不支持修饰符：{ch}")),
        }
    }

    // 兼容 JS 风格的 `\/` 转义与 `\uXXXX` Unicode 转义
    let normalized_pat = normalize_pattern_escapes(pattern);
    let compiled_pattern = if flag_prefix.is_empty() {
        normalized_pat
    } else {
        format!("(?{flag_prefix}){normalized_pat}")
    };

    let utf16_offsets = build_utf16_offset_table(text);

    match engine {
        RegexEngine::Rust => run_rust_regex(&compiled_pattern, global, text, replacement, &utf16_offsets),
        RegexEngine::Fancy => run_fancy_regex(&compiled_pattern, global, text, replacement, &utf16_offsets),
    }
}

/// 将 `\uXXXX` 转换为 Rust 正则原生支持的 `\u{XXXX}`（保持 `\u{...}` 原样）。
fn normalize_pattern_escapes(pat: &str) -> String {
    let bytes = pat.as_bytes();
    let mut out = String::with_capacity(pat.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            let next = bytes[i + 1];
            if next == b'\\' {
                out.push_str("\\\\");
                i += 2;
                continue;
            }
            if next == b'u' && i + 5 < bytes.len() && bytes[i + 2] != b'{' {
                let hex_part = &pat[i + 2..i + 6];
                if hex_part.bytes().all(|b| b.is_ascii_hexdigit()) {
                    out.push_str("\\u{");
                    out.push_str(hex_part);
                    out.push('}');
                    i += 6;
                    continue;
                }
            }
        }
        let ch = pat[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn run_rust_regex(
    compiled_pattern: &str,
    global: bool,
    text: &str,
    replacement: &str,
    utf16_offsets: &[isize],
) -> Result<TestResult, String> {
    let re = regex::Regex::new(compiled_pattern)
        .map_err(|e| format!("正则表达式语法错误（Rust RE2）：{e}"))?;
    let names: Vec<String> = re
        .capture_names()
        .map(|n| n.unwrap_or("").to_string())
        .collect();

    let mut matches = Vec::new();
    let mut truncated = false;

    if global {
        for (idx, caps) in re.captures_iter(text).enumerate() {
            if idx >= MAX_MATCHES {
                truncated = true;
                break;
            }
            matches.push(build_match_item_rust(idx + 1, &caps, &names, utf16_offsets));
        }
    } else if let Some(caps) = re.captures(text) {
        matches.push(build_match_item_rust(1, &caps, &names, utf16_offsets));
    }

    let replaced = apply_replacement(text, &matches, replacement);

    Ok(TestResult {
        engine: "rust-re2".to_string(),
        match_count: matches.len(),
        truncated,
        matches,
        replaced,
    })
}

fn build_match_item_rust(
    index: usize,
    caps: &regex::Captures<'_>,
    names: &[String],
    utf16_offsets: &[isize],
) -> MatchItem {
    let full = caps.get(0).unwrap();
    let mut groups = Vec::new();
    for g in 1..caps.len() {
        let name = names.get(g).cloned().unwrap_or_default();
        if let Some(m) = caps.get(g) {
            groups.push(MatchGroup {
                index: g,
                name,
                value: m.as_str().to_string(),
                matched: true,
                byte_start: Some(m.start()),
                byte_end: Some(m.end()),
                start: utf16_offsets[m.start()],
                end: utf16_offsets[m.end()],
            });
        } else {
            groups.push(MatchGroup {
                index: g,
                name,
                value: String::new(),
                matched: false,
                byte_start: None,
                byte_end: None,
                start: -1,
                end: -1,
            });
        }
    }
    MatchItem {
        index,
        value: full.as_str().to_string(),
        byte_start: full.start(),
        byte_end: full.end(),
        start: utf16_offsets[full.start()],
        end: utf16_offsets[full.end()],
        groups,
    }
}

fn run_fancy_regex(
    compiled_pattern: &str,
    global: bool,
    text: &str,
    replacement: &str,
    utf16_offsets: &[isize],
) -> Result<TestResult, String> {
    let re = fancy_regex::Regex::new(compiled_pattern)
        .map_err(|e| format!("正则表达式语法错误（Fancy）：{e}"))?;
    let names: Vec<String> = re
        .capture_names()
        .map(|n| n.unwrap_or("").to_string())
        .collect();

    let mut matches = Vec::new();
    let mut truncated = false;

    if global {
        for (idx, cap_res) in re.captures_iter(text).enumerate() {
            if idx >= MAX_MATCHES {
                truncated = true;
                break;
            }
            let caps = cap_res.map_err(|e| format!("正则匹配执行失败：{e}"))?;
            matches.push(build_match_item_fancy(idx + 1, &caps, &names, utf16_offsets));
        }
    } else if let Some(caps) = re
        .captures(text)
        .map_err(|e| format!("正则匹配执行失败：{e}"))?
    {
        matches.push(build_match_item_fancy(1, &caps, &names, utf16_offsets));
    }

    let replaced = apply_replacement(text, &matches, replacement);

    Ok(TestResult {
        engine: "fancy".to_string(),
        match_count: matches.len(),
        truncated,
        matches,
        replaced,
    })
}

fn build_match_item_fancy(
    index: usize,
    caps: &fancy_regex::Captures<'_, str>,
    names: &[String],
    utf16_offsets: &[isize],
) -> MatchItem {
    let full = caps.get(0).unwrap();
    let mut groups = Vec::new();
    for g in 1..caps.len() {
        let name = names.get(g).cloned().unwrap_or_default();
        if let Some(m) = caps.get(g) {
            groups.push(MatchGroup {
                index: g,
                name,
                value: m.as_str().to_string(),
                matched: true,
                byte_start: Some(m.start()),
                byte_end: Some(m.end()),
                start: utf16_offsets[m.start()],
                end: utf16_offsets[m.end()],
            });
        } else {
            groups.push(MatchGroup {
                index: g,
                name,
                value: String::new(),
                matched: false,
                byte_start: None,
                byte_end: None,
                start: -1,
                end: -1,
            });
        }
    }
    MatchItem {
        index,
        value: full.as_str().to_string(),
        byte_start: full.start(),
        byte_end: full.end(),
        start: utf16_offsets[full.start()],
        end: utf16_offsets[full.end()],
        groups,
    }
}

/// 统一的替换模板展开：兼容 `$&` / `$0`、`$1`..`$99`、`$name`、`${name}`、`$<name>`、`$$`。
fn apply_replacement(text: &str, matches: &[MatchItem], replacement: &str) -> String {
    if matches.is_empty() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0usize;
    for m in matches {
        if m.byte_start >= cursor {
            out.push_str(&text[cursor..m.byte_start]);
            out.push_str(&expand_template(replacement, m));
            cursor = m.byte_end;
        }
    }
    if cursor <= text.len() {
        out.push_str(&text[cursor..]);
    }
    out
}

fn expand_template(tpl: &str, m: &MatchItem) -> String {
    let bytes = tpl.as_bytes();
    let mut out = String::with_capacity(tpl.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'$' && i + 1 < bytes.len() {
            let next = bytes[i + 1];
            if next == b'$' {
                out.push('$');
                i += 2;
                continue;
            }
            if next == b'&' || next == b'0' {
                out.push_str(&m.value);
                i += 2;
                continue;
            }
            if next == b'<' || next == b'{' {
                let close = if next == b'<' { b'>' } else { b'}' };
                if let Some(rel_end) = bytes[i + 2..].iter().position(|&b| b == close) {
                    let name = &tpl[i + 2..i + 2 + rel_end];
                    if let Ok(idx) = name.parse::<usize>() {
                        if idx == 0 {
                            out.push_str(&m.value);
                        } else if let Some(g) = m.groups.iter().find(|g| g.index == idx) {
                            out.push_str(&g.value);
                        }
                    } else if let Some(g) = m.groups.iter().find(|g| g.name == name) {
                        out.push_str(&g.value);
                    }
                    i = i + 2 + rel_end + 1;
                    continue;
                }
            }
            if next.is_ascii_digit() {
                let mut end = i + 2;
                while end < bytes.len() && bytes[end].is_ascii_digit() {
                    end += 1;
                }
                if let Ok(idx) = tpl[i + 1..end].parse::<usize>()
                    && let Some(g) = m.groups.iter().find(|g| g.index == idx)
                {
                    out.push_str(&g.value);
                }
                i = end;
                continue;
            }
            if next.is_ascii_alphabetic() || next == b'_' {
                let mut end = i + 2;
                while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                    end += 1;
                }
                let name = &tpl[i + 1..end];
                if let Some(g) = m.groups.iter().find(|g| g.name == name) {
                    out.push_str(&g.value);
                }
                i = end;
                continue;
            }
        }
        let ch = tpl[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// 计算每个 UTF-8 字节位置对应的 UTF-16 码元索引。
fn build_utf16_offset_table(s: &str) -> Vec<isize> {
    let mut tbl = vec![0isize; s.len() + 1];
    let mut u16_pos = 0isize;
    for (byte_idx, ch) in s.char_indices() {
        let len = ch.len_utf8();
        for k in 0..len {
            tbl[byte_idx + k] = u16_pos;
        }
        u16_pos += ch.len_utf16() as isize;
    }
    tbl[s.len()] = u16_pos;
    tbl
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_regex_re2_and_utf16_offsets() {
        let res = test_regex(
            r"(?P<key>\w+)=(?P<val>\d+)",
            "g",
            "中文 a=123 和 b=456",
            "$key:$val",
            RegexEngine::Rust,
        )
        .unwrap();
        assert_eq!(res.match_count, 2);
        assert_eq!((res.matches[0].start, res.matches[0].end), (3, 8));
        assert_eq!(res.matches[0].groups.len(), 2);
        assert_eq!(res.matches[0].groups[0].name, "key");
        assert_eq!(res.matches[0].groups[1].value, "123");
        assert_eq!(res.replaced, "中文 a:123 和 b:456");
    }

    #[test]
    fn test_fancy_regex_lookaround_and_unicode() {
        let phone = test_regex(
            r"(?<!\d)(1[3-9]\d)(\d{4})(\d{4})(?!\d)",
            "g",
            "测试手机号：13812345678、19987654321，订单号 138123456789012 不应匹配",
            "$1****$3",
            RegexEngine::Fancy,
        )
        .unwrap();
        assert_eq!(phone.match_count, 2);
        assert!(phone.replaced.contains("138****5678"));
        assert!(phone.replaced.contains("138123456789012"));

        let cn = test_regex(
            r"[\u4e00-\u9fa5]+",
            "g",
            "CodeTools 纯 Rust 工具箱",
            "【$&】",
            RegexEngine::Fancy,
        )
        .unwrap();
        assert_eq!(cn.match_count, 2);
        assert_eq!(cn.replaced, "CodeTools 【纯】 Rust 【工具箱】");
    }
}
