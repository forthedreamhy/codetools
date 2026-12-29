package sqltool

import (
	"errors"
	"fmt"
	"regexp"
	"strings"
	"unicode"
)

// FormatResult 表示 SQL 格式化或压缩结果。
type FormatResult struct {
	Output string `json:"output"`
	Lines  int    `json:"lines"`
	Bytes  int    `json:"bytes"`
}

// MyBatisItem 表示单条还原后的 SQL 明细。
type MyBatisItem struct {
	Index            int    `json:"index"`
	SQL              string `json:"sql"`
	PlaceholderCount int    `json:"placeholderCount"`
	ParamCount       int    `json:"paramCount"`
	Matched          bool   `json:"matched"`
	Warning          string `json:"warning,omitempty"`
}

// MyBatisResult 表示 MyBatis 日志还原结果（支持多条日志）。
type MyBatisResult struct {
	Output  string        `json:"output"`
	Count   int           `json:"count"`
	Items   []MyBatisItem `json:"items"`
	Lines   int           `json:"lines"`
	Bytes   int           `json:"bytes"`
	Warning string        `json:"warning,omitempty"`
}

type tokenKind int

const (
	tokWord tokenKind = iota
	tokNumber
	tokString
	tokIdent
	tokOperator
	tokPunct
	tokCommentLine
	tokCommentBlock
	tokPlaceholder
)

type sqlToken struct {
	kind tokenKind
	raw  string
}

func resolveIndent(indent string) string {
	switch strings.ToLower(strings.TrimSpace(indent)) {
	case "4", "4spaces":
		return "    "
	case "tab", "\\t":
		return "\t"
	default:
		return "  "
	}
}

func makeFormatResult(out string) *FormatResult {
	lines := 0
	if out != "" {
		lines = strings.Count(out, "\n") + 1
	}
	return &FormatResult{
		Output: out,
		Lines:  lines,
		Bytes:  len(out),
	}
}

// tokenizeSQL 对 SQL 进行词法切分，严格保护字符串、反引号/双引号标识符及注释内容。
func tokenizeSQL(src string) []sqlToken {
	var tokens []sqlToken
	n := len(src)
	i := 0
	for i < n {
		c := src[i]
		// 跳过空白
		if c == ' ' || c == '\t' || c == '\r' || c == '\n' {
			i++
			continue
		}

		// 单行注释 --
		if c == '-' && i+1 < n && src[i+1] == '-' {
			start := i
			i += 2
			for i < n && src[i] != '\n' {
				i++
			}
			tokens = append(tokens, sqlToken{kind: tokCommentLine, raw: strings.TrimRight(src[start:i], "\r")})
			continue
		}

		// MySQL 单行注释 #（排除 #{param} MyBatis 占位符）
		if c == '#' && !(i+1 < n && src[i+1] == '{') {
			start := i
			i++
			for i < n && src[i] != '\n' {
				i++
			}
			tokens = append(tokens, sqlToken{kind: tokCommentLine, raw: strings.TrimRight(src[start:i], "\r")})
			continue
		}

		// 块注释 /* ... */
		if c == '/' && i+1 < n && src[i+1] == '*' {
			start := i
			i += 2
			for i+1 < n && !(src[i] == '*' && src[i+1] == '/') {
				i++
			}
			if i+1 < n {
				i += 2
			} else {
				i = n
			}
			tokens = append(tokens, sqlToken{kind: tokCommentBlock, raw: src[start:i]})
			continue
		}

		// 单引号字符串 '...'
		if c == '\'' {
			start := i
			i++
			for i < n {
				if src[i] == '\\' && i+1 < n {
					i += 2
					continue
				}
				if src[i] == '\'' {
					if i+1 < n && src[i+1] == '\'' {
						i += 2
						continue
					}
					i++
					break
				}
				i++
			}
			tokens = append(tokens, sqlToken{kind: tokString, raw: src[start:i]})
			continue
		}

		// 反引号标识符 `...` 或双引号标识符 "..."（标准 SQL 仅使用双写转义，避免末尾 \ 误吞引号）
		if c == '`' || c == '"' {
			quote := c
			start := i
			i++
			for i < n {
				if src[i] == quote {
					if i+1 < n && src[i+1] == quote {
						i += 2
						continue
					}
					i++
					break
				}
				i++
			}
			tokens = append(tokens, sqlToken{kind: tokIdent, raw: src[start:i]})
			continue
		}

		// MyBatis 占位符 #{...} 或 ${...}
		if (c == '#' || c == '$') && i+1 < n && src[i+1] == '{' {
			start := i
			i += 2
			for i < n && src[i] != '}' {
				i++
			}
			if i < n {
				i++
			}
			tokens = append(tokens, sqlToken{kind: tokPlaceholder, raw: src[start:i]})
			continue
		}

		// 问号占位符
		if c == '?' {
			tokens = append(tokens, sqlToken{kind: tokPlaceholder, raw: "?"})
			i++
			continue
		}

		// 括号 / 逗号 / 分号 / 点号
		if c == '(' || c == ')' || c == ',' || c == ';' || c == '.' {
			tokens = append(tokens, sqlToken{kind: tokPunct, raw: string(c)})
			i++
			continue
		}

		// 3 字符运算符
		if i+2 < n {
			three := src[i : i+3]
			if three == "->>" || three == "<=>" {
				tokens = append(tokens, sqlToken{kind: tokOperator, raw: three})
				i += 3
				continue
			}
		}

		// 2 字符运算符
		if i+1 < n {
			two := src[i : i+2]
			switch two {
			case "<>", "!=", "<=", ">=", "||", "&&", "::", "->", ":=", "<<", ">>":
				tokens = append(tokens, sqlToken{kind: tokOperator, raw: two})
				i += 2
				continue
			}
		}

		// 单字符运算符
		if strings.IndexByte("=<>+-*/%!~&|^@:", c) >= 0 {
			// 检查具名参数 :param
			if c == ':' && i+1 < n && isIdentStart(src[i+1]) {
				start := i
				i++
				for i < n && isIdentPart(src[i]) {
					i++
				}
				tokens = append(tokens, sqlToken{kind: tokPlaceholder, raw: src[start:i]})
				continue
			}
			tokens = append(tokens, sqlToken{kind: tokOperator, raw: string(c)})
			i++
			continue
		}

		// 数字字面量（区分 0x/0X 十六进制与十进制，避免 1FROM 被误切为 1F + ROM）
		if c >= '0' && c <= '9' {
			start := i
			if c == '0' && i+1 < n && (src[i+1] == 'x' || src[i+1] == 'X') {
				i += 2
				for i < n && ((src[i] >= '0' && src[i] <= '9') || (src[i] >= 'a' && src[i] <= 'f') || (src[i] >= 'A' && src[i] <= 'F')) {
					i++
				}
			} else {
				hasDot := false
				hasExp := false
				for i < n {
					ch := src[i]
					if ch >= '0' && ch <= '9' {
						i++
					} else if ch == '.' && !hasDot && !hasExp && i+1 < n && src[i+1] >= '0' && src[i+1] <= '9' {
						hasDot = true
						i++
					} else if (ch == 'e' || ch == 'E') && !hasExp {
						next := i + 1
						if next < n && (src[next] == '+' || src[next] == '-') {
							next++
						}
						if next < n && src[next] >= '0' && src[next] <= '9' {
							hasExp = true
							i = next + 1
						} else {
							break
						}
					} else {
						break
					}
				}
			}
			tokens = append(tokens, sqlToken{kind: tokNumber, raw: src[start:i]})
			continue
		}

		// 关键字或普通标识符（兼容 UTF-8 中文标识符）
		start := i
		for i < n {
			b := src[i]
			if b < 128 {
				if isIdentPart(b) {
					i++
				} else {
					break
				}
			} else {
				i++
			}
		}
		if i == start {
			tokens = append(tokens, sqlToken{kind: tokOperator, raw: src[i : i+1]})
			i++
		} else {
			tokens = append(tokens, sqlToken{kind: tokWord, raw: src[start:i]})
		}
	}
	return tokens
}

func isIdentStart(b byte) bool {
	return (b >= 'a' && b <= 'z') || (b >= 'A' && b <= 'Z') || b == '_' || b == '$'
}

func isIdentPart(b byte) bool {
	return isIdentStart(b) || (b >= '0' && b <= '9')
}

var sqlKeywords = map[string]bool{
	"SELECT": true, "FROM": true, "WHERE": true, "AND": true, "OR": true, "NOT": true,
	"IN": true, "IS": true, "NULL": true, "AS": true, "ON": true, "USING": true,
	"JOIN": true, "INNER": true, "LEFT": true, "RIGHT": true, "FULL": true, "OUTER": true, "CROSS": true, "NATURAL": true, "STRAIGHT": true,
	"GROUP": true, "BY": true, "HAVING": true, "ORDER": true, "ASC": true, "DESC": true,
	"LIMIT": true, "OFFSET": true, "FETCH": true, "FIRST": true, "NEXT": true, "ROWS": true, "ONLY": true,
	"UNION": true, "ALL": true, "DISTINCT": true, "INTERSECT": true, "EXCEPT": true,
	"INSERT": true, "INTO": true, "VALUES": true, "VALUE": true, "IGNORE": true, "REPLACE": true,
	"UPDATE": true, "SET": true, "DELETE": true, "TRUNCATE": true,
	"CREATE": true, "ALTER": true, "DROP": true, "TABLE": true, "VIEW": true, "INDEX": true, "DATABASE": true, "SCHEMA": true,
	"IF": true, "EXISTS": true, "PRIMARY": true, "KEY": true, "FOREIGN": true, "REFERENCES": true, "UNIQUE": true, "DEFAULT": true,
	"AUTO_INCREMENT": true, "COMMENT": true, "ENGINE": true, "CHARSET": true, "COLLATE": true, "ADD": true, "COLUMN": true, "MODIFY": true, "CHANGE": true,
	"CASE": true, "WHEN": true, "THEN": true, "ELSE": true, "END": true,
	"LIKE": true, "ILIKE": true, "RLIKE": true, "REGEXP": true, "BETWEEN": true,
	"TRUE": true, "FALSE": true, "WITH": true, "RECURSIVE": true, "OVER": true, "PARTITION": true, "WINDOW": true,
	"DUPLICATE": true, "RETURNING": true, "FOR": true, "LOCK": true, "SHARE": true, "MODE": true,
	"BEGIN": true, "COMMIT": true, "ROLLBACK": true, "EXPLAIN": true, "SHOW": true, "DESCRIBE": true,
	"CAST": true, "CONVERT": true, "COALESCE": true, "IFNULL": true, "NULLIF": true,
	"COUNT": true, "SUM": true, "AVG": true, "MIN": true, "MAX": true, "CONCAT": true, "GROUP_CONCAT": true,
}

func formatKeyword(raw, keywordCase string) string {
	upper := strings.ToUpper(raw)
	if !sqlKeywords[upper] {
		return raw
	}
	switch strings.ToLower(strings.TrimSpace(keywordCase)) {
	case "lower":
		return strings.ToLower(raw)
	case "preserve":
		return raw
	default:
		return upper
	}
}

// Format 美化 SQL，支持缩进风格（2/4/tab）和关键字大小写（upper/lower/preserve）。
func Format(input, indent, keywordCase string) (*FormatResult, error) {
	if strings.TrimSpace(input) == "" {
		return nil, errors.New("SQL 内容不能为空")
	}

	tokens := tokenizeSQL(input)
	if len(tokens) == 0 {
		return nil, errors.New("SQL 内容不能为空")
	}

	step := resolveIndent(indent)
	out := make([]byte, 0, len(input)+len(input)/4)

	type parenFrame struct {
		isSubquery bool
		prevClause string
		prevBetw   bool
	}

	indentLevel := 0
	parenStack := make([]parenFrame, 0, 8)
	currentClause := ""
	inBetween := false
	lineStart := true

	trimTrailingSpaces := func() {
		for len(out) > 0 && (out[len(out)-1] == ' ' || out[len(out)-1] == '\t') {
			out = out[:len(out)-1]
		}
	}

	writeStr := func(s string) {
		out = append(out, s...)
	}

	writeByte := func(b byte) {
		out = append(out, b)
	}

	writeNewline := func(level int) {
		if level < 0 {
			level = 0
		}
		trimTrailingSpaces()
		if len(out) > 0 && out[len(out)-1] != '\n' {
			writeByte('\n')
		}
		for k := 0; k < level; k++ {
			writeStr(step)
		}
		lineStart = true
	}

	writeSpaceIfNeeded := func() {
		if !lineStart && len(out) > 0 {
			last := out[len(out)-1]
			if last != ' ' && last != '\n' && last != '\t' && last != '(' && last != '.' {
				writeByte(' ')
			}
		}
	}

	peekUpper := func(idx int) string {
		if idx < 0 || idx >= len(tokens) || tokens[idx].kind != tokWord {
			return ""
		}
		return strings.ToUpper(tokens[idx].raw)
	}

	inSubqueryOnly := func() bool {
		for _, f := range parenStack {
			if !f.isSubquery {
				return false
			}
		}
		return true
	}

	for i := 0; i < len(tokens); i++ {
		tk := tokens[i]
		upper := ""
		if tk.kind == tokWord {
			upper = strings.ToUpper(tk.raw)
		}

		// 分号：语句结束
		if tk.kind == tokPunct && tk.raw == ";" {
			trimTrailingSpaces()
			writeByte(';')
			currentClause = ""
			inBetween = false
			indentLevel = 0
			parenStack = parenStack[:0]
			if i+1 < len(tokens) {
				writeStr("\n\n")
				lineStart = true
			}
			continue
		}

		// 单行注释
		if tk.kind == tokCommentLine {
			if !lineStart {
				writeByte(' ')
			}
			writeStr(tk.raw)
			writeNewline(indentLevel)
			continue
		}

		// 块注释
		if tk.kind == tokCommentBlock {
			writeSpaceIfNeeded()
			writeStr(tk.raw)
			lineStart = false
			continue
		}

		// 复合关键字识别（顶级或子查询内）
		if tk.kind == tokWord && inSubqueryOnly() {
			// 3 词复合：LEFT/RIGHT/FULL OUTER JOIN
			if (upper == "LEFT" || upper == "RIGHT" || upper == "FULL") &&
				peekUpper(i+1) == "OUTER" && peekUpper(i+2) == "JOIN" {
				if len(out) > 0 {
					writeNewline(indentLevel)
				}
				writeStr(formatKeyword(tokens[i].raw, keywordCase) + " " +
					formatKeyword(tokens[i+1].raw, keywordCase) + " " +
					formatKeyword(tokens[i+2].raw, keywordCase))
				currentClause = "JOIN"
				inBetween = false
				lineStart = false
				i += 2
				continue
			}

			// 2 词复合
			nextU := peekUpper(i + 1)
			pair := upper + " " + nextU
			switch pair {
			case "LEFT JOIN", "RIGHT JOIN", "INNER JOIN", "FULL JOIN", "CROSS JOIN", "NATURAL JOIN", "STRAIGHT JOIN":
				if len(out) > 0 {
					writeNewline(indentLevel)
				}
				writeStr(formatKeyword(tokens[i].raw, keywordCase) + " " + formatKeyword(tokens[i+1].raw, keywordCase))
				currentClause = "JOIN"
				inBetween = false
				lineStart = false
				i++
				continue
			case "GROUP BY", "ORDER BY":
				if len(out) > 0 {
					writeNewline(indentLevel)
				}
				writeStr(formatKeyword(tokens[i].raw, keywordCase) + " " + formatKeyword(tokens[i+1].raw, keywordCase))
				currentClause = pair
				inBetween = false
				lineStart = false
				i++
				continue
			case "UNION ALL":
				if len(out) > 0 {
					writeNewline(indentLevel)
				}
				writeStr(formatKeyword(tokens[i].raw, keywordCase) + " " + formatKeyword(tokens[i+1].raw, keywordCase))
				writeNewline(indentLevel)
				currentClause = ""
				inBetween = false
				i++
				continue
			case "INSERT INTO", "REPLACE INTO", "DELETE FROM":
				if len(out) > 0 && !lineStart {
					writeNewline(indentLevel)
				}
				writeStr(formatKeyword(tokens[i].raw, keywordCase) + " " + formatKeyword(tokens[i+1].raw, keywordCase))
				currentClause = pair
				inBetween = false
				lineStart = false
				i++
				continue
			}

			// 单词顶级子句
			switch upper {
			case "SELECT":
				if len(out) > 0 && !lineStart {
					writeNewline(indentLevel)
				}
				writeStr(formatKeyword(tk.raw, keywordCase))
				currentClause = "SELECT"
				inBetween = false
				if i+1 < len(tokens) && peekUpper(i+1) != "DISTINCT" && peekUpper(i+1) != "ALL" && tokens[i+1].raw != "*" {
					writeNewline(indentLevel + 1)
				} else {
					lineStart = false
				}
				continue
			case "FROM", "WHERE", "HAVING", "LIMIT", "OFFSET", "SET", "VALUES", "UPDATE", "RETURNING":
				if len(out) > 0 {
					writeNewline(indentLevel)
				}
				writeStr(formatKeyword(tk.raw, keywordCase))
				currentClause = upper
				inBetween = false
				if upper == "SET" {
					writeNewline(indentLevel + 1)
				} else {
					lineStart = false
				}
				continue
			case "JOIN":
				if len(out) > 0 {
					writeNewline(indentLevel)
				}
				writeStr(formatKeyword(tk.raw, keywordCase))
				currentClause = "JOIN"
				inBetween = false
				lineStart = false
				continue
			case "ON":
				if currentClause == "JOIN" {
					writeNewline(indentLevel + 1)
					writeStr(formatKeyword(tk.raw, keywordCase))
					currentClause = "ON"
					inBetween = false
					lineStart = false
					continue
				}
			case "UNION", "INTERSECT", "EXCEPT":
				if len(out) > 0 {
					writeNewline(indentLevel)
				}
				writeStr(formatKeyword(tk.raw, keywordCase))
				writeNewline(indentLevel)
				currentClause = ""
				inBetween = false
				continue
			case "BETWEEN":
				writeSpaceIfNeeded()
				writeStr(formatKeyword(tk.raw, keywordCase))
				inBetween = true
				lineStart = false
				continue
			case "AND", "OR":
				if upper == "AND" && inBetween {
					writeSpaceIfNeeded()
					writeStr(formatKeyword(tk.raw, keywordCase))
					inBetween = false
					lineStart = false
					continue
				}
				if currentClause == "WHERE" || currentClause == "HAVING" || currentClause == "ON" {
					writeNewline(indentLevel + 1)
					writeStr(formatKeyword(tk.raw, keywordCase))
					lineStart = false
					continue
				}
			}
		}

		// 括号处理（保存/恢复外层子句状态，避免子查询污染外层 WHERE/SELECT）
		if tk.kind == tokPunct && tk.raw == "(" {
			prevIsFunc := i > 0 && tokens[i-1].kind == tokWord && !isClauseOrOpKeyword(strings.ToUpper(tokens[i-1].raw))
			if !prevIsFunc {
				writeSpaceIfNeeded()
			}
			nextU := peekUpper(i + 1)
			isSub := nextU == "SELECT" || nextU == "WITH"
			parenStack = append(parenStack, parenFrame{
				isSubquery: isSub,
				prevClause: currentClause,
				prevBetw:   inBetween,
			})
			writeByte('(')
			if isSub {
				indentLevel++
				currentClause = ""
				inBetween = false
				writeNewline(indentLevel)
			} else {
				lineStart = false
			}
			continue
		}

		if tk.kind == tokPunct && tk.raw == ")" {
			var frame parenFrame
			if len(parenStack) > 0 {
				frame = parenStack[len(parenStack)-1]
				parenStack = parenStack[:len(parenStack)-1]
			}
			if frame.isSubquery {
				if indentLevel > 0 {
					indentLevel--
				}
				currentClause = frame.prevClause
				inBetween = frame.prevBetw
				writeNewline(indentLevel)
			}
			writeByte(')')
			lineStart = false
			continue
		}

		// 逗号
		if tk.kind == tokPunct && tk.raw == "," {
			writeByte(',')
			if inSubqueryOnly() && (currentClause == "SELECT" || currentClause == "SET") {
				writeNewline(indentLevel + 1)
			} else {
				writeByte(' ')
				lineStart = false
			}
			continue
		}

		// 点号（表名.字段名不加空格）
		if tk.kind == tokPunct && tk.raw == "." {
			writeByte('.')
			lineStart = false
			continue
		}

		// 普通 Token 输出
		if tk.kind == tokWord {
			writeSpaceIfNeeded()
			writeStr(formatKeyword(tk.raw, keywordCase))
			lineStart = false
			continue
		}

		if tk.kind == tokOperator {
			if tk.raw == "::" {
				writeStr("::")
				lineStart = false
				continue
			}
			if tk.raw == "*" && i > 0 && (tokens[i-1].raw == "(" || tokens[i-1].raw == ".") {
				writeByte('*')
				lineStart = false
				continue
			}
			writeSpaceIfNeeded()
			writeStr(tk.raw)
			lineStart = false
			continue
		}

		writeSpaceIfNeeded()
		writeStr(tk.raw)
		lineStart = false
	}

	res := strings.TrimSpace(string(out))
	return makeFormatResult(res), nil
}

func isClauseOrOpKeyword(u string) bool {
	switch u {
	case "IN", "NOT", "AND", "OR", "WHERE", "ON", "VALUES", "SET", "FROM", "SELECT", "AS", "EXISTS", "USING", "CASE", "WHEN", "THEN", "ELSE", "HAVING", "INTO":
		return true
	}
	return false
}

// Compress 将 SQL 压缩为紧凑单行；removeComments 为 true 时移除单行与块级注释。
func Compress(input string, removeComments bool) (*FormatResult, error) {
	if strings.TrimSpace(input) == "" {
		return nil, errors.New("SQL 内容不能为空")
	}

	tokens := tokenizeSQL(input)
	if len(tokens) == 0 {
		return nil, errors.New("SQL 内容不能为空")
	}

	var out strings.Builder
	var prev *sqlToken
	for i := range tokens {
		tk := tokens[i]
		if removeComments && (tk.kind == tokCommentLine || tk.kind == tokCommentBlock) {
			continue
		}
		if tk.kind == tokCommentLine {
			// 单行注释不能留在压缩单行中破坏后续 SQL，将其安全转为块注释
			body := strings.TrimSpace(strings.TrimPrefix(strings.TrimPrefix(tk.raw, "--"), "#"))
			body = strings.ReplaceAll(body, "*/", "* /")
			if out.Len() > 0 {
				out.WriteByte(' ')
			}
			out.WriteString("/* " + body + " */")
			prev = &tokens[i]
			continue
		}

		needSpace := false
		if prev != nil {
			needSpace = needsSpaceBetween(*prev, tk)
		}
		if needSpace {
			out.WriteByte(' ')
		}
		out.WriteString(tk.raw)
		prev = &tokens[i]
	}

	return makeFormatResult(strings.TrimSpace(out.String())), nil
}

func needsSpaceBetween(a, b sqlToken) bool {
	if a.raw == "(" || a.raw == "." || b.raw == ")" || b.raw == "," || b.raw == ";" || b.raw == "." {
		return false
	}
	if a.raw == "::" || b.raw == "::" {
		return false
	}
	if b.raw == "(" && a.kind == tokWord && !isClauseOrOpKeyword(strings.ToUpper(a.raw)) {
		return false
	}
	if a.raw == "," || a.raw == ";" {
		return true
	}
	return true
}

// ==================== MyBatis 日志 SQL 还原 ====================

var (
	rePreparing  = regexp.MustCompile(`(?i)(?:==>\s*)?Preparing:\s*(.*)$`)
	reParameters = regexp.MustCompile(`(?i)(?:==>\s*)?Parameters:\s*(.*)$`)
	reTotal      = regexp.MustCompile(`(?i)(?:<==\s*)?(?:Total|Updates):`)
	reTypeName   = regexp.MustCompile(`^[A-Za-z_$][A-Za-z0-9_$.]*(\[\])?$`)
)

type mybatisParam struct {
	rawVal   string
	typeName string
	isNull   bool
}

// RestoreMyBatis 从 MyBatis 控制台日志（含 Preparing 与 Parameters）还原可直接执行的完整 SQL。
func RestoreMyBatis(logText string, formatOutput bool, keywordCase, indent string) (*MyBatisResult, error) {
	if strings.TrimSpace(logText) == "" {
		return nil, errors.New("请粘贴包含 Preparing 与 Parameters 的 MyBatis 日志")
	}

	normalized := strings.ReplaceAll(logText, "\r\n", "\n")
	rawLines := strings.Split(normalized, "\n")

	type pair struct {
		sql    string
		params string
		hasP   bool
	}
	var pairs []pair
	curIdx := -1
	inParams := false

	for _, line := range rawLines {
		if m := rePreparing.FindStringSubmatch(line); m != nil {
			pairs = append(pairs, pair{sql: strings.TrimSpace(m[1])})
			curIdx = len(pairs) - 1
			inParams = false
			continue
		}
		if m := reParameters.FindStringSubmatch(line); m != nil {
			if curIdx >= 0 {
				pairs[curIdx].params = strings.TrimSpace(m[1])
				pairs[curIdx].hasP = true
				inParams = true
			}
			continue
		}
		if curIdx >= 0 {
			if reTotal.MatchString(line) || strings.Contains(line, "<==") || strings.Contains(line, "==>") {
				curIdx = -1
				inParams = false
				continue
			}
			trimmed := strings.TrimSpace(line)
			if trimmed == "" || looksLikeLogPrefix(trimmed) {
				if inParams {
					curIdx = -1
					inParams = false
				}
				continue
			}
			if inParams {
				pairs[curIdx].params += "\n" + line
			} else {
				pairs[curIdx].sql += "\n" + line
			}
		}
	}

	if len(pairs) == 0 {
		return nil, errors.New("未在日志中识别到 Preparing: 语句，请检查粘贴内容是否包含 MyBatis SQL 日志")
	}

	items := make([]MyBatisItem, 0, len(pairs))
	outParts := make([]string, 0, len(pairs))
	var globalWarnings []string

	for idx, p := range pairs {
		parsedParams := parseMyBatisParams(p.params)
		restored, placeholders, err := bindMyBatisParams(p.sql, parsedParams)
		if err != nil {
			return nil, fmt.Errorf("第 %d 条 SQL 还原失败：%w", idx+1, err)
		}

		finalSQL := strings.TrimSpace(restored)
		if formatOutput {
			if fmtRes, err := Format(finalSQL, indent, keywordCase); err == nil {
				finalSQL = fmtRes.Output
			}
		}
		if !strings.HasSuffix(finalSQL, ";") {
			if endsWithLineComment(finalSQL) {
				finalSQL += "\n;"
			} else {
				finalSQL += ";"
			}
		}

		matched := placeholders == len(parsedParams)
		warn := ""
		if !matched {
			warn = fmt.Sprintf("第 %d 条 SQL 占位符数（%d）与参数数（%d）不一致", idx+1, placeholders, len(parsedParams))
			globalWarnings = append(globalWarnings, warn)
		}

		items = append(items, MyBatisItem{
			Index:            idx + 1,
			SQL:              finalSQL,
			PlaceholderCount: placeholders,
			ParamCount:       len(parsedParams),
			Matched:          matched,
			Warning:          warn,
		})
		outParts = append(outParts, finalSQL)
	}

	combined := strings.Join(outParts, "\n\n")
	lines := 0
	if combined != "" {
		lines = strings.Count(combined, "\n") + 1
	}

	return &MyBatisResult{
		Output:  combined,
		Count:   len(items),
		Items:   items,
		Lines:   lines,
		Bytes:   len(combined),
		Warning: strings.Join(globalWarnings, "；"),
	}, nil
}

func looksLikeLogPrefix(s string) bool {
	// 典型日志时间头：2026-12-16 ... 或 10:20:30 ...
	if len(s) >= 10 && unicode.IsDigit(rune(s[0])) && unicode.IsDigit(rune(s[1])) &&
		unicode.IsDigit(rune(s[2])) && unicode.IsDigit(rune(s[3])) && s[4] == '-' {
		return true
	}
	if len(s) >= 8 && unicode.IsDigit(rune(s[0])) && unicode.IsDigit(rune(s[1])) && s[2] == ':' {
		return true
	}
	return false
}

var knownMyBatisTypes = map[string]bool{
	"string": true, "integer": true, "int": true, "long": true, "short": true, "byte": true,
	"boolean": true, "bool": true, "double": true, "float": true, "bigdecimal": true, "biginteger": true,
	"number": true, "timestamp": true, "date": true, "time": true, "localdatetime": true,
	"localdate": true, "localtime": true, "offsetdatetime": true, "zoneddatetime": true,
	"instant": true, "uuid": true, "character": true, "char": true, "byte[]": true, "bytes": true,
	"blob": true, "clob": true, "inputstream": true, "reader": true, "object": true, "enum": true,
	"pgobject": true, "jsonobject": true, "jsonarray": true,
}

func isKnownMyBatisType(typeName string) bool {
	if !reTypeName.MatchString(typeName) {
		return false
	}
	base := typeName
	if dot := strings.LastIndexByte(base, '.'); dot >= 0 {
		base = base[dot+1:]
	}
	if knownMyBatisTypes[strings.ToLower(base)] {
		return true
	}
	// Java 自定义类/枚举名惯例以大写字母开头（避免将 sum(a) 中的小写变量误判为类型名）
	return len(base) > 0 && base[0] >= 'A' && base[0] <= 'Z'
}

func endsWithLineComment(sqlStr string) bool {
	lastNL := strings.LastIndexByte(sqlStr, '\n')
	lastLine := sqlStr[lastNL+1:]
	return strings.Contains(lastLine, "--")
}

// parseMyBatisParams 按 MyBatis 参数边界稳健切分，正确处理参数值内部包含逗号、JSON、括号与前导空格的情况。
func parseMyBatisParams(paramLine string) []mybatisParam {
	s := strings.TrimSpace(paramLine)
	if s == "" {
		return nil
	}

	var params []mybatisParam
	n := len(s)
	start := 0
	firstParam := true

	for start < n {
		// 仅跳过参数逗号后的 1 个标准分隔空格（保留参数值自身的前导空格）
		if !firstParam && s[start] == ' ' {
			start++
		}
		firstParam = false
		if start >= n {
			break
		}

		// 检查独立 null 参数（兼容 null 后带空格再跟逗号）
		if strings.HasPrefix(s[start:], "null") {
			after := start + 4
			ws := after
			for ws < n && s[ws] == ' ' {
				ws++
			}
			if ws == n || s[ws] == ',' {
				params = append(params, mybatisParam{isNull: true, rawVal: "null"})
				start = ws
				if start < n && s[start] == ',' {
					start++
				}
				continue
			}
		}

		// 向后寻找 "(KnownTypeName)" 后紧跟 "," 或行尾的边界
		found := false
		for i := start; i < n; i++ {
			if s[i] == '(' {
				closeIdx := strings.IndexByte(s[i+1:], ')')
				if closeIdx < 0 {
					continue
				}
				closePos := i + 1 + closeIdx
				typeName := s[i+1 : closePos]
				if !isKnownMyBatisType(typeName) {
					continue
				}
				wsPos := closePos + 1
				for wsPos < n && s[wsPos] == ' ' {
					wsPos++
				}
				if wsPos == n || s[wsPos] == ',' {
					val := s[start:i]
					params = append(params, mybatisParam{
						rawVal:   val,
						typeName: typeName,
					})
					start = wsPos
					if start < n && s[start] == ',' {
						start++
					}
					found = true
					break
				}
			}
		}

		if !found {
			comma := strings.IndexByte(s[start:], ',')
			var chunk string
			if comma >= 0 {
				chunk = strings.TrimSpace(s[start : start+comma])
				start = start + comma + 1
			} else {
				chunk = strings.TrimSpace(s[start:])
				start = n
			}
			if strings.EqualFold(chunk, "null") {
				params = append(params, mybatisParam{isNull: true, rawVal: "null"})
			} else if chunk != "" {
				params = append(params, mybatisParam{rawVal: chunk, typeName: "String"})
			}
		}
	}

	return params
}

func formatMyBatisLiteral(p mybatisParam) string {
	if p.isNull {
		return "NULL"
	}
	baseType := p.typeName
	if dot := strings.LastIndexByte(baseType, '.'); dot >= 0 {
		baseType = baseType[dot+1:]
	}
	switch strings.ToLower(baseType) {
	case "integer", "int", "long", "short", "byte", "biginteger", "bigdecimal", "double", "float", "number", "boolean", "bool":
		return p.rawVal
	default:
		escaped := strings.ReplaceAll(p.rawVal, "'", "''")
		return "'" + escaped + "'"
	}
}

// bindMyBatisParams 跳过字符串字面量和注释中的问号，只替换真正的 SQL 参数占位符 ?。
func bindMyBatisParams(sqlStr string, params []mybatisParam) (string, int, error) {
	var out strings.Builder
	out.Grow(len(sqlStr) + len(params)*12)

	n := len(sqlStr)
	i := 0
	paramIdx := 0
	placeholders := 0

	for i < n {
		c := sqlStr[i]

		// 单引号字符串
		if c == '\'' {
			start := i
			i++
			for i < n {
				if sqlStr[i] == '\\' && i+1 < n {
					i += 2
					continue
				}
				if sqlStr[i] == '\'' {
					if i+1 < n && sqlStr[i+1] == '\'' {
						i += 2
						continue
					}
					i++
					break
				}
				i++
			}
			out.WriteString(sqlStr[start:i])
			continue
		}

		// 反引号/双引号标识符
		if c == '`' || c == '"' {
			quote := c
			start := i
			i++
			for i < n {
				if sqlStr[i] == '\\' && i+1 < n {
					i += 2
					continue
				}
				if sqlStr[i] == quote {
					if i+1 < n && sqlStr[i+1] == quote {
						i += 2
						continue
					}
					i++
					break
				}
				i++
			}
			out.WriteString(sqlStr[start:i])
			continue
		}

		// 单行注释 -- 或 MySQL #（排除 #{param}）
		if (c == '-' && i+1 < n && sqlStr[i+1] == '-') || (c == '#' && !(i+1 < n && sqlStr[i+1] == '{')) {
			start := i
			for i < n && sqlStr[i] != '\n' {
				i++
			}
			out.WriteString(sqlStr[start:i])
			continue
		}

		// 块注释 /* ... */
		if c == '/' && i+1 < n && sqlStr[i+1] == '*' {
			start := i
			i += 2
			for i+1 < n && !(sqlStr[i] == '*' && sqlStr[i+1] == '/') {
				i++
			}
			if i+1 < n {
				i += 2
			} else {
				i = n
			}
			out.WriteString(sqlStr[start:i])
			continue
		}

		if c == '?' {
			placeholders++
			if paramIdx < len(params) {
				out.WriteString(formatMyBatisLiteral(params[paramIdx]))
				paramIdx++
			} else {
				out.WriteByte('?')
			}
			i++
			continue
		}

		out.WriteByte(c)
		i++
	}

	return out.String(), placeholders, nil
}
