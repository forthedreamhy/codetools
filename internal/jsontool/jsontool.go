package jsontool

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"sort"
	"strings"
	"unicode/utf8"
)

// FormatResult 表示 JSON 格式化/处理结果及统计信息。
type FormatResult struct {
	Output string `json:"output"`
	Lines  int    `json:"lines"`
	Bytes  int    `json:"bytes"`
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

// formatJSONError 将 json.SyntaxError 转换为带行号与列号的友好中文错误。
func formatJSONError(src []byte, err error) error {
	var synErr *json.SyntaxError
	if errors.As(err, &synErr) {
		line, col := offsetToLineCol(src, synErr.Offset)
		return fmt.Errorf("JSON 语法错误（第 %d 行，第 %d 列）：%s", line, col, synErr.Error())
	}
	return fmt.Errorf("JSON 解析失败：%s", err.Error())
}

func offsetToLineCol(src []byte, offset int64) (int, int) {
	if offset < 0 {
		offset = 0
	}
	if int(offset) > len(src) {
		offset = int64(len(src))
	}
	line, col := 1, 1
	for i := 0; i < int(offset); {
		r, size := utf8.DecodeRune(src[i:])
		if r == '\n' {
			line++
			col = 1
		} else {
			col++
		}
		i += size
	}
	return line, col
}

// validateStrict 严格校验输入是否为单个合法 JSON 值（避免尾随垃圾字符）。
func validateStrict(src []byte) error {
	dec := json.NewDecoder(bytes.NewReader(src))
	dec.UseNumber()
	var v any
	if err := dec.Decode(&v); err != nil {
		if errors.Is(err, io.EOF) {
			return errors.New("JSON 内容不能为空")
		}
		return formatJSONError(src, err)
	}
	// 检查是否有尾随非空白内容
	var extra any
	if err := dec.Decode(&extra); err != io.EOF {
		if err == nil {
			return errors.New("JSON 语法错误：末尾存在多余内容")
		}
		return formatJSONError(src, err)
	}
	return nil
}

func makeResult(out string) *FormatResult {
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

// Format 美化 JSON，严格保留原始数字（包括 64 位雪花 ID）及原始键顺序。
// indent: "2" | "4" | "tab"
func Format(input, indent string) (*FormatResult, error) {
	orig := []byte(input)
	raw := bytes.TrimSpace(orig)
	if len(raw) == 0 {
		return nil, errors.New("JSON 内容不能为空")
	}
	if err := validateStrict(orig); err != nil {
		return nil, err
	}
	var buf bytes.Buffer
	if err := json.Indent(&buf, raw, "", resolveIndent(indent)); err != nil {
		return nil, formatJSONError(raw, err)
	}
	return makeResult(buf.String()), nil
}

// Compress 压缩 JSON 为紧凑单行，严格保留原始数字与键顺序。
func Compress(input string) (*FormatResult, error) {
	orig := []byte(input)
	raw := bytes.TrimSpace(orig)
	if len(raw) == 0 {
		return nil, errors.New("JSON 内容不能为空")
	}
	if err := validateStrict(orig); err != nil {
		return nil, err
	}
	var buf bytes.Buffer
	if err := json.Compact(&buf, raw); err != nil {
		return nil, formatJSONError(raw, err)
	}
	return makeResult(buf.String()), nil
}

// SortKeys 递归按字典序排序所有 JSON 对象键名并格式化输出，同时严格保留大整数精度。
func SortKeys(input, indent string) (*FormatResult, error) {
	orig := []byte(input)
	raw := bytes.TrimSpace(orig)
	if len(raw) == 0 {
		return nil, errors.New("JSON 内容不能为空")
	}
	if err := validateStrict(orig); err != nil {
		return nil, err
	}
	dec := json.NewDecoder(bytes.NewReader(raw))
	dec.UseNumber()
	var val any
	if err := dec.Decode(&val); err != nil {
		return nil, formatJSONError(raw, err)
	}
	var buf bytes.Buffer
	if err := encodeSorted(&buf, val, "", resolveIndent(indent)); err != nil {
		return nil, err
	}
	return makeResult(buf.String()), nil
}

// encodeSorted 手工按排序后的 key 输出，保证 SetEscapeHTML(false) 且 json.Number 原样无损输出。
func encodeSorted(buf *bytes.Buffer, v any, curIndent, stepIndent string) error {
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
		if len(x) == 0 {
			buf.WriteString("[]")
			return nil
		}
		nextIndent := curIndent + stepIndent
		buf.WriteString("[\n")
		for i, elem := range x {
			buf.WriteString(nextIndent)
			if err := encodeSorted(buf, elem, nextIndent, stepIndent); err != nil {
				return err
			}
			if i < len(x)-1 {
				buf.WriteByte(',')
			}
			buf.WriteByte('\n')
		}
		buf.WriteString(curIndent)
		buf.WriteByte(']')
	case map[string]any:
		if len(x) == 0 {
			buf.WriteString("{}")
			return nil
		}
		keys := make([]string, 0, len(x))
		for k := range x {
			keys = append(keys, k)
		}
		sort.Strings(keys)
		nextIndent := curIndent + stepIndent
		buf.WriteString("{\n")
		for i, k := range keys {
			buf.WriteString(nextIndent)
			kb, err := marshalNoEscapeHTML(k)
			if err != nil {
				return err
			}
			buf.Write(kb)
			buf.WriteString(": ")
			if err := encodeSorted(buf, x[k], nextIndent, stepIndent); err != nil {
				return err
			}
			if i < len(keys)-1 {
				buf.WriteByte(',')
			}
			buf.WriteByte('\n')
		}
		buf.WriteString(curIndent)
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

func marshalNoEscapeHTML(v any) ([]byte, error) {
	var buf bytes.Buffer
	enc := json.NewEncoder(&buf)
	enc.SetEscapeHTML(false)
	if err := enc.Encode(v); err != nil {
		return nil, err
	}
	return bytes.TrimSuffix(buf.Bytes(), []byte("\n")), nil
}

// Escape 按 RFC 8259 标准将文本转义为 JSON 字符串内容（若输入是合法 JSON 则先压缩再转义）。
func Escape(input string) (*FormatResult, error) {
	trimmed := strings.TrimSpace(input)
	if trimmed == "" {
		return nil, errors.New("输入内容不能为空")
	}
	target := input
	if validateStrict([]byte(trimmed)) == nil {
		var compact bytes.Buffer
		if err := json.Compact(&compact, []byte(trimmed)); err == nil {
			target = compact.String()
		}
	}
	quoted, err := marshalNoEscapeHTML(target)
	if err != nil {
		return nil, fmt.Errorf("转义失败：%w", err)
	}
	inner := string(quoted[1 : len(quoted)-1])
	return makeResult(inner), nil
}

// Unescape 按 RFC 8259 去除 JSON 字符串转义（支持 \/ 与 UTF-16 代理对，兼容带/不带外层双引号），若还原后是合法 JSON 自动美化。
func Unescape(input, indent string) (*FormatResult, error) {
	s := strings.TrimSpace(input)
	if s == "" {
		return nil, errors.New("输入内容不能为空")
	}

	var unescaped string
	if strings.HasPrefix(s, "\"") && strings.HasSuffix(s, "\"") && len(s) >= 2 {
		if err := json.Unmarshal([]byte(s), &unescaped); err != nil {
			return nil, fmt.Errorf("去转义失败：%w", err)
		}
	} else {
		if err := json.Unmarshal([]byte(`"`+s+`"`), &unescaped); err != nil {
			// 回退替换常见转义符
			replacer := strings.NewReplacer(
				`\"`, `"`,
				`\\`, `\`,
				`\n`, "\n",
				`\r`, "\r",
				`\t`, "\t",
				`\/`, `/`,
			)
			unescaped = replacer.Replace(s)
		}
	}

	// 若去转义后是合法 JSON，顺带美化输出
	raw := bytes.TrimSpace([]byte(unescaped))
	if validateStrict(raw) == nil {
		var buf bytes.Buffer
		if err := json.Indent(&buf, raw, "", resolveIndent(indent)); err == nil {
			return makeResult(buf.String()), nil
		}
	}
	return makeResult(unescaped), nil
}
