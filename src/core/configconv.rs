use num_bigint::BigInt;
use regex::Regex;
use saphyr_parser::{Event, Parser, ScalarStyle};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// 配置格式转换结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertResult {
    pub output: String,
    pub detected_format: String,
    pub lines: usize,
    pub bytes: usize,
}

#[derive(Debug, Clone)]
enum AstNode {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<AstNode>),
    Object(Vec<(String, AstNode)>),
}

impl AstNode {
    fn get_field(&self, key: &str) -> Option<&AstNode> {
        if let Self::Object(fields) = self {
            fields.iter().find(|(k, _)| k == key).map(|(_, v)| v)
        } else {
            None
        }
    }

    fn get_field_mut(&mut self, key: &str) -> Option<&mut AstNode> {
        if let Self::Object(fields) = self {
            fields.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v)
        } else {
            None
        }
    }

    fn set_field(&mut self, key: String, val: AstNode) {
        if let Self::Object(fields) = self {
            if let Some((_, existing)) = fields.iter_mut().find(|(k, _)| k == &key) {
                *existing = val;
            } else {
                fields.push((key, val));
            }
        }
    }
}

fn normalize_format(f: &str) -> String {
    match f.trim().to_ascii_lowercase().as_str() {
        "json" => "json".to_string(),
        "yml" | "yaml" => "yaml".to_string(),
        "properties" | "prop" | "application" | "application.properties" => {
            "properties".to_string()
        }
        "" | "auto" => "auto".to_string(),
        other => other.to_string(),
    }
}

/// 启发式识别输入内容所属配置格式：json | yaml | properties。
pub fn detect_format(input: &str) -> &'static str {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return "json";
    }
    if (trimmed.starts_with('{') || trimmed.starts_with('[')) && parse_json_to_ast(trimmed).is_ok() {
        return "json";
    }
    let mut prop_score = 0i32;
    let mut yaml_score = 0i32;
    for line in trimmed.lines() {
        let s = line.trim();
        if s.is_empty() || s.starts_with('#') || s.starts_with('!') {
            continue;
        }
        if s.starts_with("- ") || s.ends_with(':') {
            yaml_score += 2;
            continue;
        }
        let eq_idx = s.find('=');
        let colon_idx = s.find(": ");
        if let Some(eq) = eq_idx
            && eq > 0
            && colon_idx.is_none_or(|c| eq < c)
        {
            prop_score += 2;
        } else if let Some(c) = colon_idx
            && c > 0
        {
            yaml_score += 2;
        }
    }
    if prop_score > yaml_score {
        "properties"
    } else {
        "yaml"
    }
}

/// 在 JSON / YAML / Properties 之间进行任意方向互转。
pub fn convert(
    input: &str,
    from_fmt: &str,
    to_fmt: &str,
    indent: usize,
    infer_types: bool,
) -> Result<ConvertResult, String> {
    if input.trim().is_empty() {
        return Err("输入内容不能为空".to_string());
    }
    let indent = if indent == 4 { 4 } else { 2 };

    let mut src_fmt = normalize_format(from_fmt);
    if src_fmt == "auto" {
        src_fmt = detect_format(input).to_string();
    }
    let dst_fmt = normalize_format(to_fmt);

    let root = match src_fmt.as_str() {
        "json" => parse_json_to_ast(input)?,
        "yaml" => parse_yaml_to_ast(input)?,
        "properties" => parse_properties_to_ast(input, infer_types)?,
        _ => return Err(format!("不支持的源格式: {from_fmt}")),
    };

    let out = match dst_fmt.as_str() {
        "json" => render_ast_to_json(&root, indent),
        "yaml" => render_ast_to_yaml(&root, indent),
        "properties" => render_ast_to_properties(&root)?,
        _ => return Err(format!("不支持的目标格式: {to_fmt}")),
    };

    let lines = if out.is_empty() {
        0
    } else {
        out.matches('\n').count() + 1
    };
    let bytes = out.len();

    Ok(ConvertResult {
        output: out,
        detected_format: src_fmt,
        lines,
        bytes,
    })
}

// ==================== JSON -> AST -> JSON ====================

fn parse_json_to_ast(input: &str) -> Result<AstNode, String> {
    let val: Value =
        serde_json::from_str(input).map_err(|e| format!("JSON 解析失败: {e}"))?;
    Ok(json_value_to_ast(val))
}

fn json_value_to_ast(v: Value) -> AstNode {
    match v {
        Value::Null => AstNode::Null,
        Value::Bool(b) => AstNode::Bool(b),
        Value::Number(n) => AstNode::Number(n.as_str().to_string()),
        Value::String(s) => AstNode::String(s),
        Value::Array(arr) => AstNode::Array(arr.into_iter().map(json_value_to_ast).collect()),
        Value::Object(map) => AstNode::Object(
            map.into_iter()
                .map(|(k, v)| (k, json_value_to_ast(v)))
                .collect(),
        ),
    }
}

fn render_ast_to_json(root: &AstNode, indent: usize) -> String {
    let mut out = String::new();
    let step = " ".repeat(indent);
    write_ast_json(&mut out, root, "", &step);
    out
}

fn write_ast_json(out: &mut String, n: &AstNode, cur: &str, step: &str) {
    match n {
        AstNode::Null => out.push_str("null"),
        AstNode::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        AstNode::Number(raw) => out.push_str(raw),
        AstNode::String(s) => out.push_str(&serde_json::to_string(s).unwrap()),
        AstNode::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            let next = format!("{cur}{step}");
            out.push_str("[\n");
            for (i, item) in items.iter().enumerate() {
                out.push_str(&next);
                write_ast_json(out, item, &next, step);
                if i + 1 < items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(cur);
            out.push(']');
        }
        AstNode::Object(fields) => {
            if fields.is_empty() {
                out.push_str("{}");
                return;
            }
            let next = format!("{cur}{step}");
            out.push_str("{\n");
            for (i, (k, v)) in fields.iter().enumerate() {
                out.push_str(&next);
                out.push_str(&serde_json::to_string(k).unwrap());
                out.push_str(": ");
                write_ast_json(out, v, &next, step);
                if i + 1 < fields.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(cur);
            out.push('}');
        }
    }
}

// ==================== YAML -> AST -> YAML ====================

const MAX_YAML_DEPTH: usize = 64;
const MAX_YAML_NODES: usize = 100_000;

#[derive(Debug, Clone)]
enum RawYaml {
    Scalar {
        value: String,
        style: ScalarStyle,
        tag: Option<String>,
    },
    Seq(Vec<RawYaml>),
    Map(Vec<(RawYaml, RawYaml)>),
    Alias(usize),
}

struct YamlGraphBuilder {
    anchors: HashMap<usize, RawYaml>,
    raw_nodes: usize,
}

impl YamlGraphBuilder {
    fn parse(input: &str) -> Result<(RawYaml, HashMap<usize, RawYaml>), String> {
        let mut events = Vec::new();
        for ev_res in Parser::new_from_str(input) {
            let (ev, _span) = ev_res.map_err(|e| format!("YAML 解析失败: {e}"))?;
            events.push(ev);
        }

        let mut builder = Self {
            anchors: HashMap::new(),
            raw_nodes: 0,
        };
        let mut pos = 0usize;

        // 跳过 StreamStart / DocumentStart
        while pos < events.len() {
            match &events[pos] {
                Event::StreamStart | Event::Nothing => pos += 1,
                Event::DocumentStart(_) => {
                    pos += 1;
                    break;
                }
                Event::StreamEnd => return Err("YAML 内容为空".to_string()),
                _ => break,
            }
        }
        if pos >= events.len() || matches!(events[pos], Event::DocumentEnd | Event::StreamEnd) {
            return Err("YAML 内容为空".to_string());
        }

        let root = builder.read_node(&events, &mut pos, 0)?;
        Ok((root, builder.anchors))
    }

    fn read_node(
        &mut self,
        events: &[Event<'_>],
        pos: &mut usize,
        depth: usize,
    ) -> Result<RawYaml, String> {
        if depth > MAX_YAML_DEPTH {
            return Err("YAML 嵌套深度超出安全上限（64 层）".to_string());
        }
        self.raw_nodes += 1;
        if self.raw_nodes > MAX_YAML_NODES {
            return Err("YAML 节点数超出安全上限".to_string());
        }
        let ev = events
            .get(*pos)
            .ok_or_else(|| "YAML 解析失败: 意外的文件结束".to_string())?;
        *pos += 1;

        match ev {
            Event::Alias(id) => Ok(RawYaml::Alias(*id)),
            Event::Scalar(val, style, anchor_id, tag) => {
                let tag_suffix = tag.as_ref().map(|t| t.suffix.clone());
                let node = RawYaml::Scalar {
                    value: val.to_string(),
                    style: *style,
                    tag: tag_suffix,
                };
                if *anchor_id != 0 {
                    self.anchors.insert(*anchor_id, node.clone());
                }
                Ok(node)
            }
            Event::SequenceStart(anchor_id, _tag) => {
                let mut items = Vec::new();
                while *pos < events.len() {
                    if matches!(events[*pos], Event::SequenceEnd) {
                        *pos += 1;
                        break;
                    }
                    items.push(self.read_node(events, pos, depth + 1)?);
                }
                let node = RawYaml::Seq(items);
                if *anchor_id != 0 {
                    self.anchors.insert(*anchor_id, node.clone());
                }
                Ok(node)
            }
            Event::MappingStart(anchor_id, _tag) => {
                let mut pairs = Vec::new();
                while *pos < events.len() {
                    if matches!(events[*pos], Event::MappingEnd) {
                        *pos += 1;
                        break;
                    }
                    let k = self.read_node(events, pos, depth + 1)?;
                    let v = self.read_node(events, pos, depth + 1)?;
                    pairs.push((k, v));
                }
                let node = RawYaml::Map(pairs);
                if *anchor_id != 0 {
                    self.anchors.insert(*anchor_id, node.clone());
                }
                Ok(node)
            }
            _ => Ok(RawYaml::Scalar {
                value: String::new(),
                style: ScalarStyle::Plain,
                tag: Some("null".to_string()),
            }),
        }
    }
}

struct YamlWalkCtx<'a> {
    anchors: &'a HashMap<usize, RawYaml>,
    nodes: usize,
    visiting: HashSet<usize>,
}

fn parse_yaml_to_ast(input: &str) -> Result<AstNode, String> {
    let (root, anchors) = YamlGraphBuilder::parse(input)?;
    let mut ctx = YamlWalkCtx {
        anchors: &anchors,
        nodes: 0,
        visiting: HashSet::new(),
    };
    resolve_yaml_node(&root, 0, &mut ctx)
}

fn resolve_yaml_node(
    node: &RawYaml,
    depth: usize,
    ctx: &mut YamlWalkCtx<'_>,
) -> Result<AstNode, String> {
    if depth > MAX_YAML_DEPTH {
        return Err("YAML 嵌套深度超出安全上限（64 层）".to_string());
    }
    ctx.nodes += 1;
    if ctx.nodes > MAX_YAML_NODES {
        return Err("YAML 展开后节点数超出安全上限（可能存在恶意别名炸弹）".to_string());
    }

    match node {
        RawYaml::Alias(id) => {
            if ctx.visiting.contains(id) {
                return Err("YAML 存在循环别名引用".to_string());
            }
            let target = ctx
                .anchors
                .get(id)
                .ok_or_else(|| format!("YAML 引用了未定义的别名: {id}"))?;
            ctx.visiting.insert(*id);
            let res = resolve_yaml_node(target, depth + 1, ctx);
            ctx.visiting.remove(id);
            res
        }
        RawYaml::Seq(items) => {
            let mut out = Vec::with_capacity(items.len());
            for child in items {
                out.push(resolve_yaml_node(child, depth + 1, ctx)?);
            }
            Ok(AstNode::Array(out))
        }
        RawYaml::Map(pairs) => {
            let mut obj = AstNode::Object(Vec::new());
            for (k_raw, v_raw) in pairs {
                let is_merge = matches!(
                    k_raw,
                    RawYaml::Scalar {
                        value,
                        style: ScalarStyle::Plain,
                        tag,
                    } if value == "<<" && tag.as_deref() != Some("str")
                );
                let val = resolve_yaml_node(v_raw, depth + 1, ctx)?;

                // 支持 YAML merge key "<<"（兼容单个映射与映射序列 <<: [*a, *b]）
                if is_merge {
                    match &val {
                        AstNode::Object(m_fields) => {
                            for (mk, mv) in m_fields {
                                if obj.get_field(mk).is_none() {
                                    obj.set_field(mk.clone(), mv.clone());
                                }
                            }
                            continue;
                        }
                        AstNode::Array(arr)
                            if arr.iter().all(|e| matches!(e, AstNode::Object(_))) =>
                        {
                            for elem in arr {
                                if let AstNode::Object(m_fields) = elem {
                                    for (mk, mv) in m_fields {
                                        if obj.get_field(mk).is_none() {
                                            obj.set_field(mk.clone(), mv.clone());
                                        }
                                    }
                                }
                            }
                            continue;
                        }
                        _ => {}
                    }
                }

                let key = match k_raw {
                    RawYaml::Scalar { value, .. } => value.clone(),
                    other => match resolve_yaml_node(other, depth + 1, ctx)? {
                        AstNode::String(s) | AstNode::Number(s) => s,
                        AstNode::Bool(b) => b.to_string(),
                        AstNode::Null => "null".to_string(),
                        _ => String::new(),
                    },
                };
                obj.set_field(key, val);
            }
            Ok(obj)
        }
        RawYaml::Scalar { value, style, tag } => Ok(resolve_yaml_scalar(value, *style, tag.as_deref())),
    }
}

fn resolve_yaml_scalar(val: &str, style: ScalarStyle, tag: Option<&str>) -> AstNode {
    if let Some(t) = tag {
        match t {
            "str" => return AstNode::String(val.to_string()),
            "null" => return AstNode::Null,
            "bool" => return AstNode::Bool(val.eq_ignore_ascii_case("true")),
            "int" => return parse_yaml_int(val).unwrap_or_else(|| AstNode::String(val.to_string())),
            "float" => {
                return parse_yaml_float(val).unwrap_or_else(|| AstNode::String(val.to_string()));
            }
            _ => {}
        }
    }

    if style != ScalarStyle::Plain {
        return AstNode::String(val.to_string());
    }

    match val {
        "" | "~" | "null" | "Null" | "NULL" => AstNode::Null,
        "true" | "True" | "TRUE" => AstNode::Bool(true),
        "false" | "False" | "FALSE" => AstNode::Bool(false),
        _ => {
            if let Some(n) = parse_yaml_int(val) {
                return n;
            }
            if let Some(n) = parse_yaml_float(val) {
                return n;
            }
            AstNode::String(val.to_string())
        }
    }
}

fn parse_yaml_int(val: &str) -> Option<AstNode> {
    if is_valid_json_number(val) && !val.contains(['.', 'e', 'E']) {
        return Some(AstNode::Number(val.to_string()));
    }
    let cleaned = val.replace('_', "");
    if let Some(hex_s) = cleaned
        .strip_prefix("0x")
        .or_else(|| cleaned.strip_prefix("0X"))
        && let Some(bi) = BigInt::parse_bytes(hex_s.as_bytes(), 16)
    {
        return Some(AstNode::Number(bi.to_string()));
    }
    if let Some(oct_s) = cleaned
        .strip_prefix("0o")
        .or_else(|| cleaned.strip_prefix("0O"))
        && let Some(bi) = BigInt::parse_bytes(oct_s.as_bytes(), 8)
    {
        return Some(AstNode::Number(bi.to_string()));
    }
    if is_valid_json_number(&cleaned) && !cleaned.contains(['.', 'e', 'E']) {
        return Some(AstNode::Number(cleaned));
    }
    None
}

fn parse_yaml_float(val: &str) -> Option<AstNode> {
    if is_valid_json_number(val) {
        return Some(AstNode::Number(val.to_string()));
    }
    let cleaned = val.replace('_', "");
    if is_valid_json_number(&cleaned) {
        return Some(AstNode::Number(cleaned));
    }
    if let Ok(fv) = cleaned.parse::<f64>()
        && !fv.is_nan()
        && !fv.is_infinite()
    {
        return Some(AstNode::Number(fv.to_string()));
    }
    None
}

fn render_ast_to_yaml(root: &AstNode, indent: usize) -> String {
    let mut out = String::new();
    write_yaml_node(&mut out, root, 0, indent);
    out.trim_end_matches('\n').to_string()
}

fn write_yaml_node(out: &mut String, node: &AstNode, level: usize, indent: usize) {
    let pad = " ".repeat(level * indent);
    match node {
        AstNode::Null => out.push_str("null"),
        AstNode::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        AstNode::Number(raw) => out.push_str(raw),
        AstNode::String(s) => out.push_str(&format_yaml_string(s)),
        AstNode::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push('\n');
                    out.push_str(&pad);
                }
                match item {
                    AstNode::Object(fields) if !fields.is_empty() => {
                        out.push_str("- ");
                        write_yaml_map_inline_first(out, fields, level + 1, indent);
                    }
                    AstNode::Array(sub) if !sub.is_empty() => {
                        out.push_str("-\n");
                        out.push_str(&" ".repeat((level + 1) * indent));
                        write_yaml_node(out, item, level + 1, indent);
                    }
                    _ => {
                        out.push_str("- ");
                        write_yaml_node(out, item, level + 1, indent);
                    }
                }
            }
        }
        AstNode::Object(fields) => {
            if fields.is_empty() {
                out.push_str("{}");
                return;
            }
            for (i, (k, v)) in fields.iter().enumerate() {
                if i > 0 {
                    out.push('\n');
                    out.push_str(&pad);
                }
                write_yaml_kv(out, k, v, level, indent);
            }
        }
    }
}

fn write_yaml_map_inline_first(
    out: &mut String,
    fields: &[(String, AstNode)],
    level: usize,
    indent: usize,
) {
    let pad = " ".repeat(level * indent);
    for (i, (k, v)) in fields.iter().enumerate() {
        if i > 0 {
            out.push('\n');
            out.push_str(&pad);
        }
        write_yaml_kv(out, k, v, level, indent);
    }
}

fn write_yaml_kv(out: &mut String, k: &str, v: &AstNode, level: usize, indent: usize) {
    out.push_str(&format_yaml_key(k));
    out.push(':');
    match v {
        AstNode::Object(f) if !f.is_empty() => {
            out.push('\n');
            out.push_str(&" ".repeat((level + 1) * indent));
            write_yaml_node(out, v, level + 1, indent);
        }
        AstNode::Array(a) if !a.is_empty() => {
            out.push('\n');
            out.push_str(&" ".repeat((level + 1) * indent));
            write_yaml_node(out, v, level + 1, indent);
        }
        _ => {
            out.push(' ');
            write_yaml_node(out, v, level + 1, indent);
        }
    }
}

fn format_yaml_key(k: &str) -> String {
    if k.is_empty() || needs_yaml_quotes(k) {
        serde_json::to_string(k).unwrap()
    } else {
        k.to_string()
    }
}

fn format_yaml_string(s: &str) -> String {
    if s.is_empty() || needs_yaml_quotes(s) {
        serde_json::to_string(s).unwrap()
    } else {
        s.to_string()
    }
}

fn needs_yaml_quotes(s: &str) -> bool {
    if s.is_empty()
        || s.starts_with([' ', '\t', '-', '?', ':', ',', '[', ']', '{', '}', '#', '&', '*', '!', '|', '>', '\'', '"', '%', '@', '`'])
        || s.ends_with([' ', '\t', ':'])
    {
        return true;
    }
    if s.contains(['\n', '\r', '\t']) || s.contains(": ") || s.contains(" #") {
        return true;
    }
    let lower = s.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "null" | "~" | "true" | "false" | "yes" | "no" | "on" | "off" | ".nan" | ".inf" | "-.inf" | "+.inf"
    ) {
        return true;
    }
    if is_valid_json_number(s) {
        return true;
    }
    false
}

// ==================== Properties -> AST -> Properties ====================

enum PathSeg {
    Field(String),
    Index(usize),
}

static VALID_JSON_NUM_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?$").unwrap());

fn is_valid_json_number(s: &str) -> bool {
    VALID_JSON_NUM_RE.is_match(s)
}

fn parse_properties_to_ast(input: &str, infer_types: bool) -> Result<AstNode, String> {
    let logical_lines = join_properties_logical_lines(input);
    let mut root = AstNode::Object(Vec::new());
    let mut count = 0usize;

    for (line_no, line) in logical_lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('!') {
            continue;
        }
        let Some((key_raw, val_raw)) = split_property_key_value(trimmed) else {
            return Err(format!(
                "Properties 第 {} 行格式无效（缺少 '=' 或 ':'）：{}",
                line_no + 1,
                trimmed
            ));
        };
        let key = unescape_property_str(key_raw.trim());
        let val_str = unescape_property_str(val_raw.trim_start_matches([' ', '\t']));
        if key.is_empty() {
            return Err(format!("Properties 第 {} 行键名为空", line_no + 1));
        }

        let segs = parse_property_key_path(&key)
            .map_err(|e| format!("Properties 键「{key}」解析失败: {e}"))?;
        let val_node = infer_property_value(&val_str, infer_types);
        assign_path(&mut root, &segs, val_node, &key)?;
        count += 1;
    }

    if count == 0 {
        return Err("未解析到任何有效的 Properties 配置项".to_string());
    }
    Ok(root)
}

fn join_properties_logical_lines(input: &str) -> Vec<String> {
    let normalized = input.replace("\r\n", "\n");
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut continuing = false;

    for raw_line in normalized.split('\n') {
        let line = if !continuing {
            // Java .properties 规范：注释行（# 或 ! 开头）不参与末尾反斜杠续行
            let trimmed = raw_line.trim_start_matches([' ', '\t']);
            if trimmed.starts_with('#') || trimmed.starts_with('!') {
                out.push(raw_line.to_string());
                continue;
            }
            raw_line
        } else {
            raw_line.trim_start_matches([' ', '\t'])
        };

        if ends_with_odd_backslashes(line) {
            cur.push_str(&line[..line.len() - 1]);
            continuing = true;
        } else {
            cur.push_str(line);
            out.push(std::mem::take(&mut cur));
            continuing = false;
        }
    }
    if continuing {
        out.push(cur);
    }
    out
}

fn ends_with_odd_backslashes(s: &str) -> bool {
    let cnt = s.bytes().rev().take_while(|&b| b == b'\\').count();
    cnt % 2 == 1
}

fn split_property_key_value(line: &str) -> Option<(&str, &str)> {
    let bytes = line.as_bytes();
    let mut escaped = false;
    let mut in_bracket = false;
    for (i, &ch) in bytes.iter().enumerate() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == b'\\' {
            escaped = true;
            continue;
        }
        if ch == b'[' {
            in_bracket = true;
            continue;
        }
        if ch == b']' {
            in_bracket = false;
            continue;
        }
        if !in_bracket && (ch == b'=' || ch == b':') {
            return Some((&line[..i], &line[i + 1..]));
        }
    }
    None
}

fn unescape_property_str(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            i += 1;
            match chars[i] {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'f' => out.push('\u{000C}'),
                '\\' => out.push('\\'),
                'u' => {
                    if i + 4 < chars.len() {
                        let hex_str: String = chars[i + 1..=i + 4].iter().collect();
                        if let Ok(code) = u32::from_str_radix(&hex_str, 16)
                            && let Some(c) = char::from_u32(code)
                        {
                            out.push(c);
                            i += 5;
                            continue;
                        }
                    }
                    out.push_str("\\u");
                }
                other => out.push(other),
            }
        } else {
            out.push(chars[i]);
        }
        i += 1;
    }
    out
}

fn parse_property_key_path(key: &str) -> Result<Vec<PathSeg>, String> {
    let mut segs = Vec::new();
    let mut cur = String::new();
    let bytes = key.as_bytes();
    let mut i = 0usize;

    let flush_field = |segs: &mut Vec<PathSeg>, cur: &mut String| {
        if !cur.is_empty() {
            segs.push(PathSeg::Field(std::mem::take(cur)));
        }
    };

    while i < bytes.len() {
        match bytes[i] {
            b'.' => {
                flush_field(&mut segs, &mut cur);
                i += 1;
            }
            b'[' => {
                flush_field(&mut segs, &mut cur);
                let Some(rel_end) = key[i..].find(']') else {
                    return Err("未闭合的 '['".to_string());
                };
                let inner = &key[i + 1..i + rel_end];
                if let Ok(idx) = inner.parse::<usize>() {
                    segs.push(PathSeg::Index(idx));
                } else {
                    // 支持 spring.map[key.with.dot] 形式的键名
                    segs.push(PathSeg::Field(inner.to_string()));
                }
                i += rel_end + 1;
            }
            _ => {
                let ch = key[i..].chars().next().unwrap();
                cur.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    flush_field(&mut segs, &mut cur);
    if segs.is_empty() {
        return Err("空路径".to_string());
    }
    Ok(segs)
}

fn infer_property_value(val: &str, infer_types: bool) -> AstNode {
    if !infer_types {
        return AstNode::String(val.to_string());
    }
    match val {
        "true" => AstNode::Bool(true),
        "false" => AstNode::Bool(false),
        "null" => AstNode::Null,
        _ if is_valid_json_number(val) => AstNode::Number(val.to_string()),
        _ => AstNode::String(val.to_string()),
    }
}

fn assign_path(
    cur: &mut AstNode,
    segs: &[PathSeg],
    val: AstNode,
    full_key: &str,
) -> Result<(), String> {
    let is_last = segs.len() == 1;
    match &segs[0] {
        PathSeg::Field(field) => {
            if !matches!(cur, AstNode::Object(_)) {
                return Err(format!(
                    "配置路径冲突「{full_key}」：不能对非对象节点写入字段 {field:?}"
                ));
            }
            if is_last {
                cur.set_field(field.clone(), val);
                return Ok(());
            }
            let next_is_arr = matches!(segs[1], PathSeg::Index(_));
            if cur.get_field(field).is_none() {
                let empty_child = if next_is_arr {
                    AstNode::Array(Vec::new())
                } else {
                    AstNode::Object(Vec::new())
                };
                cur.set_field(field.clone(), empty_child);
            }
            let child = cur.get_field_mut(field).unwrap();
            let kind_ok = if next_is_arr {
                matches!(child, AstNode::Array(_))
            } else {
                matches!(child, AstNode::Object(_))
            };
            if !kind_ok {
                return Err(format!(
                    "配置路径冲突「{full_key}」：节点 {field:?} 既是值又是嵌套结构"
                ));
            }
            assign_path(child, &segs[1..], val, full_key)
        }
        PathSeg::Index(idx) => {
            let AstNode::Array(items) = cur else {
                return Err(format!(
                    "配置路径冲突「{full_key}」：不能对非数组节点使用下标 [{idx}]"
                ));
            };
            if *idx > 10_000 {
                return Err(format!("数组下标过大: [{idx}]"));
            }
            while items.len() <= *idx {
                items.push(AstNode::Null);
            }
            if is_last {
                items[*idx] = val;
                return Ok(());
            }
            let next_is_arr = matches!(segs[1], PathSeg::Index(_));
            if matches!(items[*idx], AstNode::Null) {
                items[*idx] = if next_is_arr {
                    AstNode::Array(Vec::new())
                } else {
                    AstNode::Object(Vec::new())
                };
            }
            let kind_ok = if next_is_arr {
                matches!(items[*idx], AstNode::Array(_))
            } else {
                matches!(items[*idx], AstNode::Object(_))
            };
            if !kind_ok {
                return Err(format!(
                    "配置路径冲突「{full_key}」：数组元素 [{idx}] 类型冲突"
                ));
            }
            assign_path(&mut items[*idx], &segs[1..], val, full_key)
        }
    }
}

fn render_ast_to_properties(root: &AstNode) -> Result<String, String> {
    if !matches!(root, AstNode::Object(_)) {
        return Err("Properties 格式要求顶层必须是键值对象（不支持顶层数组或纯标量）".to_string());
    }
    let mut lines = Vec::new();
    flatten_ast_to_properties(root, "", &mut lines);
    Ok(lines.join("\n"))
}

fn escape_prop_value(s: &str) -> String {
    let mut out = s
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t");
    if out.starts_with(' ') {
        out.insert(0, '\\');
    }
    out
}

fn format_prop_key_part(prefix: &str, key: &str) -> String {
    let k = if key.contains(['.', '=', ':', '[', ']', ' ']) {
        format!("[{key}]")
    } else {
        key.to_string()
    };
    if prefix.is_empty() {
        k
    } else if k.starts_with('[') {
        format!("{prefix}{k}")
    } else {
        format!("{prefix}.{k}")
    }
}

fn flatten_ast_to_properties(n: &AstNode, prefix: &str, out: &mut Vec<String>) {
    match n {
        AstNode::Null => {
            if !prefix.is_empty() {
                out.push(format!("{prefix}="));
            }
        }
        AstNode::Bool(b) => out.push(format!("{prefix}={}", if *b { "true" } else { "false" })),
        AstNode::Number(raw) => out.push(format!("{prefix}={raw}")),
        AstNode::String(s) => out.push(format!("{prefix}={}", escape_prop_value(s))),
        AstNode::Array(items) => {
            if items.is_empty() && !prefix.is_empty() {
                out.push(format!("{prefix}="));
                return;
            }
            for (i, item) in items.iter().enumerate() {
                let next_prefix = format!("{prefix}[{i}]");
                flatten_ast_to_properties(item, &next_prefix, out);
            }
        }
        AstNode::Object(fields) => {
            if fields.is_empty() && !prefix.is_empty() {
                out.push(format!("{prefix}="));
                return;
            }
            for (k, v) in fields {
                let next_prefix = format_prop_key_part(prefix, k);
                flatten_ast_to_properties(v, &next_prefix, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_yaml_dos_and_merge_array() {
        let bomb = r#"
a: &a [1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
b: &b [*a, *a, *a, *a, *a, *a, *a, *a, *a, *a]
c: &c [*b, *b, *b, *b, *b, *b, *b, *b, *b, *b]
d: &d [*c, *c, *c, *c, *c, *c, *c, *c, *c, *c]
e: &e [*d, *d, *d, *d, *d, *d, *d, *d, *d, *d]
f: [*e, *e, *e, *e, *e, *e, *e, *e, *e, *e]
"#;
        assert!(convert(bomb, "yaml", "json", 2, true).is_err());

        let merged = convert(
            "a: &a\n  x: 1\nb: &b\n  y: 2\nc:\n  <<: [*a, *b]\n  z: 3\n",
            "yaml",
            "json",
            2,
            true,
        )
        .unwrap();
        assert!(merged.output.contains("\"x\": 1"));
        assert!(merged.output.contains("\"y\": 2"));
    }

    #[test]
    fn test_properties_comment_backslash_and_top_level_array() {
        let props = "# Windows dir C:\\\nserver.port=8080\n";
        let res = convert(props, "properties", "json", 2, true).unwrap();
        assert!(res.output.contains("\"port\": 8080"));
        assert!(convert(r#"["a","b"]"#, "json", "properties", 2, true).is_err());
    }
}
