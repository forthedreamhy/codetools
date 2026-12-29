use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::LazyLock;

/// SQL 格式化或压缩结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormatResult {
    pub output: String,
    pub lines: usize,
    pub bytes: usize,
}

/// 单条还原后的 MyBatis SQL 明细。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MyBatisItem {
    pub index: usize,
    pub sql: String,
    pub placeholder_count: usize,
    pub param_count: usize,
    pub matched: bool,
    pub warning: String,
}

/// MyBatis 日志还原结果（支持多条日志）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MyBatisResult {
    pub output: String,
    pub count: usize,
    pub items: Vec<MyBatisItem>,
    pub lines: usize,
    pub bytes: usize,
    pub warning: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TokenKind {
    Word,
    Number,
    String,
    Ident,
    Operator,
    Punct,
    CommentLine,
    CommentBlock,
    Placeholder,
}

#[derive(Debug, Clone)]
struct SqlToken {
    kind: TokenKind,
    raw: String,
}

fn resolve_indent(indent: &str) -> &'static str {
    match indent.trim().to_ascii_lowercase().as_str() {
        "4" | "4spaces" => "    ",
        "tab" | "\\t" => "\t",
        _ => "  ",
    }
}

fn make_format_result(out: String) -> FormatResult {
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

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b'$'
}

fn is_ident_part(b: u8) -> bool {
    is_ident_start(b) || b.is_ascii_digit()
}

/// 对 SQL 进行词法切分，严格保护字符串、反引号/双引号标识符及注释内容。
fn tokenize_sql(src: &str) -> Vec<SqlToken> {
    let mut tokens = Vec::new();
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut i = 0usize;

    while i < n {
        let c = bytes[i];
        if matches!(c, b' ' | b'\t' | b'\r' | b'\n') {
            i += 1;
            continue;
        }

        // 单行注释 --
        if c == b'-' && i + 1 < n && bytes[i + 1] == b'-' {
            let start = i;
            i += 2;
            while i < n && bytes[i] != b'\n' {
                i += 1;
            }
            tokens.push(SqlToken {
                kind: TokenKind::CommentLine,
                raw: src[start..i].trim_end_matches('\r').to_string(),
            });
            continue;
        }

        // MySQL 单行注释 #（排除 #{param} MyBatis 占位符）
        if c == b'#' && !(i + 1 < n && bytes[i + 1] == b'{') {
            let start = i;
            i += 1;
            while i < n && bytes[i] != b'\n' {
                i += 1;
            }
            tokens.push(SqlToken {
                kind: TokenKind::CommentLine,
                raw: src[start..i].trim_end_matches('\r').to_string(),
            });
            continue;
        }

        // 块注释 /* ... */
        if c == b'/' && i + 1 < n && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            while i + 1 < n && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            if i + 1 < n {
                i += 2;
            } else {
                i = n;
            }
            tokens.push(SqlToken {
                kind: TokenKind::CommentBlock,
                raw: src[start..i].to_string(),
            });
            continue;
        }

        // 单引号字符串 '...'
        if c == b'\'' {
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
            tokens.push(SqlToken {
                kind: TokenKind::String,
                raw: src[start..i].to_string(),
            });
            continue;
        }

        // 反引号或双引号标识符
        if c == b'`' || c == b'"' {
            let quote = c;
            let start = i;
            i += 1;
            while i < n {
                if bytes[i] == quote {
                    if i + 1 < n && bytes[i + 1] == quote {
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                i += 1;
            }
            tokens.push(SqlToken {
                kind: TokenKind::Ident,
                raw: src[start..i].to_string(),
            });
            continue;
        }

        // MyBatis 占位符 #{...} 或 ${...}
        if (c == b'#' || c == b'$') && i + 1 < n && bytes[i + 1] == b'{' {
            let start = i;
            i += 2;
            while i < n && bytes[i] != b'}' {
                i += 1;
            }
            if i < n {
                i += 1;
            }
            tokens.push(SqlToken {
                kind: TokenKind::Placeholder,
                raw: src[start..i].to_string(),
            });
            continue;
        }

        // 问号占位符
        if c == b'?' {
            tokens.push(SqlToken {
                kind: TokenKind::Placeholder,
                raw: "?".to_string(),
            });
            i += 1;
            continue;
        }

        // 括号 / 逗号 / 分号 / 点号
        if matches!(c, b'(' | b')' | b',' | b';' | b'.') {
            tokens.push(SqlToken {
                kind: TokenKind::Punct,
                raw: (c as char).to_string(),
            });
            i += 1;
            continue;
        }

        // 3 字符运算符
        if i + 2 < n {
            let three = &src[i..i + 3];
            if three == "->>" || three == "<=>" {
                tokens.push(SqlToken {
                    kind: TokenKind::Operator,
                    raw: three.to_string(),
                });
                i += 3;
                continue;
            }
        }

        // 2 字符运算符
        if i + 1 < n {
            let two = &src[i..i + 2];
            if matches!(
                two,
                "<>" | "!=" | "<=" | ">=" | "||" | "&&" | "::" | "->" | ":=" | "<<" | ">>"
            ) {
                tokens.push(SqlToken {
                    kind: TokenKind::Operator,
                    raw: two.to_string(),
                });
                i += 2;
                continue;
            }
        }

        // 单字符运算符或具名参数 :param
        if b"=<>+-*/%!~&|^@:".contains(&c) {
            if c == b':' && i + 1 < n && is_ident_start(bytes[i + 1]) {
                let start = i;
                i += 1;
                while i < n && is_ident_part(bytes[i]) {
                    i += 1;
                }
                tokens.push(SqlToken {
                    kind: TokenKind::Placeholder,
                    raw: src[start..i].to_string(),
                });
                continue;
            }
            tokens.push(SqlToken {
                kind: TokenKind::Operator,
                raw: (c as char).to_string(),
            });
            i += 1;
            continue;
        }

        // 数字字面量（区分 0x/0X 十六进制与十进制，避免 1FROM 被误切为 1F + ROM）
        if c.is_ascii_digit() {
            let start = i;
            if c == b'0' && i + 1 < n && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
                i += 2;
                while i < n && bytes[i].is_ascii_hexdigit() {
                    i += 1;
                }
            } else {
                let mut has_dot = false;
                let mut has_exp = false;
                while i < n {
                    let ch = bytes[i];
                    if ch.is_ascii_digit() {
                        i += 1;
                    } else if ch == b'.'
                        && !has_dot
                        && !has_exp
                        && i + 1 < n
                        && bytes[i + 1].is_ascii_digit()
                    {
                        has_dot = true;
                        i += 1;
                    } else if (ch == b'e' || ch == b'E') && !has_exp {
                        let mut next = i + 1;
                        if next < n && (bytes[next] == b'+' || bytes[next] == b'-') {
                            next += 1;
                        }
                        if next < n && bytes[next].is_ascii_digit() {
                            has_exp = true;
                            i = next + 1;
                        } else {
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
            tokens.push(SqlToken {
                kind: TokenKind::Number,
                raw: src[start..i].to_string(),
            });
            continue;
        }

        // 关键字或普通标识符（兼容 UTF-8 中文标识符）
        let start = i;
        while i < n {
            let b = bytes[i];
            if b < 128 {
                if is_ident_part(b) {
                    i += 1;
                } else {
                    break;
                }
            } else {
                i += 1;
            }
        }
        if i == start {
            let ch = src[i..].chars().next().unwrap();
            tokens.push(SqlToken {
                kind: TokenKind::Operator,
                raw: ch.to_string(),
            });
            i += ch.len_utf8();
        } else {
            tokens.push(SqlToken {
                kind: TokenKind::Word,
                raw: src[start..i].to_string(),
            });
        }
    }

    tokens
}

pub(crate) static SQL_KEYWORDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    [
        "SELECT", "FROM", "WHERE", "AND", "OR", "NOT", "IN", "IS", "NULL", "AS", "ON", "USING",
        "JOIN", "INNER", "LEFT", "RIGHT", "FULL", "OUTER", "CROSS", "NATURAL", "STRAIGHT",
        "GROUP", "BY", "HAVING", "ORDER", "ASC", "DESC", "LIMIT", "OFFSET", "FETCH", "FIRST",
        "NEXT", "ROWS", "ONLY", "UNION", "ALL", "DISTINCT", "INTERSECT", "EXCEPT", "INSERT",
        "INTO", "VALUES", "VALUE", "IGNORE", "REPLACE", "UPDATE", "SET", "DELETE", "TRUNCATE",
        "CREATE", "ALTER", "DROP", "TABLE", "VIEW", "INDEX", "DATABASE", "SCHEMA", "IF", "EXISTS",
        "PRIMARY", "KEY", "FOREIGN", "REFERENCES", "UNIQUE", "DEFAULT", "AUTO_INCREMENT",
        "COMMENT", "ENGINE", "CHARSET", "COLLATE", "ADD", "COLUMN", "MODIFY", "CHANGE", "CASE",
        "WHEN", "THEN", "ELSE", "END", "LIKE", "ILIKE", "RLIKE", "REGEXP", "BETWEEN", "TRUE",
        "FALSE", "WITH", "RECURSIVE", "OVER", "PARTITION", "WINDOW", "DUPLICATE", "RETURNING",
        "FOR", "LOCK", "SHARE", "MODE", "BEGIN", "COMMIT", "ROLLBACK", "EXPLAIN", "SHOW",
        "DESCRIBE", "CAST", "CONVERT", "COALESCE", "IFNULL", "NULLIF", "COUNT", "SUM", "AVG",
        "MIN", "MAX", "CONCAT", "GROUP_CONCAT",
    ]
    .into_iter()
    .collect()
});

fn format_keyword(raw: &str, keyword_case: &str) -> String {
    let upper = raw.to_ascii_uppercase();
    if !SQL_KEYWORDS.contains(upper.as_str()) {
        return raw.to_string();
    }
    match keyword_case.trim().to_ascii_lowercase().as_str() {
        "lower" => raw.to_ascii_lowercase(),
        "preserve" => raw.to_string(),
        _ => upper,
    }
}

fn is_clause_or_op_keyword(u: &str) -> bool {
    matches!(
        u,
        "IN" | "NOT"
            | "AND"
            | "OR"
            | "WHERE"
            | "ON"
            | "VALUES"
            | "SET"
            | "FROM"
            | "SELECT"
            | "AS"
            | "EXISTS"
            | "USING"
            | "CASE"
            | "WHEN"
            | "THEN"
            | "ELSE"
            | "HAVING"
            | "INTO"
    )
}

/// 美化 SQL，支持缩进风格（2/4/tab）和关键字大小写（upper/lower/preserve）。
pub fn format(input: &str, indent: &str, keyword_case: &str) -> Result<FormatResult, String> {
    if input.trim().is_empty() {
        return Err("SQL 内容不能为空".to_string());
    }

    let tokens = tokenize_sql(input);
    if tokens.is_empty() {
        return Err("SQL 内容不能为空".to_string());
    }

    let step = resolve_indent(indent);
    let mut out = String::with_capacity(input.len() + input.len() / 4);

    struct ParenFrame {
        is_subquery: bool,
        prev_clause: String,
        prev_betw: bool,
    }

    let mut indent_level: usize = 0;
    let mut paren_stack: Vec<ParenFrame> = Vec::with_capacity(8);
    let mut current_clause = String::new();
    let mut in_between = false;
    let mut line_start = true;

    let trim_trailing_spaces = |out: &mut String| {
        while out.ends_with(' ') || out.ends_with('\t') {
            out.pop();
        }
    };

    let write_newline = |out: &mut String, line_start: &mut bool, level: usize| {
        trim_trailing_spaces(out);
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        for _ in 0..level {
            out.push_str(step);
        }
        *line_start = true;
    };

    let write_space_if_needed = |out: &mut String, line_start: bool| {
        if !line_start && let Some(last) = out.chars().next_back()
            && !matches!(last, ' ' | '\n' | '\t' | '(' | '.')
        {
            out.push(' ');
        }
    };

    let peek_upper = |idx: usize| -> String {
        if let Some(tk) = tokens.get(idx)
            && tk.kind == TokenKind::Word
        {
            return tk.raw.to_ascii_uppercase();
        }
        String::new()
    };

    let in_subquery_only = |stack: &[ParenFrame]| -> bool { stack.iter().all(|f| f.is_subquery) };

    let mut i = 0usize;
    while i < tokens.len() {
        let tk = &tokens[i];
        let upper = if tk.kind == TokenKind::Word {
            tk.raw.to_ascii_uppercase()
        } else {
            String::new()
        };

        // 分号：语句结束
        if tk.kind == TokenKind::Punct && tk.raw == ";" {
            trim_trailing_spaces(&mut out);
            out.push(';');
            current_clause.clear();
            in_between = false;
            indent_level = 0;
            paren_stack.clear();
            if i + 1 < tokens.len() {
                out.push_str("\n\n");
                line_start = true;
            }
            i += 1;
            continue;
        }

        // 单行注释
        if tk.kind == TokenKind::CommentLine {
            if !line_start {
                out.push(' ');
            }
            out.push_str(&tk.raw);
            write_newline(&mut out, &mut line_start, indent_level);
            i += 1;
            continue;
        }

        // 块注释
        if tk.kind == TokenKind::CommentBlock {
            write_space_if_needed(&mut out, line_start);
            out.push_str(&tk.raw);
            line_start = false;
            i += 1;
            continue;
        }

        // 复合关键字识别（顶级或子查询内）
        if tk.kind == TokenKind::Word && in_subquery_only(&paren_stack) {
            if matches!(upper.as_str(), "LEFT" | "RIGHT" | "FULL")
                && peek_upper(i + 1) == "OUTER"
                && peek_upper(i + 2) == "JOIN"
            {
                if !out.is_empty() {
                    write_newline(&mut out, &mut line_start, indent_level);
                }
                out.push_str(&format_keyword(&tokens[i].raw, keyword_case));
                out.push(' ');
                out.push_str(&format_keyword(&tokens[i + 1].raw, keyword_case));
                out.push(' ');
                out.push_str(&format_keyword(&tokens[i + 2].raw, keyword_case));
                current_clause = "JOIN".to_string();
                in_between = false;
                line_start = false;
                i += 3;
                continue;
            }

            let next_u = peek_upper(i + 1);
            let pair = format!("{upper} {next_u}");
            match pair.as_str() {
                "LEFT JOIN" | "RIGHT JOIN" | "INNER JOIN" | "FULL JOIN" | "CROSS JOIN"
                | "NATURAL JOIN" | "STRAIGHT JOIN" => {
                    if !out.is_empty() {
                        write_newline(&mut out, &mut line_start, indent_level);
                    }
                    out.push_str(&format_keyword(&tokens[i].raw, keyword_case));
                    out.push(' ');
                    out.push_str(&format_keyword(&tokens[i + 1].raw, keyword_case));
                    current_clause = "JOIN".to_string();
                    in_between = false;
                    line_start = false;
                    i += 2;
                    continue;
                }
                "GROUP BY" | "ORDER BY" => {
                    if !out.is_empty() {
                        write_newline(&mut out, &mut line_start, indent_level);
                    }
                    out.push_str(&format_keyword(&tokens[i].raw, keyword_case));
                    out.push(' ');
                    out.push_str(&format_keyword(&tokens[i + 1].raw, keyword_case));
                    current_clause = pair;
                    in_between = false;
                    line_start = false;
                    i += 2;
                    continue;
                }
                "UNION ALL" => {
                    if !out.is_empty() {
                        write_newline(&mut out, &mut line_start, indent_level);
                    }
                    out.push_str(&format_keyword(&tokens[i].raw, keyword_case));
                    out.push(' ');
                    out.push_str(&format_keyword(&tokens[i + 1].raw, keyword_case));
                    write_newline(&mut out, &mut line_start, indent_level);
                    current_clause.clear();
                    in_between = false;
                    i += 2;
                    continue;
                }
                "INSERT INTO" | "REPLACE INTO" | "DELETE FROM" => {
                    if !out.is_empty() && !line_start {
                        write_newline(&mut out, &mut line_start, indent_level);
                    }
                    out.push_str(&format_keyword(&tokens[i].raw, keyword_case));
                    out.push(' ');
                    out.push_str(&format_keyword(&tokens[i + 1].raw, keyword_case));
                    current_clause = pair;
                    in_between = false;
                    line_start = false;
                    i += 2;
                    continue;
                }
                _ => {}
            }

            match upper.as_str() {
                "SELECT" => {
                    if !out.is_empty() && !line_start {
                        write_newline(&mut out, &mut line_start, indent_level);
                    }
                    out.push_str(&format_keyword(&tk.raw, keyword_case));
                    current_clause = "SELECT".to_string();
                    in_between = false;
                    if i + 1 < tokens.len()
                        && peek_upper(i + 1) != "DISTINCT"
                        && peek_upper(i + 1) != "ALL"
                        && tokens[i + 1].raw != "*"
                    {
                        write_newline(&mut out, &mut line_start, indent_level + 1);
                    } else {
                        line_start = false;
                    }
                    i += 1;
                    continue;
                }
                "FROM" | "WHERE" | "HAVING" | "LIMIT" | "OFFSET" | "SET" | "VALUES" | "UPDATE"
                | "RETURNING" => {
                    if !out.is_empty() {
                        write_newline(&mut out, &mut line_start, indent_level);
                    }
                    out.push_str(&format_keyword(&tk.raw, keyword_case));
                    current_clause = upper.clone();
                    in_between = false;
                    if upper == "SET" {
                        write_newline(&mut out, &mut line_start, indent_level + 1);
                    } else {
                        line_start = false;
                    }
                    i += 1;
                    continue;
                }
                "JOIN" => {
                    if !out.is_empty() {
                        write_newline(&mut out, &mut line_start, indent_level);
                    }
                    out.push_str(&format_keyword(&tk.raw, keyword_case));
                    current_clause = "JOIN".to_string();
                    in_between = false;
                    line_start = false;
                    i += 1;
                    continue;
                }
                "ON" if current_clause == "JOIN" => {
                    write_newline(&mut out, &mut line_start, indent_level + 1);
                    out.push_str(&format_keyword(&tk.raw, keyword_case));
                    current_clause = "ON".to_string();
                    in_between = false;
                    line_start = false;
                    i += 1;
                    continue;
                }
                "UNION" | "INTERSECT" | "EXCEPT" => {
                    if !out.is_empty() {
                        write_newline(&mut out, &mut line_start, indent_level);
                    }
                    out.push_str(&format_keyword(&tk.raw, keyword_case));
                    write_newline(&mut out, &mut line_start, indent_level);
                    current_clause.clear();
                    in_between = false;
                    i += 1;
                    continue;
                }
                "BETWEEN" => {
                    write_space_if_needed(&mut out, line_start);
                    out.push_str(&format_keyword(&tk.raw, keyword_case));
                    in_between = true;
                    line_start = false;
                    i += 1;
                    continue;
                }
                "AND" | "OR" => {
                    if upper == "AND" && in_between {
                        write_space_if_needed(&mut out, line_start);
                        out.push_str(&format_keyword(&tk.raw, keyword_case));
                        in_between = false;
                        line_start = false;
                        i += 1;
                        continue;
                    }
                    if matches!(current_clause.as_str(), "WHERE" | "HAVING" | "ON") {
                        write_newline(&mut out, &mut line_start, indent_level + 1);
                        out.push_str(&format_keyword(&tk.raw, keyword_case));
                        line_start = false;
                        i += 1;
                        continue;
                    }
                }
                _ => {}
            }
        }

        // 括号处理
        if tk.kind == TokenKind::Punct && tk.raw == "(" {
            let prev_is_func = i > 0
                && tokens[i - 1].kind == TokenKind::Word
                && !is_clause_or_op_keyword(&tokens[i - 1].raw.to_ascii_uppercase());
            if !prev_is_func {
                write_space_if_needed(&mut out, line_start);
            }
            let next_u = peek_upper(i + 1);
            let is_sub = next_u == "SELECT" || next_u == "WITH";
            paren_stack.push(ParenFrame {
                is_subquery: is_sub,
                prev_clause: current_clause.clone(),
                prev_betw: in_between,
            });
            out.push('(');
            if is_sub {
                indent_level += 1;
                current_clause.clear();
                in_between = false;
                write_newline(&mut out, &mut line_start, indent_level);
            } else {
                line_start = false;
            }
            i += 1;
            continue;
        }

        if tk.kind == TokenKind::Punct && tk.raw == ")" {
            if let Some(frame) = paren_stack.pop()
                && frame.is_subquery
            {
                indent_level = indent_level.saturating_sub(1);
                current_clause = frame.prev_clause;
                in_between = frame.prev_betw;
                write_newline(&mut out, &mut line_start, indent_level);
            }
            out.push(')');
            line_start = false;
            i += 1;
            continue;
        }

        // 逗号
        if tk.kind == TokenKind::Punct && tk.raw == "," {
            out.push(',');
            if in_subquery_only(&paren_stack)
                && matches!(current_clause.as_str(), "SELECT" | "SET")
            {
                write_newline(&mut out, &mut line_start, indent_level + 1);
            } else {
                out.push(' ');
                line_start = false;
            }
            i += 1;
            continue;
        }

        // 点号
        if tk.kind == TokenKind::Punct && tk.raw == "." {
            out.push('.');
            line_start = false;
            i += 1;
            continue;
        }

        // 普通 Token
        if tk.kind == TokenKind::Word {
            write_space_if_needed(&mut out, line_start);
            out.push_str(&format_keyword(&tk.raw, keyword_case));
            line_start = false;
            i += 1;
            continue;
        }

        if tk.kind == TokenKind::Operator {
            if tk.raw == "::" {
                out.push_str("::");
                line_start = false;
                i += 1;
                continue;
            }
            if tk.raw == "*" && i > 0 && (tokens[i - 1].raw == "(" || tokens[i - 1].raw == ".") {
                out.push('*');
                line_start = false;
                i += 1;
                continue;
            }
            write_space_if_needed(&mut out, line_start);
            out.push_str(&tk.raw);
            line_start = false;
            i += 1;
            continue;
        }

        write_space_if_needed(&mut out, line_start);
        out.push_str(&tk.raw);
        line_start = false;
        i += 1;
    }

    Ok(make_format_result(out.trim().to_string()))
}

/// 将 SQL 压缩为紧凑单行；`remove_comments` 为 true 时移除单行与块级注释。
pub fn compress(input: &str, remove_comments: bool) -> Result<FormatResult, String> {
    if input.trim().is_empty() {
        return Err("SQL 内容不能为空".to_string());
    }

    let tokens = tokenize_sql(input);
    if tokens.is_empty() {
        return Err("SQL 内容不能为空".to_string());
    }

    let mut out = String::new();
    let mut prev: Option<&SqlToken> = None;

    for tk in &tokens {
        if remove_comments
            && matches!(tk.kind, TokenKind::CommentLine | TokenKind::CommentBlock)
        {
            continue;
        }
        if tk.kind == TokenKind::CommentLine {
            let body = tk
                .raw
                .strip_prefix("--")
                .or_else(|| tk.raw.strip_prefix('#'))
                .unwrap_or(&tk.raw)
                .trim()
                .replace("*/", "* /");
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str("/* ");
            out.push_str(&body);
            out.push_str(" */");
            prev = Some(tk);
            continue;
        }

        if let Some(p) = prev
            && needs_space_between(p, tk)
        {
            out.push(' ');
        }
        out.push_str(&tk.raw);
        prev = Some(tk);
    }

    Ok(make_format_result(out.trim().to_string()))
}

fn needs_space_between(a: &SqlToken, b: &SqlToken) -> bool {
    if matches!(a.raw.as_str(), "(" | ".")
        || matches!(b.raw.as_str(), ")" | "," | ";" | ".")
    {
        return false;
    }
    if a.raw == "::" || b.raw == "::" {
        return false;
    }
    if b.raw == "("
        && a.kind == TokenKind::Word
        && !is_clause_or_op_keyword(&a.raw.to_ascii_uppercase())
    {
        return false;
    }
    true
}

// ==================== MyBatis 日志 SQL 还原 ====================

static RE_PREPARING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:==>\s*)?Preparing:\s*(.*)$").unwrap());
static RE_PARAMETERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:==>\s*)?Parameters:\s*(.*)$").unwrap());
static RE_TOTAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:<==\s*)?(?:Total|Updates):").unwrap());
static RE_TYPE_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z_$][A-Za-z0-9_$.]*(\[\])?$").unwrap());

static KNOWN_MYBATIS_TYPES: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    [
        "string", "integer", "int", "long", "short", "byte", "boolean", "bool", "double", "float",
        "bigdecimal", "biginteger", "number", "timestamp", "date", "time", "localdatetime",
        "localdate", "localtime", "offsetdatetime", "zoneddatetime", "instant", "uuid",
        "character", "char", "byte[]", "bytes", "blob", "clob", "inputstream", "reader", "object",
        "enum", "pgobject", "jsonobject", "jsonarray",
    ]
    .into_iter()
    .collect()
});

#[derive(Debug, Clone)]
struct MyBatisParam {
    raw_val: String,
    type_name: String,
    is_null: bool,
}

/// 从 MyBatis 控制台日志（含 Preparing 与 Parameters）还原可直接执行的完整 SQL。
pub fn restore_mybatis(
    log_text: &str,
    format_output: bool,
    keyword_case: &str,
    indent: &str,
) -> Result<MyBatisResult, String> {
    if log_text.trim().is_empty() {
        return Err("请粘贴包含 Preparing 与 Parameters 的 MyBatis 日志".to_string());
    }

    let normalized = log_text.replace("\r\n", "\n");
    struct Pair {
        sql: String,
        params: String,
    }
    let mut pairs: Vec<Pair> = Vec::new();
    let mut cur_idx: Option<usize> = None;
    let mut in_params = false;

    for line in normalized.split('\n') {
        if let Some(caps) = RE_PREPARING.captures(line) {
            pairs.push(Pair {
                sql: caps[1].trim().to_string(),
                params: String::new(),
            });
            cur_idx = Some(pairs.len() - 1);
            in_params = false;
            continue;
        }
        if let Some(caps) = RE_PARAMETERS.captures(line) {
            if let Some(idx) = cur_idx {
                pairs[idx].params = caps[1].trim().to_string();
                in_params = true;
            }
            continue;
        }
        if let Some(idx) = cur_idx {
            if RE_TOTAL.is_match(line) || line.contains("<==") || line.contains("==>") {
                cur_idx = None;
                in_params = false;
                continue;
            }
            let trimmed = line.trim();
            if trimmed.is_empty() || looks_like_log_prefix(trimmed) {
                if in_params {
                    cur_idx = None;
                    in_params = false;
                }
                continue;
            }
            if in_params {
                pairs[idx].params.push('\n');
                pairs[idx].params.push_str(line);
            } else {
                pairs[idx].sql.push('\n');
                pairs[idx].sql.push_str(line);
            }
        }
    }

    if pairs.is_empty() {
        return Err(
            "未在日志中识别到 Preparing: 语句，请检查粘贴内容是否包含 MyBatis SQL 日志"
                .to_string(),
        );
    }

    let mut items = Vec::with_capacity(pairs.len());
    let mut out_parts = Vec::with_capacity(pairs.len());
    let mut global_warnings = Vec::new();

    for (idx, p) in pairs.iter().enumerate() {
        let parsed_params = parse_mybatis_params(&p.params);
        let (restored, placeholders) = bind_mybatis_params(&p.sql, &parsed_params);

        let mut final_sql = restored.trim().to_string();
        if format_output
            && let Ok(fmt_res) = format(&final_sql, indent, keyword_case)
        {
            final_sql = fmt_res.output;
        }
        if !final_sql.ends_with(';') {
            if ends_with_line_comment(&final_sql) {
                final_sql.push_str("\n;");
            } else {
                final_sql.push(';');
            }
        }

        let matched = placeholders == parsed_params.len();
        let warn = if !matched {
            let w = format!(
                "第 {} 条 SQL 占位符数（{}）与参数数（{}）不一致",
                idx + 1,
                placeholders,
                parsed_params.len()
            );
            global_warnings.push(w.clone());
            w
        } else {
            String::new()
        };

        out_parts.push(final_sql.clone());
        items.push(MyBatisItem {
            index: idx + 1,
            sql: final_sql,
            placeholder_count: placeholders,
            param_count: parsed_params.len(),
            matched,
            warning: warn,
        });
    }

    let combined = out_parts.join("\n\n");
    let lines = if combined.is_empty() {
        0
    } else {
        combined.matches('\n').count() + 1
    };
    let bytes = combined.len();

    Ok(MyBatisResult {
        output: combined,
        count: items.len(),
        items,
        lines,
        bytes,
        warning: global_warnings.join("；"),
    })
}

fn looks_like_log_prefix(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() >= 10
        && b[0].is_ascii_digit()
        && b[1].is_ascii_digit()
        && b[2].is_ascii_digit()
        && b[3].is_ascii_digit()
        && b[4] == b'-'
    {
        return true;
    }
    if b.len() >= 8 && b[0].is_ascii_digit() && b[1].is_ascii_digit() && b[2] == b':' {
        return true;
    }
    false
}

fn is_known_mybatis_type(type_name: &str) -> bool {
    if !RE_TYPE_NAME.is_match(type_name) {
        return false;
    }
    let base = type_name
        .rfind('.')
        .map(|pos| &type_name[pos + 1..])
        .unwrap_or(type_name);
    if KNOWN_MYBATIS_TYPES.contains(base.to_ascii_lowercase().as_str()) {
        return true;
    }
    base.as_bytes()
        .first()
        .is_some_and(|b| b.is_ascii_uppercase())
}

fn ends_with_line_comment(sql_str: &str) -> bool {
    let last_line = sql_str.rsplit('\n').next().unwrap_or(sql_str);
    last_line.contains("--")
}

fn parse_mybatis_params(param_line: &str) -> Vec<MyBatisParam> {
    let s = param_line.trim();
    if s.is_empty() {
        return Vec::new();
    }

    let mut params = Vec::new();
    let bytes = s.as_bytes();
    let n = bytes.len();
    let mut start = 0usize;
    let mut first_param = true;

    while start < n {
        if !first_param && bytes[start] == b' ' {
            start += 1;
        }
        first_param = false;
        if start >= n {
            break;
        }

        // 独立 null 参数
        if s[start..].starts_with("null") {
            let mut ws = start + 4;
            while ws < n && bytes[ws] == b' ' {
                ws += 1;
            }
            if ws == n || bytes[ws] == b',' {
                params.push(MyBatisParam {
                    raw_val: "null".to_string(),
                    type_name: String::new(),
                    is_null: true,
                });
                start = ws;
                if start < n && bytes[start] == b',' {
                    start += 1;
                }
                continue;
            }
        }

        // 寻找 "(KnownTypeName)" 后紧跟 "," 或行尾的边界
        let mut found = false;
        let mut i = start;
        while i < n {
            if bytes[i] == b'('
                && let Some(rel_close) = s[i + 1..].find(')')
            {
                let close_pos = i + 1 + rel_close;
                let type_name = &s[i + 1..close_pos];
                if is_known_mybatis_type(type_name) {
                    let mut ws_pos = close_pos + 1;
                    while ws_pos < n && bytes[ws_pos] == b' ' {
                        ws_pos += 1;
                    }
                    if ws_pos == n || bytes[ws_pos] == b',' {
                        params.push(MyBatisParam {
                            raw_val: s[start..i].to_string(),
                            type_name: type_name.to_string(),
                            is_null: false,
                        });
                        start = ws_pos;
                        if start < n && bytes[start] == b',' {
                            start += 1;
                        }
                        found = true;
                        break;
                    }
                }
            }
            i += 1;
        }

        if !found {
            let chunk = if let Some(comma) = s[start..].find(',') {
                let c = s[start..start + comma].trim();
                start = start + comma + 1;
                c
            } else {
                let c = s[start..].trim();
                start = n;
                c
            };
            if chunk.eq_ignore_ascii_case("null") {
                params.push(MyBatisParam {
                    raw_val: "null".to_string(),
                    type_name: String::new(),
                    is_null: true,
                });
            } else if !chunk.is_empty() {
                params.push(MyBatisParam {
                    raw_val: chunk.to_string(),
                    type_name: "String".to_string(),
                    is_null: false,
                });
            }
        }
    }

    params
}

fn format_mybatis_literal(p: &MyBatisParam) -> String {
    if p.is_null {
        return "NULL".to_string();
    }
    let base_type = p
        .type_name
        .rfind('.')
        .map(|pos| &p.type_name[pos + 1..])
        .unwrap_or(&p.type_name);
    match base_type.to_ascii_lowercase().as_str() {
        "integer" | "int" | "long" | "short" | "byte" | "biginteger" | "bigdecimal"
        | "double" | "float" | "number" | "boolean" | "bool" => p.raw_val.clone(),
        _ => format!("'{}'", p.raw_val.replace('\'', "''")),
    }
}

fn bind_mybatis_params(sql_str: &str, params: &[MyBatisParam]) -> (String, usize) {
    let mut out = String::with_capacity(sql_str.len() + params.len() * 12);
    let bytes = sql_str.as_bytes();
    let n = bytes.len();
    let mut i = 0usize;
    let mut param_idx = 0usize;
    let mut placeholders = 0usize;

    while i < n {
        let c = bytes[i];

        // 单引号字符串
        if c == b'\'' {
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
            out.push_str(&sql_str[start..i]);
            continue;
        }

        // 反引号 / 双引号标识符
        if c == b'`' || c == b'"' {
            let quote = c;
            let start = i;
            i += 1;
            while i < n {
                if bytes[i] == b'\\' && i + 1 < n {
                    i += 2;
                    continue;
                }
                if bytes[i] == quote {
                    if i + 1 < n && bytes[i + 1] == quote {
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push_str(&sql_str[start..i]);
            continue;
        }

        // 单行注释 -- 或 MySQL #（排除 #{param}）
        if (c == b'-' && i + 1 < n && bytes[i + 1] == b'-')
            || (c == b'#' && !(i + 1 < n && bytes[i + 1] == b'{'))
        {
            let start = i;
            while i < n && bytes[i] != b'\n' {
                i += 1;
            }
            out.push_str(&sql_str[start..i]);
            continue;
        }

        // 块注释 /* ... */
        if c == b'/' && i + 1 < n && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            while i + 1 < n && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            if i + 1 < n {
                i += 2;
            } else {
                i = n;
            }
            out.push_str(&sql_str[start..i]);
            continue;
        }

        if c == b'?' {
            placeholders += 1;
            if param_idx < params.len() {
                out.push_str(&format_mybatis_literal(&params[param_idx]));
                param_idx += 1;
            } else {
                out.push('?');
            }
            i += 1;
            continue;
        }

        let ch = sql_str[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    (out, placeholders)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sql_format_and_compress() {
        let raw = "select u.id, u.name, count(*) as cnt from sys_user u left join sys_org o on u.org_id = o.id where u.status = 1 and u.create_time between '2026-01-01' and '2026-12-31' -- keep comment\ngroup by u.id order by cnt desc limit 10;";
        let formatted = format(raw, "2", "upper").unwrap();
        assert!(formatted.output.contains("SELECT\n  u.id,"));
        assert!(formatted
            .output
            .contains("BETWEEN '2026-01-01' AND '2026-12-31'"));

        let compressed = compress(&formatted.output, true).unwrap();
        assert!(!compressed.output.contains('\n'));
        assert!(!compressed.output.contains("keep comment"));

        let edge = "select a <=> b, 1from t where id in (select id from u) and status = 1";
        let edge_fmt = format(edge, "2", "upper").unwrap();
        assert!(edge_fmt.output.contains("<=>"));
        assert!(edge_fmt.output.contains("1\nFROM t"));
        assert!(edge_fmt.output.contains("\n  AND status = 1"));
    }

    #[test]
    fn test_restore_mybatis_complex_params() {
        let log_text = r#"
2026-12-16 10:20:30.123 DEBUG [main] c.e.Mapper.selectUser - ==>  Preparing: SELECT * FROM sys_user WHERE remark != '?' AND name = ? AND payload = ? AND age >= ? AND deleted_at IS NOT ? AND tag = ?
2026-12-16 10:20:30.124 DEBUG [main] c.e.Mapper.selectUser - ==> Parameters: O'Brien(String), {"a": 1, "b": "x(y)"}(String), 18(Integer), null, foo(bar)(String)
2026-12-16 10:20:30.130 DEBUG [main] c.e.Mapper.selectUser - <==      Total: 1
"#;
        let res = restore_mybatis(log_text, false, "upper", "2").unwrap();
        assert_eq!(res.count, 1);
        assert!(res.items[0].matched);
        for sub in [
            "remark != '?'",
            "name = 'O''Brien'",
            r#"payload = '{"a": 1, "b": "x(y)"}'"#,
            "age >= 18",
            "deleted_at IS NOT NULL",
            "tag = 'foo(bar)'",
        ] {
            assert!(
                res.output.contains(sub),
                "expected output to contain {sub:?}, got:\n{}",
                res.output
            );
        }

        let log2 = "Preparing: SELECT * FROM t WHERE expr = ? # why?\nParameters: sum(a), avg(b)(String)";
        let res2 = restore_mybatis(log2, false, "upper", "2").unwrap();
        assert_eq!(res2.count, 1);
        assert!(res2.items[0].matched);
        assert!(res2.output.contains("'sum(a), avg(b)'"));
    }
}
