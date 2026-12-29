use crate::core::regextool::MatchItem;
use crate::core::sqltool::SQL_KEYWORDS;
use crate::ui::theme::Palette;
use egui::{Color32, FontId, TextFormat, text::LayoutJob};

fn fmt(color: Color32) -> TextFormat {
    TextFormat {
        font_id: FontId::monospace(13.0),
        color,
        ..Default::default()
    }
}

/// 生成带行号的 JSON 语法高亮 `LayoutJob`。
pub fn highlight_json_text(text: &str, p: &Palette, with_line_numbers: bool) -> LayoutJob {
    let mut job = LayoutJob::default();
    let total = text.lines().count().max(1);
    let width = total.to_string().len().max(2);

    for (idx, line) in text.split('\n').enumerate() {
        if idx > 0 {
            job.append("\n", 0.0, fmt(p.text_main));
        }
        if with_line_numbers {
            job.append(
                &format!("{:>width$}  ", idx + 1, width = width),
                0.0,
                fmt(p.text_dim),
            );
        }
        append_json_line(&mut job, line, p);
    }
    job
}

/// 生成单行 JSON 语法高亮 `LayoutJob`（用于 JSON 并排 Diff 表格）。
pub fn highlight_json_line(line: &str, p: &Palette) -> LayoutJob {
    let mut job = LayoutJob::default();
    append_json_line(&mut job, line, p);
    job
}

fn append_json_line(job: &mut LayoutJob, line: &str, p: &Palette) {
    let bytes = line.as_bytes();
    let n = bytes.len();
    let mut i = 0usize;

    while i < n {
        let ch = bytes[i];
        if ch == b'"' {
            let start = i;
            i += 1;
            while i < n {
                if bytes[i] == b'\\' && i + 1 < n {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            // 判断后续第一个非空白字符是否是 ':' 以区分 Key 与 String 值
            let mut k = i;
            while k < n && matches!(bytes[k], b' ' | b'\t') {
                k += 1;
            }
            let is_key = k < n && bytes[k] == b':';
            let color = if is_key { p.syn_key } else { p.syn_str };
            job.append(&line[start..i], 0.0, fmt(color));
            continue;
        }

        if ch == b'-' || ch.is_ascii_digit() {
            let start = i;
            if ch == b'-' {
                i += 1;
            }
            while i < n && (bytes[i].is_ascii_digit() || matches!(bytes[i], b'.' | b'e' | b'E' | b'+' | b'-')) {
                i += 1;
            }
            job.append(&line[start..i], 0.0, fmt(p.syn_num));
            continue;
        }

        if line[i..].starts_with("true") {
            job.append("true", 0.0, fmt(p.syn_bool));
            i += 4;
            continue;
        }
        if line[i..].starts_with("false") {
            job.append("false", 0.0, fmt(p.syn_bool));
            i += 5;
            continue;
        }
        if line[i..].starts_with("null") {
            job.append("null", 0.0, fmt(p.syn_null));
            i += 4;
            continue;
        }

        let start = i;
        let c = line[i..].chars().next().unwrap();
        i += c.len_utf8();
        job.append(&line[start..i], 0.0, fmt(p.text_muted));
    }
}

/// 生成带行号的 SQL 语法高亮 `LayoutJob`（跨行块注释安全）。
pub fn highlight_sql_text(text: &str, p: &Palette) -> LayoutJob {
    let mut job = LayoutJob::default();
    let total = text.lines().count().max(1);
    let width = total.to_string().len().max(2);
    let mut in_block_comment = false;

    for (idx, line) in text.split('\n').enumerate() {
        if idx > 0 {
            job.append("\n", 0.0, fmt(p.text_main));
        }
        job.append(
            &format!("{:>width$}  ", idx + 1, width = width),
            0.0,
            fmt(p.text_dim),
        );
        append_sql_line(&mut job, line, p, &mut in_block_comment);
    }
    job
}

fn append_sql_line(job: &mut LayoutJob, line: &str, p: &Palette, in_block_comment: &mut bool) {
    let bytes = line.as_bytes();
    let n = bytes.len();
    let mut i = 0usize;

    while i < n {
        if *in_block_comment {
            if let Some(rel) = line[i..].find("*/") {
                let end = i + rel + 2;
                job.append(&line[i..end], 0.0, fmt(p.syn_cmt));
                *in_block_comment = false;
                i = end;
            } else {
                job.append(&line[i..], 0.0, fmt(p.syn_cmt));
                break;
            }
            continue;
        }

        let ch = bytes[i];
        // 单行注释 -- 或 #（排除 #{）
        if (ch == b'-' && i + 1 < n && bytes[i + 1] == b'-')
            || (ch == b'#' && !(i + 1 < n && bytes[i + 1] == b'{'))
        {
            job.append(&line[i..], 0.0, fmt(p.syn_cmt));
            break;
        }

        // 块注释 /* ... */
        if ch == b'/' && i + 1 < n && bytes[i + 1] == b'*' {
            if let Some(rel) = line[i + 2..].find("*/") {
                let end = i + 2 + rel + 2;
                job.append(&line[i..end], 0.0, fmt(p.syn_cmt));
                i = end;
            } else {
                *in_block_comment = true;
                job.append(&line[i..], 0.0, fmt(p.syn_cmt));
                break;
            }
            continue;
        }

        // 单引号字符串
        if ch == b'\'' {
            let start = i;
            i += 1;
            while i < n {
                if bytes[i] == b'\\' && i + 1 < n {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'\'' {
                    if i + 1 < n && bytes[i + 1] == b'\'' {
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                i += 1;
            }
            job.append(&line[start..i], 0.0, fmt(p.syn_str));
            continue;
        }

        // 反引号 / 双引号标识符
        if ch == b'`' || ch == b'"' {
            let start = i;
            i += 1;
            while i < n && bytes[i] != ch {
                i += 1;
            }
            if i < n {
                i += 1;
            }
            job.append(&line[start..i], 0.0, fmt(p.syn_ident));
            continue;
        }

        // 占位符 ?, #{...}, ${...}
        if ch == b'?' || ((ch == b'#' || ch == b'$') && i + 1 < n && bytes[i + 1] == b'{') {
            let start = i;
            if ch == b'?' {
                i += 1;
            } else if let Some(rel) = line[i + 2..].find('}') {
                i = i + 2 + rel + 1;
            } else {
                i = n;
            }
            job.append(&line[start..i], 0.0, fmt(p.syn_ph));
            continue;
        }

        // 数字
        if ch.is_ascii_digit()
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_' || bytes[i - 1] == b'$'))
        {
            let start = i;
            i += 1;
            while i < n && (bytes[i].is_ascii_digit() || matches!(bytes[i], b'.' | b'e' | b'E')) {
                i += 1;
            }
            job.append(&line[start..i], 0.0, fmt(p.syn_num));
            continue;
        }

        // 关键字或标识符
        if ch.is_ascii_alphabetic() || ch == b'_' {
            let start = i;
            i += 1;
            while i < n && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'$') {
                i += 1;
            }
            let word = &line[start..i];
            if SQL_KEYWORDS.contains(word.to_ascii_uppercase().as_str()) {
                job.append(word, 0.0, fmt(p.syn_kw));
            } else {
                job.append(word, 0.0, fmt(p.text_main));
            }
            continue;
        }

        let c = line[i..].chars().next().unwrap();
        let start = i;
        i += c.len_utf8();
        job.append(&line[start..i], 0.0, fmt(p.text_main));
    }
}

/// 生成正则匹配高亮 `LayoutJob`。
pub fn highlight_regex_matches(text: &str, matches: &[MatchItem], p: &Palette) -> LayoutJob {
    let mut job = LayoutJob::default();
    let hl_a = if p.dark {
        Color32::from_rgba_unmultiplied(59, 130, 246, 110)
    } else {
        Color32::from_rgba_unmultiplied(59, 130, 246, 70)
    };
    let hl_b = if p.dark {
        Color32::from_rgba_unmultiplied(16, 185, 129, 110)
    } else {
        Color32::from_rgba_unmultiplied(16, 185, 129, 70)
    };

    let mut cursor = 0usize;
    for (idx, m) in matches.iter().enumerate() {
        if m.byte_start < cursor || m.byte_end > text.len() {
            continue;
        }
        if m.byte_start > cursor {
            job.append(&text[cursor..m.byte_start], 0.0, fmt(p.text_main));
        }
        let bg = if idx % 2 == 0 { hl_a } else { hl_b };
        let m_fmt = TextFormat {
            font_id: FontId::monospace(13.0),
            color: p.text_main,
            background: bg,
            ..Default::default()
        };
        if m.byte_start == m.byte_end {
            job.append("│", 0.0, m_fmt);
        } else {
            job.append(&text[m.byte_start..m.byte_end], 0.0, m_fmt);
        }
        cursor = m.byte_end;
    }
    if cursor < text.len() {
        job.append(&text[cursor..], 0.0, fmt(p.text_main));
    }
    job
}
