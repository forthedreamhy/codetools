package casetool

import (
	"errors"
	"strings"
	"unicode"
)

// CaseItem 表示一种命名风格的转换结果。
type CaseItem struct {
	Key     string `json:"key"`
	Label   string `json:"label"`
	Example string `json:"example"`
	Value   string `json:"value"`
}

// ConvertResult 表示全部命名风格转换结果。
type ConvertResult struct {
	LineCount int        `json:"lineCount"`
	Items     []CaseItem `json:"items"`
}

// Convert 将输入（支持单行或多行批量）转换为 11 种常用编程命名风格。
func Convert(input string) (*ConvertResult, error) {
	trimmed := strings.TrimSpace(input)
	if trimmed == "" {
		return nil, errors.New("请输入需要转换的变量名或文本")
	}

	normalized := strings.ReplaceAll(input, "\r\n", "\n")
	rawLines := strings.Split(normalized, "\n")

	type styleDef struct {
		key     string
		label   string
		example string
		fn      func([]string) string
	}

	styles := []styleDef{
		{key: "camel", label: "camelCase（小驼峰）", example: "userOrderId", fn: toCamel},
		{key: "pascal", label: "PascalCase（大驼峰）", example: "UserOrderId", fn: toPascal},
		{key: "snake", label: "snake_case（下划线小写）", example: "user_order_id", fn: toSnake},
		{key: "screaming_snake", label: "SCREAMING_SNAKE（常量大写）", example: "USER_ORDER_ID", fn: toScreamingSnake},
		{key: "kebab", label: "kebab-case（短横线小写）", example: "user-order-id", fn: toKebab},
		{key: "cobol", label: "COBOL-CASE（短横线大写）", example: "USER-ORDER-ID", fn: toCobol},
		{key: "dot", label: "dot.case（点号分隔）", example: "user.order.id", fn: toDot},
		{key: "path", label: "path/case（路径斜杠）", example: "user/order/id", fn: toPath},
		{key: "title", label: "Title Case（首字母大写）", example: "User Order Id", fn: toTitle},
		{key: "lower", label: "lowercase（空格小写）", example: "user order id", fn: toLowerSpace},
		{key: "upper", label: "UPPERCASE（空格大写）", example: "USER ORDER ID", fn: toUpperSpace},
	}

	// 预先对每一行做智能分词
	lineTokens := make([][]string, len(rawLines))
	nonEmptyCount := 0
	for i, line := range rawLines {
		if strings.TrimSpace(line) == "" {
			lineTokens[i] = nil
			continue
		}
		words := SplitWords(line)
		lineTokens[i] = words
		if len(words) > 0 {
			nonEmptyCount++
		}
	}
	if nonEmptyCount == 0 {
		return nil, errors.New("未识别到有效词项（不能仅包含分隔符）")
	}

	items := make([]CaseItem, 0, len(styles))
	for _, st := range styles {
		outLines := make([]string, len(rawLines))
		for i, words := range lineTokens {
			if len(words) == 0 {
				outLines[i] = ""
			} else {
				outLines[i] = st.fn(words)
			}
		}
		items = append(items, CaseItem{
			Key:     st.key,
			Label:   st.label,
			Example: st.example,
			Value:   strings.Join(outLines, "\n"),
		})
	}

	return &ConvertResult{
		LineCount: nonEmptyCount,
		Items:     items,
	}, nil
}

// SplitWords 智能拆词，支持下划线、短横线、点号、斜杠、空格以及驼峰与连续大写缩写（如 XMLHttpRequest、userID）。
func SplitWords(s string) []string {
	runes := []rune(strings.TrimSpace(s))
	if len(runes) == 0 {
		return nil
	}

	var words []string
	var cur []rune

	flush := func() {
		if len(cur) > 0 {
			words = append(words, strings.ToLower(string(cur)))
			cur = cur[:0]
		}
	}

	for i, r := range runes {
		if isSeparator(r) {
			flush()
			continue
		}

		if len(cur) > 0 {
			prev := cur[len(cur)-1]
			var next rune
			hasNext := i+1 < len(runes) && !isSeparator(runes[i+1])
			if hasNext {
				next = runes[i+1]
			}

			// 小写/数字 -> 大写：userId -> user | Id, v2Api -> v2 | Api
			if (unicode.IsLower(prev) || unicode.IsDigit(prev)) && unicode.IsUpper(r) {
				flush()
			} else if unicode.IsUpper(prev) && unicode.IsUpper(r) && hasNext && unicode.IsLower(next) {
				// 连续大写缩写后紧跟小写：XMLHttp -> XML | Http
				flush()
			}
		}
		cur = append(cur, r)
	}
	flush()
	return words
}

func isSeparator(r rune) bool {
	if unicode.IsSpace(r) {
		return true
	}
	switch r {
	case '_', '-', '.', '/', '\\', ':', ',', ';', '|':
		return true
	}
	return false
}

func capitalize(w string) string {
	if w == "" {
		return ""
	}
	runes := []rune(w)
	runes[0] = unicode.ToUpper(runes[0])
	return string(runes)
}

func toCamel(words []string) string {
	var b strings.Builder
	for i, w := range words {
		if i == 0 {
			b.WriteString(strings.ToLower(w))
		} else {
			b.WriteString(capitalize(w))
		}
	}
	return b.String()
}

func toPascal(words []string) string {
	var b strings.Builder
	for _, w := range words {
		b.WriteString(capitalize(w))
	}
	return b.String()
}

func toSnake(words []string) string {
	return strings.Join(words, "_")
}

func toScreamingSnake(words []string) string {
	return strings.ToUpper(strings.Join(words, "_"))
}

func toKebab(words []string) string {
	return strings.Join(words, "-")
}

func toCobol(words []string) string {
	return strings.ToUpper(strings.Join(words, "-"))
}

func toDot(words []string) string {
	return strings.Join(words, ".")
}

func toPath(words []string) string {
	return strings.Join(words, "/")
}

func toTitle(words []string) string {
	parts := make([]string, len(words))
	for i, w := range words {
		parts[i] = capitalize(w)
	}
	return strings.Join(parts, " ")
}

func toLowerSpace(words []string) string {
	return strings.Join(words, " ")
}

func toUpperSpace(words []string) string {
	return strings.ToUpper(strings.Join(words, " "))
}
