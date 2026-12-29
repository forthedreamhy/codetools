use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeSet;

/// JSON 格式化/处理结果及统计信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormatResult {
    pub output: String,
    pub lines: usize,
    pub bytes: usize,
}

/// JSON 对比的统计信息。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffStats {
    pub added: usize,
    pub removed: usize,
    pub modified: usize,
    pub unchanged: usize,
}

/// 语义路径级别的一处差异。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffChange {
    pub path: String,
    pub kind: String, // added | removed | modified
    pub old_value: String,
    pub new_value: String,
}

/// 并排对比中的一行。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffLine {
    pub left_line_no: usize,
    pub right_line_no: usize,
    pub left_text: String,
    pub right_text: String,
    pub kind: String, // equal | added | removed | modified
}

/// 完整的 JSON 对比结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffResult {
    pub equal: bool,
    pub order_only_diff: bool,
    pub left_formatted: String,
    pub right_formatted: String,
    pub stats: DiffStats,
    pub changes: Vec<DiffChange>,
    pub lines: Vec<DiffLine>,
}

fn resolve_indent(indent: &str) -> &'static str {
    match indent.trim().to_ascii_lowercase().as_str() {
        "4" | "4spaces" => "    ",
        "tab" | "\\t" => "\t",
        _ => "  ",
    }
}

fn make_result(out: String) -> FormatResult {
    let lines = if out.is_empty() {
        0
    } else {
        out.matches('\n').count() + 1
    };
    let bytes = out.len();
    FormatResult {
        output: out,
        lines,
        bytes,
    }
}

/// 严格解析单个合法 JSON 值（保留键顺序与 64 位/任意精度原始数字）。
pub fn parse_lossless(input: &str) -> Result<Value, String> {
    if input.trim().is_empty() {
        return Err("JSON 内容不能为空".to_string());
    }
    serde_json::from_str::<Value>(input).map_err(|e| {
        format!(
            "JSON 语法错误（第 {} 行，第 {} 列）：{}",
            e.line(),
            e.column(),
            e
        )
    })
}

/// 美化 JSON，严格保留原始数字（包括 64 位雪花 ID）及原始键顺序。
pub fn format(input: &str, indent: &str) -> Result<FormatResult, String> {
    let val = parse_lossless(input)?;
    let step = resolve_indent(indent);
    let mut out = String::new();
    encode_value(&mut out, &val, "", step, false);
    Ok(make_result(out))
}

/// 压缩 JSON 为紧凑单行，严格保留原始数字与键顺序。
pub fn compress(input: &str) -> Result<FormatResult, String> {
    let val = parse_lossless(input)?;
    let mut out = String::new();
    encode_compact(&mut out, &val, false, false);
    Ok(make_result(out))
}

/// 递归按字典序排序所有 JSON 对象键名并格式化输出，同时严格保留大整数精度。
pub fn sort_keys(input: &str, indent: &str) -> Result<FormatResult, String> {
    let val = parse_lossless(input)?;
    let step = resolve_indent(indent);
    let mut out = String::new();
    encode_value(&mut out, &val, "", step, true);
    Ok(make_result(out))
}

/// 按 RFC 8259 标准将文本转义为 JSON 字符串内容（若输入是合法 JSON 则先压缩再转义）。
pub fn escape(input: &str) -> Result<FormatResult, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("输入内容不能为空".to_string());
    }
    let target = if let Ok(val) = parse_lossless(trimmed) {
        let mut compact = String::new();
        encode_compact(&mut compact, &val, false, false);
        compact
    } else {
        input.to_string()
    };
    let quoted = serde_json::to_string(&target).map_err(|e| format!("转义失败：{e}"))?;
    let inner = quoted[1..quoted.len() - 1].to_string();
    Ok(make_result(inner))
}

/// 按 RFC 8259 去除 JSON 字符串转义（支持 `\/` 与 UTF-16 代理对，兼容带/不带外层双引号），若还原后是合法 JSON 自动美化。
pub fn unescape(input: &str, indent: &str) -> Result<FormatResult, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("输入内容不能为空".to_string());
    }

    let unescaped: String = if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
        serde_json::from_str::<String>(s).map_err(|e| format!("去转义失败：{e}"))?
    } else {
        let wrapped = format!("\"{s}\"");
        if let Ok(u) = serde_json::from_str::<String>(&wrapped) {
            u
        } else {
            s.replace("\\\"", "\"")
                .replace("\\\\", "\\")
                .replace("\\n", "\n")
                .replace("\\r", "\r")
                .replace("\\t", "\t")
                .replace("\\/", "/")
        }
    };

    if let Ok(val) = parse_lossless(unescaped.trim()) {
        let step = resolve_indent(indent);
        let mut buf = String::new();
        encode_value(&mut buf, &val, "", step, false);
        return Ok(make_result(buf));
    }
    Ok(make_result(unescaped))
}

/// 对比两段 JSON，支持忽略对象 Key 顺序与忽略数组顺序，严格保留 64 位大整数精度。
pub fn diff(
    left_input: &str,
    right_input: &str,
    sort_keys: bool,
    ignore_array_order: bool,
    indent: &str,
) -> Result<DiffResult, String> {
    if left_input.trim().is_empty() {
        return Err("左侧（原始）JSON 不能为空".to_string());
    }
    if right_input.trim().is_empty() {
        return Err("右侧（目标）JSON 不能为空".to_string());
    }

    let mut left_val = parse_lossless(left_input).map_err(|e| format!("左侧 {e}"))?;
    let mut right_val = parse_lossless(right_input).map_err(|e| format!("右侧 {e}"))?;

    let step = resolve_indent(indent);
    if ignore_array_order {
        left_val = normalize_arrays(left_val);
        right_val = normalize_arrays(right_val);
    }

    let sort_for_format = sort_keys || ignore_array_order;
    let mut left_formatted = String::new();
    encode_value(&mut left_formatted, &left_val, "", step, sort_for_format);
    let mut right_formatted = String::new();
    encode_value(&mut right_formatted, &right_val, "", step, sort_for_format);

    let mut changes = Vec::new();
    collect_semantic_diff("$", &left_val, &right_val, &mut changes);

    let left_lines: Vec<&str> = left_formatted.split('\n').collect();
    let right_lines: Vec<&str> = right_formatted.split('\n').collect();
    let lines = build_side_by_side_diff(&left_lines, &right_lines);

    let mut stats = DiffStats::default();
    for c in &changes {
        match c.kind.as_str() {
            "added" => stats.added += 1,
            "removed" => stats.removed += 1,
            "modified" => stats.modified += 1,
            _ => {}
        }
    }
    for l in &lines {
        if l.kind == "equal" {
            stats.unchanged += 1;
        }
    }

    let equal = changes.is_empty() && left_formatted == right_formatted;
    let order_only_diff = changes.is_empty() && left_formatted != right_formatted;

    Ok(DiffResult {
        equal,
        order_only_diff,
        left_formatted,
        right_formatted,
        stats,
        changes,
        lines,
    })
}

fn encode_value(out: &mut String, v: &Value, cur_indent: &str, step: &str, sort_keys: bool) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(n.as_str()),
        Value::String(s) => out.push_str(&serde_json::to_string(s).unwrap()),
        Value::Array(arr) => {
            if arr.is_empty() {
                out.push_str("[]");
                return;
            }
            let next_indent = format!("{cur_indent}{step}");
            out.push_str("[\n");
            for (i, elem) in arr.iter().enumerate() {
                out.push_str(&next_indent);
                encode_value(out, elem, &next_indent, step, sort_keys);
                if i + 1 < arr.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(cur_indent);
            out.push(']');
        }
        Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return;
            }
            let next_indent = format!("{cur_indent}{step}");
            out.push_str("{\n");
            let keys: Vec<&String> = if sort_keys {
                let mut ks: Vec<&String> = map.keys().collect();
                ks.sort();
                ks
            } else {
                map.keys().collect()
            };
            for (i, k) in keys.iter().enumerate() {
                out.push_str(&next_indent);
                out.push_str(&serde_json::to_string(k).unwrap());
                out.push_str(": ");
                encode_value(out, &map[*k], &next_indent, step, sort_keys);
                if i + 1 < keys.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(cur_indent);
            out.push('}');
        }
    }
}

fn encode_compact(out: &mut String, v: &Value, sort_keys: bool, with_spaces: bool) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(n.as_str()),
        Value::String(s) => out.push_str(&serde_json::to_string(s).unwrap()),
        Value::Array(arr) => {
            out.push('[');
            for (i, elem) in arr.iter().enumerate() {
                if i > 0 {
                    out.push_str(if with_spaces { ", " } else { "," });
                }
                encode_compact(out, elem, sort_keys, with_spaces);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            let keys: Vec<&String> = if sort_keys {
                let mut ks: Vec<&String> = map.keys().collect();
                ks.sort();
                ks
            } else {
                map.keys().collect()
            };
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push_str(if with_spaces { ", " } else { "," });
                }
                out.push_str(&serde_json::to_string(k).unwrap());
                out.push_str(if with_spaces { ": " } else { ":" });
                encode_compact(out, &map[*k], sort_keys, with_spaces);
            }
            out.push('}');
        }
    }
}

fn canonical_string(v: &Value) -> String {
    let mut out = String::new();
    encode_compact(&mut out, v, true, false);
    out
}

fn normalize_arrays(v: Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut next = Map::with_capacity(map.len());
            for (k, val) in map {
                next.insert(k, normalize_arrays(val));
            }
            Value::Object(next)
        }
        Value::Array(arr) => {
            let mut keyed: Vec<(String, Value)> = arr
                .into_iter()
                .map(|elem| {
                    let nv = normalize_arrays(elem);
                    let k = canonical_string(&nv);
                    (k, nv)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Array(keyed.into_iter().map(|(_, v)| v).collect())
        }
        other => other,
    }
}

fn format_compact_value(v: &Value) -> String {
    let mut s = String::new();
    encode_compact(&mut s, v, true, true);
    let char_count = s.chars().count();
    if char_count > 200 {
        let prefix: String = s.chars().take(197).collect();
        format!("{prefix}...")
    } else {
        s
    }
}

fn join_path(base: &str, key: &str) -> String {
    if is_simple_identifier(key) {
        format!("{base}.{key}")
    } else {
        let quoted = serde_json::to_string(key).unwrap_or_else(|_| format!("{key:?}"));
        format!("{base}[{quoted}]")
    }
}

fn is_simple_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_' || first == '$') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn collect_semantic_diff(path: &str, left: &Value, right: &Value, out: &mut Vec<DiffChange>) {
    if let (Value::Object(lm), Value::Object(rm)) = (left, right) {
        let mut keys = BTreeSet::new();
        for k in lm.keys() {
            keys.insert(k.as_str());
        }
        for k in rm.keys() {
            keys.insert(k.as_str());
        }
        for k in keys {
            let p = join_path(path, k);
            match (lm.get(k), rm.get(k)) {
                (Some(lv), None) => out.push(DiffChange {
                    path: p,
                    kind: "removed".to_string(),
                    old_value: format_compact_value(lv),
                    new_value: String::new(),
                }),
                (None, Some(rv)) => out.push(DiffChange {
                    path: p,
                    kind: "added".to_string(),
                    old_value: String::new(),
                    new_value: format_compact_value(rv),
                }),
                (Some(lv), Some(rv)) => collect_semantic_diff(&p, lv, rv, out),
                (None, None) => {}
            }
        }
        return;
    }

    if let (Value::Array(la), Value::Array(ra)) = (left, right) {
        let max_len = la.len().max(ra.len());
        for i in 0..max_len {
            let p = format!("{path}[{i}]");
            if i >= la.len() {
                out.push(DiffChange {
                    path: p,
                    kind: "added".to_string(),
                    old_value: String::new(),
                    new_value: format_compact_value(&ra[i]),
                });
            } else if i >= ra.len() {
                out.push(DiffChange {
                    path: p,
                    kind: "removed".to_string(),
                    old_value: format_compact_value(&la[i]),
                    new_value: String::new(),
                });
            } else {
                collect_semantic_diff(&p, &la[i], &ra[i], out);
            }
        }
        return;
    }

    if !scalar_equal(left, right) {
        out.push(DiffChange {
            path: path.to_string(),
            kind: "modified".to_string(),
            old_value: format_compact_value(left),
            new_value: format_compact_value(right),
        });
    }
}

fn scalar_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Number(x), Value::Number(y)) => x.as_str() == y.as_str(),
        _ => false,
    }
}

#[derive(Clone)]
struct RawOp {
    kind: &'static str, // equal | removed | added
    text: String,
}

fn build_side_by_side_diff(left: &[&str], right: &[&str]) -> Vec<DiffLine> {
    let mut prefix = 0usize;
    while prefix < left.len() && prefix < right.len() && left[prefix] == right[prefix] {
        prefix += 1;
    }

    let mut suffix = 0usize;
    while suffix < left.len() - prefix
        && suffix < right.len() - prefix
        && left[left.len() - 1 - suffix] == right[right.len() - 1 - suffix]
    {
        suffix += 1;
    }

    let mid_left = &left[prefix..left.len() - suffix];
    let mid_right = &right[prefix..right.len() - suffix];

    let mut ops = Vec::with_capacity(left.len() + right.len());
    for &line in &left[..prefix] {
        ops.push(RawOp {
            kind: "equal",
            text: line.to_string(),
        });
    }

    if mid_left.len().saturating_mul(mid_right.len()) <= 4_000_000 {
        ops.extend(lcs_diff(mid_left, mid_right));
    } else {
        ops.extend(fallback_line_diff(mid_left, mid_right));
    }

    for &line in &left[left.len() - suffix..] {
        ops.push(RawOp {
            kind: "equal",
            text: line.to_string(),
        });
    }

    align_ops_to_side_by_side(&ops)
}

fn lcs_diff(a: &[&str], b: &[&str]) -> Vec<RawOp> {
    let (n, m) = (a.len(), b.len());
    if n == 0 {
        return b
            .iter()
            .map(|&s| RawOp {
                kind: "added",
                text: s.to_string(),
            })
            .collect();
    }
    if m == 0 {
        return a
            .iter()
            .map(|&s| RawOp {
                kind: "removed",
                text: s.to_string(),
            })
            .collect();
    }

    let cols = m + 1;
    let mut dp = vec![0u32; (n + 1) * cols];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i * cols + j] = if a[i] == b[j] {
                dp[(i + 1) * cols + (j + 1)] + 1
            } else {
                dp[(i + 1) * cols + j].max(dp[i * cols + (j + 1)])
            };
        }
    }

    let mut ops = Vec::with_capacity(n + m);
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if a[i] == b[j] {
            ops.push(RawOp {
                kind: "equal",
                text: a[i].to_string(),
            });
            i += 1;
            j += 1;
        } else if dp[(i + 1) * cols + j] >= dp[i * cols + (j + 1)] {
            ops.push(RawOp {
                kind: "removed",
                text: a[i].to_string(),
            });
            i += 1;
        } else {
            ops.push(RawOp {
                kind: "added",
                text: b[j].to_string(),
            });
            j += 1;
        }
    }
    while i < n {
        ops.push(RawOp {
            kind: "removed",
            text: a[i].to_string(),
        });
        i += 1;
    }
    while j < m {
        ops.push(RawOp {
            kind: "added",
            text: b[j].to_string(),
        });
        j += 1;
    }
    ops
}

fn fallback_line_diff(a: &[&str], b: &[&str]) -> Vec<RawOp> {
    let max_len = a.len().max(b.len());
    let mut ops = Vec::with_capacity(a.len() + b.len());
    for i in 0..max_len {
        if i < a.len() && i < b.len() && a[i] == b[i] {
            ops.push(RawOp {
                kind: "equal",
                text: a[i].to_string(),
            });
        } else {
            if i < a.len() {
                ops.push(RawOp {
                    kind: "removed",
                    text: a[i].to_string(),
                });
            }
            if i < b.len() {
                ops.push(RawOp {
                    kind: "added",
                    text: b[i].to_string(),
                });
            }
        }
    }
    ops
}

fn align_ops_to_side_by_side(ops: &[RawOp]) -> Vec<DiffLine> {
    let mut lines = Vec::with_capacity(ops.len());
    let (mut left_no, mut right_no) = (1usize, 1usize);
    let mut i = 0usize;
    while i < ops.len() {
        if ops[i].kind == "equal" {
            lines.push(DiffLine {
                left_line_no: left_no,
                right_line_no: right_no,
                left_text: ops[i].text.clone(),
                right_text: ops[i].text.clone(),
                kind: "equal".to_string(),
            });
            left_no += 1;
            right_no += 1;
            i += 1;
            continue;
        }

        let mut removed = Vec::new();
        let mut added = Vec::new();
        while i < ops.len() && ops[i].kind != "equal" {
            if ops[i].kind == "removed" {
                removed.push(ops[i].text.as_str());
            } else {
                added.push(ops[i].text.as_str());
            }
            i += 1;
        }

        let pairs = removed.len().max(added.len());
        for k in 0..pairs {
            let l = removed.get(k).copied();
            let r = added.get(k).copied();
            match (l, r) {
                (Some(lt), Some(rt)) => {
                    lines.push(DiffLine {
                        left_line_no: left_no,
                        right_line_no: right_no,
                        left_text: lt.to_string(),
                        right_text: rt.to_string(),
                        kind: "modified".to_string(),
                    });
                    left_no += 1;
                    right_no += 1;
                }
                (Some(lt), None) => {
                    lines.push(DiffLine {
                        left_line_no: left_no,
                        right_line_no: 0,
                        left_text: lt.to_string(),
                        right_text: String::new(),
                        kind: "removed".to_string(),
                    });
                    left_no += 1;
                }
                (None, Some(rt)) => {
                    lines.push(DiffLine {
                        left_line_no: 0,
                        right_line_no: right_no,
                        left_text: String::new(),
                        right_text: rt.to_string(),
                        kind: "added".to_string(),
                    });
                    right_no += 1;
                }
                (None, None) => {}
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diff_semantic_and_lossless_int64() {
        let left = r#"{"b": 2, "id": 1868482910384729184, "tags": ["b", "a"], "onlyLeft": true}"#;
        let right = r#"{"id": 1868482910384729185, "b": 2, "tags": ["a", "b"], "onlyRight": "hi"}"#;

        let res = diff(left, right, true, false, "2").unwrap();
        assert!(!res.equal);
        assert!(res.left_formatted.contains("1868482910384729184"));
        assert!(res.right_formatted.contains("1868482910384729185"));
        assert_eq!(res.stats.added, 1);
        assert_eq!(res.stats.removed, 1);
        assert!(res.stats.modified >= 1);

        // 忽略数组顺序 + 相同值应当相等
        let eq_res = diff(r#"{"a":1,"arr":[2,1]}"#, r#"{"arr":[1,2],"a":1}"#, true, true, "2").unwrap();
        assert!(eq_res.equal);
        assert!(eq_res.changes.is_empty());

        // 仅键序不同时标注 order_only_diff
        let ord_res = diff(r#"{"a":1,"b":2}"#, r#"{"b":2,"a":1}"#, false, false, "2").unwrap();
        assert!(ord_res.order_only_diff);
        assert!(ord_res.changes.is_empty());

        // 中文超长差异截断不产生无效 UTF-8
        let long_cn = "中".repeat(260);
        let cn_res = diff(r#"{"s":"a"}"#, &format!(r#"{{"s":"{long_cn}"}}"#), true, false, "2").unwrap();
        assert_eq!(cn_res.changes.len(), 1);
        assert!(!cn_res.changes[0].new_value.contains('\u{FFFD}'));
    }

    #[test]
    fn test_escape_unescape_rfc8259() {
        let u1 = unescape(r#""https:\/\/example.com""#, "2").unwrap();
        assert_eq!(u1.output, "https://example.com");

        let u2 = unescape(r#""\uD83D\uDE00""#, "2").unwrap();
        assert_eq!(u2.output, "😀");

        let esc = escape("a\x00b").unwrap();
        assert!(esc.output.contains(r"\u0000"));
    }
}
