package jsontool

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"sort"
	"strings"
)

// DiffStats 表示 JSON 对比的统计信息。
type DiffStats struct {
	Added     int `json:"added"`
	Removed   int `json:"removed"`
	Modified  int `json:"modified"`
	Unchanged int `json:"unchanged"`
}

// DiffChange 表示语义路径级别的一处差异。
type DiffChange struct {
	Path     string `json:"path"`
	Type     string `json:"type"` // added | removed | modified
	OldValue string `json:"oldValue,omitempty"`
	NewValue string `json:"newValue,omitempty"`
}

// DiffLine 表示并排对比中的一行。
type DiffLine struct {
	LeftLineNo  int    `json:"leftLineNo"`
	RightLineNo int    `json:"rightLineNo"`
	LeftText    string `json:"leftText"`
	RightText   string `json:"rightText"`
	Type        string `json:"type"` // equal | added | removed | modified
}

// DiffResult 表示完整的 JSON 对比结果。
type DiffResult struct {
	Equal          bool         `json:"equal"`
	OrderOnlyDiff  bool         `json:"orderOnlyDiff"`
	LeftFormatted  string       `json:"leftFormatted"`
	RightFormatted string       `json:"rightFormatted"`
	Stats          DiffStats    `json:"stats"`
	Changes        []DiffChange `json:"changes"`
	Lines          []DiffLine   `json:"lines"`
}

// Diff 对比两段 JSON，支持忽略对象 Key 顺序与忽略数组顺序，严格保留 64 位大整数精度。
func Diff(leftInput, rightInput string, sortKeys, ignoreArrayOrder bool, indent string) (*DiffResult, error) {
	leftRaw := bytes.TrimSpace([]byte(leftInput))
	rightRaw := bytes.TrimSpace([]byte(rightInput))
	if len(leftRaw) == 0 {
		return nil, errors.New("左侧（原始）JSON 不能为空")
	}
	if len(rightRaw) == 0 {
		return nil, errors.New("右侧（目标）JSON 不能为空")
	}

	leftVal, err := decodeLossless(leftRaw)
	if err != nil {
		return nil, fmt.Errorf("左侧 %w", err)
	}
	rightVal, err := decodeLossless(rightRaw)
	if err != nil {
		return nil, fmt.Errorf("右侧 %w", err)
	}

	step := resolveIndent(indent)
	if ignoreArrayOrder {
		leftVal = normalizeArrays(leftVal)
		rightVal = normalizeArrays(rightVal)
	}

	var leftFormatted, rightFormatted string
	if sortKeys || ignoreArrayOrder {
		leftFormatted, err = encodeValue(leftVal, step, sortKeys)
		if err != nil {
			return nil, err
		}
		rightFormatted, err = encodeValue(rightVal, step, sortKeys)
		if err != nil {
			return nil, err
		}
	} else {
		var lb, rb bytes.Buffer
		if err := json.Indent(&lb, leftRaw, "", step); err != nil {
			return nil, fmt.Errorf("左侧 %w", formatJSONError(leftRaw, err))
		}
		if err := json.Indent(&rb, rightRaw, "", step); err != nil {
			return nil, fmt.Errorf("右侧 %w", formatJSONError(rightRaw, err))
		}
		leftFormatted = lb.String()
		rightFormatted = rb.String()
	}

	changes := make([]DiffChange, 0)
	collectSemanticDiff("$", leftVal, rightVal, &changes)

	lines := buildSideBySideDiff(strings.Split(leftFormatted, "\n"), strings.Split(rightFormatted, "\n"))

	var stats DiffStats
	for _, c := range changes {
		switch c.Type {
		case "added":
			stats.Added++
		case "removed":
			stats.Removed++
		case "modified":
			stats.Modified++
		}
	}
	for _, l := range lines {
		if l.Type == "equal" {
			stats.Unchanged++
		}
	}

	return &DiffResult{
		Equal:          len(changes) == 0 && leftFormatted == rightFormatted,
		OrderOnlyDiff:  len(changes) == 0 && leftFormatted != rightFormatted,
		LeftFormatted:  leftFormatted,
		RightFormatted: rightFormatted,
		Stats:          stats,
		Changes:        changes,
		Lines:          lines,
	}, nil
}

func decodeLossless(raw []byte) (any, error) {
	if err := validateStrict(raw); err != nil {
		return nil, err
	}
	dec := json.NewDecoder(bytes.NewReader(raw))
	dec.UseNumber()
	var v any
	if err := dec.Decode(&v); err != nil {
		return nil, formatJSONError(raw, err)
	}
	return v, nil
}

func encodeValue(v any, step string, sortKeys bool) (string, error) {
	var buf bytes.Buffer
	// Go map 遍历本身无序，当使用解码后的 map 时按 key 排序输出以保证确定性
	_ = sortKeys
	if err := encodeSorted(&buf, v, "", step); err != nil {
		return "", err
	}
	return buf.String(), nil
}

func canonicalString(v any) string {
	var buf bytes.Buffer
	_ = encodeSorted(&buf, v, "", "")
	return buf.String()
}

func normalizeArrays(v any) any {
	switch x := v.(type) {
	case map[string]any:
		res := make(map[string]any, len(x))
		for k, val := range x {
			res[k] = normalizeArrays(val)
		}
		return res
	case []any:
		type keyedElem struct {
			val any
			key string
		}
		keyed := make([]keyedElem, len(x))
		for i, elem := range x {
			nv := normalizeArrays(elem)
			keyed[i] = keyedElem{val: nv, key: canonicalString(nv)}
		}
		sort.SliceStable(keyed, func(i, j int) bool {
			return keyed[i].key < keyed[j].key
		})
		items := make([]any, len(keyed))
		for i, ke := range keyed {
			items[i] = ke.val
		}
		return items
	default:
		return v
	}
}

func formatCompactValue(v any) string {
	var buf bytes.Buffer
	if err := encodeCompactSorted(&buf, v); err != nil {
		return fmt.Sprintf("%v", v)
	}
	s := buf.String()
	runes := []rune(s)
	if len(runes) > 200 {
		return string(runes[:197]) + "..."
	}
	return s
}

func encodeCompactSorted(buf *bytes.Buffer, v any) error {
	switch x := v.(type) {
	case nil:
		buf.WriteString("null")
	case bool:
		if x {
			buf.WriteString("true")
		} else {
			buf.WriteString("false")
		}
	case json.Number:
		buf.WriteString(x.String())
	case string:
		b, err := marshalNoEscapeHTML(x)
		if err != nil {
			return err
		}
		buf.Write(b)
	case []any:
		buf.WriteByte('[')
		for i, elem := range x {
			if i > 0 {
				buf.WriteString(", ")
			}
			if err := encodeCompactSorted(buf, elem); err != nil {
				return err
			}
		}
		buf.WriteByte(']')
	case map[string]any:
		keys := make([]string, 0, len(x))
		for k := range x {
			keys = append(keys, k)
		}
		sort.Strings(keys)
		buf.WriteByte('{')
		for i, k := range keys {
			if i > 0 {
				buf.WriteString(", ")
			}
			kb, err := marshalNoEscapeHTML(k)
			if err != nil {
				return err
			}
			buf.Write(kb)
			buf.WriteString(": ")
			if err := encodeCompactSorted(buf, x[k]); err != nil {
				return err
			}
		}
		buf.WriteByte('}')
	default:
		b, err := marshalNoEscapeHTML(x)
		if err != nil {
			return err
		}
		buf.Write(b)
	}
	return nil
}

func joinPath(base, key string) string {
	if isSimpleIdentifier(key) {
		return base + "." + key
	}
	quoted, err := marshalNoEscapeHTML(key)
	if err != nil {
		return fmt.Sprintf("%s[%q]", base, key)
	}
	return fmt.Sprintf("%s[%s]", base, string(quoted))
}

func isSimpleIdentifier(s string) bool {
	if s == "" {
		return false
	}
	for i, r := range s {
		if i == 0 {
			if !((r >= 'a' && r <= 'z') || (r >= 'A' && r <= 'Z') || r == '_' || r == '$') {
				return false
			}
		} else {
			if !((r >= 'a' && r <= 'z') || (r >= 'A' && r <= 'Z') || (r >= '0' && r <= '9') || r == '_' || r == '$') {
				return false
			}
		}
	}
	return true
}

func collectSemanticDiff(path string, left, right any, out *[]DiffChange) {
	lm, lok := left.(map[string]any)
	rm, rok := right.(map[string]any)
	if lok && rok {
		keySet := make(map[string]struct{}, len(lm)+len(rm))
		for k := range lm {
			keySet[k] = struct{}{}
		}
		for k := range rm {
			keySet[k] = struct{}{}
		}
		keys := make([]string, 0, len(keySet))
		for k := range keySet {
			keys = append(keys, k)
		}
		sort.Strings(keys)
		for _, k := range keys {
			lv, hasL := lm[k]
			rv, hasR := rm[k]
			p := joinPath(path, k)
			if hasL && !hasR {
				*out = append(*out, DiffChange{
					Path:     p,
					Type:     "removed",
					OldValue: formatCompactValue(lv),
				})
			} else if !hasL && hasR {
				*out = append(*out, DiffChange{
					Path:     p,
					Type:     "added",
					NewValue: formatCompactValue(rv),
				})
			} else {
				collectSemanticDiff(p, lv, rv, out)
			}
		}
		return
	}

	la, laok := left.([]any)
	ra, raok := right.([]any)
	if laok && raok {
		maxLen := len(la)
		if len(ra) > maxLen {
			maxLen = len(ra)
		}
		for i := 0; i < maxLen; i++ {
			p := fmt.Sprintf("%s[%d]", path, i)
			if i >= len(la) {
				*out = append(*out, DiffChange{
					Path:     p,
					Type:     "added",
					NewValue: formatCompactValue(ra[i]),
				})
			} else if i >= len(ra) {
				*out = append(*out, DiffChange{
					Path:     p,
					Type:     "removed",
					OldValue: formatCompactValue(la[i]),
				})
			} else {
				collectSemanticDiff(p, la[i], ra[i], out)
			}
		}
		return
	}

	if !scalarEqual(left, right) {
		*out = append(*out, DiffChange{
			Path:     path,
			Type:     "modified",
			OldValue: formatCompactValue(left),
			NewValue: formatCompactValue(right),
		})
	}
}

func scalarEqual(a, b any) bool {
	if a == nil && b == nil {
		return true
	}
	if a == nil || b == nil {
		return false
	}
	switch x := a.(type) {
	case json.Number:
		y, ok := b.(json.Number)
		return ok && x.String() == y.String()
	case string:
		y, ok := b.(string)
		return ok && x == y
	case bool:
		y, ok := b.(bool)
		return ok && x == y
	default:
		return canonicalString(a) == canonicalString(b)
	}
}

type rawOp struct {
	kind string // equal | removed | added
	text string
}

// buildSideBySideDiff 生成并排行级对比；对超大文本先裁剪公共前后缀以保障速度与内存。
func buildSideBySideDiff(left, right []string) []DiffLine {
	// 公共前缀
	prefix := 0
	for prefix < len(left) && prefix < len(right) && left[prefix] == right[prefix] {
		prefix++
	}
	// 公共后缀
	suffix := 0
	for suffix < len(left)-prefix && suffix < len(right)-prefix &&
		left[len(left)-1-suffix] == right[len(right)-1-suffix] {
		suffix++
	}

	midLeft := left[prefix : len(left)-suffix]
	midRight := right[prefix : len(right)-suffix]

	var ops []rawOp
	for i := 0; i < prefix; i++ {
		ops = append(ops, rawOp{kind: "equal", text: left[i]})
	}

	// 保护：如果中间差异区域过大（乘积 > 4_000_000），退化为逐行对齐避免 O(N*M) 耗时
	if len(midLeft)*len(midRight) <= 4_000_000 {
		ops = append(ops, lcsDiff(midLeft, midRight)...)
	} else {
		ops = append(ops, fallbackLineDiff(midLeft, midRight)...)
	}

	for i := len(left) - suffix; i < len(left); i++ {
		ops = append(ops, rawOp{kind: "equal", text: left[i]})
	}

	return alignOpsToSideBySide(ops)
}

func lcsDiff(a, b []string) []rawOp {
	n, m := len(a), len(b)
	if n == 0 {
		ops := make([]rawOp, m)
		for j, s := range b {
			ops[j] = rawOp{kind: "added", text: s}
		}
		return ops
	}
	if m == 0 {
		ops := make([]rawOp, n)
		for i, s := range a {
			ops[i] = rawOp{kind: "removed", text: s}
		}
		return ops
	}

	dp := make([][]int, n+1)
	for i := range dp {
		dp[i] = make([]int, m+1)
	}
	for i := n - 1; i >= 0; i-- {
		for j := m - 1; j >= 0; j-- {
			if a[i] == b[j] {
				dp[i][j] = dp[i+1][j+1] + 1
			} else if dp[i+1][j] >= dp[i][j+1] {
				dp[i][j] = dp[i+1][j]
			} else {
				dp[i][j] = dp[i][j+1]
			}
		}
	}

	ops := make([]rawOp, 0, n+m)
	i, j := 0, 0
	for i < n && j < m {
		if a[i] == b[j] {
			ops = append(ops, rawOp{kind: "equal", text: a[i]})
			i++
			j++
		} else if dp[i+1][j] >= dp[i][j+1] {
			ops = append(ops, rawOp{kind: "removed", text: a[i]})
			i++
		} else {
			ops = append(ops, rawOp{kind: "added", text: b[j]})
			j++
		}
	}
	for i < n {
		ops = append(ops, rawOp{kind: "removed", text: a[i]})
		i++
	}
	for j < m {
		ops = append(ops, rawOp{kind: "added", text: b[j]})
		j++
	}
	return ops
}

func fallbackLineDiff(a, b []string) []rawOp {
	ops := make([]rawOp, 0, len(a)+len(b))
	maxLen := len(a)
	if len(b) > maxLen {
		maxLen = len(b)
	}
	for i := 0; i < maxLen; i++ {
		if i < len(a) && i < len(b) && a[i] == b[i] {
			ops = append(ops, rawOp{kind: "equal", text: a[i]})
		} else {
			if i < len(a) {
				ops = append(ops, rawOp{kind: "removed", text: a[i]})
			}
			if i < len(b) {
				ops = append(ops, rawOp{kind: "added", text: b[i]})
			}
		}
	}
	return ops
}

// alignOpsToSideBySide 将连续的 removed + added 配对成 modified 行，提升并排可读性。
func alignOpsToSideBySide(ops []rawOp) []DiffLine {
	lines := make([]DiffLine, 0, len(ops))
	leftNo, rightNo := 1, 1
	i := 0
	for i < len(ops) {
		if ops[i].kind == "equal" {
			lines = append(lines, DiffLine{
				LeftLineNo:  leftNo,
				RightLineNo: rightNo,
				LeftText:    ops[i].text,
				RightText:   ops[i].text,
				Type:        "equal",
			})
			leftNo++
			rightNo++
			i++
			continue
		}

		// 收集连续变更块
		var removed, added []string
		for i < len(ops) && ops[i].kind != "equal" {
			if ops[i].kind == "removed" {
				removed = append(removed, ops[i].text)
			} else {
				added = append(added, ops[i].text)
			}
			i++
		}

		pairs := len(removed)
		if len(added) > pairs {
			pairs = len(added)
		}
		for k := 0; k < pairs; k++ {
			hasL := k < len(removed)
			hasR := k < len(added)
			switch {
			case hasL && hasR:
				lines = append(lines, DiffLine{
					LeftLineNo:  leftNo,
					RightLineNo: rightNo,
					LeftText:    removed[k],
					RightText:   added[k],
					Type:        "modified",
				})
				leftNo++
				rightNo++
			case hasL:
				lines = append(lines, DiffLine{
					LeftLineNo: leftNo,
					LeftText:   removed[k],
					Type:       "removed",
				})
				leftNo++
			default:
				lines = append(lines, DiffLine{
					RightLineNo: rightNo,
					RightText:   added[k],
					Type:        "added",
				})
				rightNo++
			}
		}
	}
	return lines
}
