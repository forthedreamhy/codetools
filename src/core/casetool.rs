use serde::{Deserialize, Serialize};

/// 单种命名风格的转换结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaseItem {
    pub key: String,
    pub label: String,
    pub example: String,
    pub value: String,
}

/// 全部命名风格转换结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertResult {
    pub line_count: usize,
    pub items: Vec<CaseItem>,
}

/// 将输入（支持单行或多行批量）转换为 11 种常用编程命名风格。
pub fn convert(input: &str) -> Result<ConvertResult, String> {
    if input.trim().is_empty() {
        return Err("请输入需要转换的变量名或文本".to_string());
    }

    let normalized = input.replace("\r\n", "\n");
    let raw_lines: Vec<&str> = normalized.split('\n').collect();

    type StyleFn = fn(&[String]) -> String;
    let styles: &[(&str, &str, &str, StyleFn)] = &[
        ("camel", "camelCase（小驼峰）", "userOrderId", to_camel),
        ("pascal", "PascalCase（大驼峰）", "UserOrderId", to_pascal),
        ("snake", "snake_case（下划线小写）", "user_order_id", to_snake),
        (
            "screaming_snake",
            "SCREAMING_SNAKE（常量大写）",
            "USER_ORDER_ID",
            to_screaming_snake,
        ),
        ("kebab", "kebab-case（短横线小写）", "user-order-id", to_kebab),
        ("cobol", "COBOL-CASE（短横线大写）", "USER-ORDER-ID", to_cobol),
        ("dot", "dot.case（点号分隔）", "user.order.id", to_dot),
        ("path", "path/case（路径斜杠）", "user/order/id", to_path),
        ("title", "Title Case（首字母大写）", "User Order Id", to_title),
        ("lower", "lowercase（空格小写）", "user order id", to_lower_space),
        ("upper", "UPPERCASE（空格大写）", "USER ORDER ID", to_upper_space),
    ];

    let mut line_tokens: Vec<Vec<String>> = Vec::with_capacity(raw_lines.len());
    let mut non_empty_count = 0usize;
    for line in &raw_lines {
        if line.trim().is_empty() {
            line_tokens.push(Vec::new());
            continue;
        }
        let words = split_words(line);
        if !words.is_empty() {
            non_empty_count += 1;
        }
        line_tokens.push(words);
    }

    if non_empty_count == 0 {
        return Err("未识别到有效词项（不能仅包含分隔符）".to_string());
    }

    let items = styles
        .iter()
        .map(|&(key, label, example, func)| {
            let out_lines: Vec<String> = line_tokens
                .iter()
                .map(|words| {
                    if words.is_empty() {
                        String::new()
                    } else {
                        func(words)
                    }
                })
                .collect();
            CaseItem {
                key: key.to_string(),
                label: label.to_string(),
                example: example.to_string(),
                value: out_lines.join("\n"),
            }
        })
        .collect();

    Ok(ConvertResult {
        line_count: non_empty_count,
        items,
    })
}

/// 智能拆词，支持下划线、短横线、点号、斜杠、空格以及驼峰与连续大写缩写（如 XMLHttpRequest、userID）。
pub fn split_words(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.trim().chars().collect();
    if chars.is_empty() {
        return Vec::new();
    }

    let mut words = Vec::new();
    let mut cur = Vec::new();

    let flush = |words: &mut Vec<String>, cur: &mut Vec<char>| {
        if !cur.is_empty() {
            let w: String = cur.iter().collect();
            words.push(w.to_lowercase());
            cur.clear();
        }
    };

    for (i, &r) in chars.iter().enumerate() {
        if is_separator(r) {
            flush(&mut words, &mut cur);
            continue;
        }

        if let Some(&prev) = cur.last() {
            let next = if i + 1 < chars.len() && !is_separator(chars[i + 1]) {
                Some(chars[i + 1])
            } else {
                None
            };

            // 小写/数字 -> 大写：userId -> user | Id, v2Api -> v2 | Api
            if (prev.is_lowercase() || prev.is_numeric()) && r.is_uppercase() {
                flush(&mut words, &mut cur);
            } else if prev.is_uppercase()
                && r.is_uppercase()
                && next.is_some_and(|n| n.is_lowercase())
            {
                // 连续大写缩写后紧跟小写：XMLHttp -> XML | Http
                flush(&mut words, &mut cur);
            }
        }
        cur.push(r);
    }
    flush(&mut words, &mut cur);
    words
}

fn is_separator(r: char) -> bool {
    r.is_whitespace() || matches!(r, '_' | '-' | '.' | '/' | '\\' | ':' | ',' | ';' | '|')
}

fn capitalize(w: &str) -> String {
    let mut chars = w.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

fn to_camel(words: &[String]) -> String {
    let mut out = String::new();
    for (i, w) in words.iter().enumerate() {
        if i == 0 {
            out.push_str(&w.to_lowercase());
        } else {
            out.push_str(&capitalize(w));
        }
    }
    out
}

fn to_pascal(words: &[String]) -> String {
    words.iter().map(|w| capitalize(w)).collect()
}

fn to_snake(words: &[String]) -> String {
    words.join("_")
}

fn to_screaming_snake(words: &[String]) -> String {
    words.join("_").to_uppercase()
}

fn to_kebab(words: &[String]) -> String {
    words.join("-")
}

fn to_cobol(words: &[String]) -> String {
    words.join("-").to_uppercase()
}

fn to_dot(words: &[String]) -> String {
    words.join(".")
}

fn to_path(words: &[String]) -> String {
    words.join("/")
}

fn to_title(words: &[String]) -> String {
    words
        .iter()
        .map(|w| capitalize(w))
        .collect::<Vec<_>>()
        .join(" ")
}

fn to_lower_space(words: &[String]) -> String {
    words.join(" ")
}

fn to_upper_space(words: &[String]) -> String {
    words.join(" ").to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_convert_and_acronyms() {
        let res = convert("XMLHttpRequest\nuser_order_id").unwrap();
        assert_eq!(res.line_count, 2);
        let by_key: HashMap<_, _> = res
            .items
            .into_iter()
            .map(|it| (it.key, it.value))
            .collect();
        assert_eq!(by_key["snake"], "xml_http_request\nuser_order_id");
        assert_eq!(by_key["camel"], "xmlHttpRequest\nuserOrderId");
        assert_eq!(by_key["kebab"], "xml-http-request\nuser-order-id");
        assert_eq!(by_key["screaming_snake"], "XML_HTTP_REQUEST\nUSER_ORDER_ID");
    }
}
