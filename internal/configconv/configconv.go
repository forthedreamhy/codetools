package configconv

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math"
	"math/big"
	"regexp"
	"strconv"
	"strings"

	"gopkg.in/yaml.v3"
)

// ConvertResult 表示配置格式转换结果。
type ConvertResult struct {
	Output         string `json:"output"`
	DetectedFormat string `json:"detectedFormat"`
	Lines          int    `json:"lines"`
	Bytes          int    `json:"bytes"`
}

type nodeKind int

const (
	kindNull nodeKind = iota
	kindBool
	kindNumber
	kindString
	kindArray
	kindObject
)

type kvPair struct {
	key string
	val *astNode
}

type astNode struct {
	kind   nodeKind
	raw    string
	boolV  bool
	items  []*astNode
	fields []kvPair
}

func (n *astNode) getField(key string) *astNode {
	for i := range n.fields {
		if n.fields[i].key == key {
			return n.fields[i].val
		}
	}
	return nil
}

func (n *astNode) setField(key string, val *astNode) {
	for i := range n.fields {
		if n.fields[i].key == key {
			n.fields[i].val = val
			return
		}
	}
	n.fields = append(n.fields, kvPair{key: key, val: val})
}

func normalizeFormat(f string) string {
	switch strings.ToLower(strings.TrimSpace(f)) {
	case "json":
		return "json"
	case "yml", "yaml":
		return "yaml"
	case "properties", "prop", "application", "application.properties":
		return "properties"
	case "", "auto":
		return "auto"
	default:
		return strings.ToLower(strings.TrimSpace(f))
	}
}

// DetectFormat 启发式识别输入内容所属配置格式：json | yaml | properties。
func DetectFormat(input string) string {
	trimmed := strings.TrimSpace(input)
	if trimmed == "" {
		return "json"
	}
	if strings.HasPrefix(trimmed, "{") || strings.HasPrefix(trimmed, "[") {
		if _, err := parseJSONToAST(trimmed); err == nil {
			return "json"
		}
	}
	lines := strings.Split(trimmed, "\n")
	propScore, yamlScore := 0, 0
	for _, line := range lines {
		s := strings.TrimSpace(line)
		if s == "" || strings.HasPrefix(s, "#") || strings.HasPrefix(s, "!") {
			continue
		}
		if strings.HasPrefix(s, "- ") || strings.HasSuffix(s, ":") {
			yamlScore += 2
			continue
		}
		eqIdx := strings.IndexByte(s, '=')
		colonIdx := strings.Index(s, ": ")
		if eqIdx > 0 && (colonIdx < 0 || eqIdx < colonIdx) {
			propScore += 2
		} else if colonIdx > 0 {
			yamlScore += 2
		}
	}
	if propScore > yamlScore {
		return "properties"
	}
	return "yaml"
}

// Convert 在 JSON / YAML / Properties 之间进行任意方向互转。
// fromFmt: "auto" | "json" | "yaml" | "properties"
// toFmt:   "json" | "yaml" | "properties"
// indent:  2 | 4
// inferTypes: Properties 解析时是否自动推断布尔与数值类型
func Convert(input, fromFmt, toFmt string, indent int, inferTypes bool) (*ConvertResult, error) {
	if strings.TrimSpace(input) == "" {
		return nil, errors.New("输入内容不能为空")
	}
	if indent != 4 {
		indent = 2
	}

	srcFmt := normalizeFormat(fromFmt)
	if srcFmt == "auto" {
		srcFmt = DetectFormat(input)
	}
	dstFmt := normalizeFormat(toFmt)

	var root *astNode
	var err error
	switch srcFmt {
	case "json":
		root, err = parseJSONToAST(input)
	case "yaml":
		root, err = parseYAMLToAST(input)
	case "properties":
		root, err = parsePropertiesToAST(input, inferTypes)
	default:
		return nil, fmt.Errorf("不支持的源格式: %s", fromFmt)
	}
	if err != nil {
		return nil, err
	}

	var out string
	switch dstFmt {
	case "json":
		out, err = renderASTToJSON(root, indent)
	case "yaml":
		out, err = renderASTToYAML(root, indent)
	case "properties":
		out, err = renderASTToProperties(root)
	default:
		return nil, fmt.Errorf("不支持的目标格式: %s", toFmt)
	}
	if err != nil {
		return nil, err
	}

	lines := 0
	if out != "" {
		lines = strings.Count(out, "\n") + 1
	}
	return &ConvertResult{
		Output:         out,
		DetectedFormat: srcFmt,
		Lines:          lines,
		Bytes:          len(out),
	}, nil
}

// ==================== JSON -> AST -> JSON ====================

func parseJSONToAST(input string) (*astNode, error) {
	dec := json.NewDecoder(strings.NewReader(input))
	dec.UseNumber()
	node, err := decodeJSONValue(dec)
	if err != nil {
		return nil, fmt.Errorf("JSON 解析失败: %w", err)
	}
	if _, err := dec.Token(); err != io.EOF {
		return nil, errors.New("JSON 语法错误：末尾存在多余内容")
	}
	return node, nil
}

func decodeJSONValue(dec *json.Decoder) (*astNode, error) {
	tok, err := dec.Token()
	if err != nil {
		return nil, err
	}
	return tokenToAST(dec, tok)
}

func tokenToAST(dec *json.Decoder, tok json.Token) (*astNode, error) {
	switch v := tok.(type) {
	case json.Delim:
		if v == '{' {
			obj := &astNode{kind: kindObject}
			for dec.More() {
				ktok, err := dec.Token()
				if err != nil {
					return nil, err
				}
				key, ok := ktok.(string)
				if !ok {
					return nil, errors.New("JSON 对象键必须为字符串")
				}
				val, err := decodeJSONValue(dec)
				if err != nil {
					return nil, err
				}
				obj.setField(key, val)
			}
			endTok, err := dec.Token()
			if err != nil || endTok != json.Delim('}') {
				return nil, errors.New("JSON 对象未正确闭合")
			}
			return obj, nil
		}
		if v == '[' {
			arr := &astNode{kind: kindArray}
			for dec.More() {
				elem, err := decodeJSONValue(dec)
				if err != nil {
					return nil, err
				}
				arr.items = append(arr.items, elem)
			}
			endTok, err := dec.Token()
			if err != nil || endTok != json.Delim(']') {
				return nil, errors.New("JSON 数组未正确闭合")
			}
			return arr, nil
		}
		return nil, fmt.Errorf("意外的分隔符: %v", v)
	case nil:
		return &astNode{kind: kindNull}, nil
	case bool:
		return &astNode{kind: kindBool, boolV: v}, nil
	case json.Number:
		return &astNode{kind: kindNumber, raw: v.String()}, nil
	case string:
		return &astNode{kind: kindString, raw: v}, nil
	default:
		return &astNode{kind: kindString, raw: fmt.Sprint(v)}, nil
	}
}

func renderASTToJSON(root *astNode, indent int) (string, error) {
	var buf bytes.Buffer
	step := strings.Repeat(" ", indent)
	if err := writeASTJSON(&buf, root, "", step); err != nil {
		return "", err
	}
	return buf.String(), nil
}

func writeASTJSON(buf *bytes.Buffer, n *astNode, cur, step string) error {
	if n == nil {
		buf.WriteString("null")
		return nil
	}
	switch n.kind {
	case kindNull:
		buf.WriteString("null")
	case kindBool:
		if n.boolV {
			buf.WriteString("true")
		} else {
			buf.WriteString("false")
		}
	case kindNumber:
		buf.WriteString(n.raw)
	case kindString:
		b, err := marshalStringNoEscapeHTML(n.raw)
		if err != nil {
			return err
		}
		buf.Write(b)
	case kindArray:
		if len(n.items) == 0 {
			buf.WriteString("[]")
			return nil
		}
		next := cur + step
		buf.WriteString("[\n")
		for i, item := range n.items {
			buf.WriteString(next)
			if err := writeASTJSON(buf, item, next, step); err != nil {
				return err
			}
			if i < len(n.items)-1 {
				buf.WriteByte(',')
			}
			buf.WriteByte('\n')
		}
		buf.WriteString(cur)
		buf.WriteByte(']')
	case kindObject:
		if len(n.fields) == 0 {
			buf.WriteString("{}")
			return nil
		}
		next := cur + step
		buf.WriteString("{\n")
		for i, kv := range n.fields {
			buf.WriteString(next)
			kb, err := marshalStringNoEscapeHTML(kv.key)
			if err != nil {
				return err
			}
			buf.Write(kb)
			buf.WriteString(": ")
			if err := writeASTJSON(buf, kv.val, next, step); err != nil {
				return err
			}
			if i < len(n.fields)-1 {
				buf.WriteByte(',')
			}
			buf.WriteByte('\n')
		}
		buf.WriteString(cur)
		buf.WriteByte('}')
	}
	return nil
}

func marshalStringNoEscapeHTML(s string) ([]byte, error) {
	var buf bytes.Buffer
	enc := json.NewEncoder(&buf)
	enc.SetEscapeHTML(false)
	if err := enc.Encode(s); err != nil {
		return nil, err
	}
	return bytes.TrimSuffix(buf.Bytes(), []byte("\n")), nil
}

// ==================== YAML -> AST -> YAML ====================

func parseYAMLToAST(input string) (*astNode, error) {
	var doc yaml.Node
	if err := yaml.Unmarshal([]byte(input), &doc); err != nil {
		return nil, fmt.Errorf("YAML 解析失败: %w", err)
	}
	if doc.Kind == 0 || len(doc.Content) == 0 {
		return nil, errors.New("YAML 内容为空")
	}
	ctx := &yamlWalkCtx{visiting: make(map[*yaml.Node]bool)}
	return yamlNodeToAST(doc.Content[0], 0, ctx)
}

type yamlWalkCtx struct {
	nodes    int
	visiting map[*yaml.Node]bool
}

const (
	maxYAMLDepth = 64
	maxYAMLNodes = 100000
)

func yamlNodeToAST(yn *yaml.Node, depth int, ctx *yamlWalkCtx) (*astNode, error) {
	if yn == nil {
		return &astNode{kind: kindNull}, nil
	}
	if depth > maxYAMLDepth {
		return nil, errors.New("YAML 嵌套深度超出安全上限（64 层）")
	}
	ctx.nodes++
	if ctx.nodes > maxYAMLNodes {
		return nil, errors.New("YAML 展开后节点数超出安全上限（可能存在恶意别名炸弹）")
	}
	if yn.Kind == yaml.AliasNode && yn.Alias != nil {
		if ctx.visiting[yn.Alias] {
			return nil, errors.New("YAML 存在循环别名引用")
		}
		ctx.visiting[yn.Alias] = true
		defer delete(ctx.visiting, yn.Alias)
		return yamlNodeToAST(yn.Alias, depth+1, ctx)
	}
	switch yn.Kind {
	case yaml.DocumentNode:
		if len(yn.Content) == 0 {
			return &astNode{kind: kindNull}, nil
		}
		return yamlNodeToAST(yn.Content[0], depth+1, ctx)
	case yaml.MappingNode:
		obj := &astNode{kind: kindObject}
		for i := 0; i+1 < len(yn.Content); i += 2 {
			kNode := yn.Content[i]
			vNode := yn.Content[i+1]
			val, err := yamlNodeToAST(vNode, depth+1, ctx)
			if err != nil {
				return nil, err
			}
			// 支持 YAML merge key "<<"（兼容单个映射与映射序列 <<: [*a, *b]）
			if kNode.Tag == "!!merge" {
				if val.kind == kindObject {
					for _, kv := range val.fields {
						if obj.getField(kv.key) == nil {
							obj.setField(kv.key, kv.val)
						}
					}
					continue
				}
				if val.kind == kindArray {
					allObj := true
					for _, elem := range val.items {
						if elem == nil || elem.kind != kindObject {
							allObj = false
							break
						}
					}
					if allObj {
						for _, elem := range val.items {
							for _, kv := range elem.fields {
								if obj.getField(kv.key) == nil {
									obj.setField(kv.key, kv.val)
								}
							}
						}
						continue
					}
				}
			}
			obj.setField(kNode.Value, val)
		}
		return obj, nil
	case yaml.SequenceNode:
		arr := &astNode{kind: kindArray}
		for _, child := range yn.Content {
			val, err := yamlNodeToAST(child, depth+1, ctx)
			if err != nil {
				return nil, err
			}
			arr.items = append(arr.items, val)
		}
		return arr, nil
	case yaml.ScalarNode:
		switch yn.ShortTag() {
		case "!!null":
			return &astNode{kind: kindNull}, nil
		case "!!bool":
			b := strings.EqualFold(yn.Value, "true")
			return &astNode{kind: kindBool, boolV: b}, nil
		case "!!int", "!!float":
			if isValidJSONNumber(yn.Value) {
				return &astNode{kind: kindNumber, raw: yn.Value}, nil
			}
			cleaned := strings.ReplaceAll(yn.Value, "_", "")
			if yn.ShortTag() == "!!int" {
				if bi, ok := new(big.Int).SetString(cleaned, 0); ok {
					return &astNode{kind: kindNumber, raw: bi.String()}, nil
				}
			}
			if fv, err := strconv.ParseFloat(cleaned, 64); err == nil && !math.IsNaN(fv) && !math.IsInf(fv, 0) {
				return &astNode{kind: kindNumber, raw: strconv.FormatFloat(fv, 'f', -1, 64)}, nil
			}
			return &astNode{kind: kindString, raw: yn.Value}, nil
		default:
			return &astNode{kind: kindString, raw: yn.Value}, nil
		}
	default:
		return &astNode{kind: kindNull}, nil
	}
}

func renderASTToYAML(root *astNode, indent int) (string, error) {
	yn := astToYAMLNode(root)
	var buf bytes.Buffer
	enc := yaml.NewEncoder(&buf)
	enc.SetIndent(indent)
	if err := enc.Encode(yn); err != nil {
		return "", fmt.Errorf("YAML 序列化失败: %w", err)
	}
	_ = enc.Close()
	return strings.TrimRight(buf.String(), "\n"), nil
}

func astToYAMLNode(n *astNode) *yaml.Node {
	if n == nil {
		return &yaml.Node{Kind: yaml.ScalarNode, Tag: "!!null", Value: "null"}
	}
	switch n.kind {
	case kindNull:
		return &yaml.Node{Kind: yaml.ScalarNode, Tag: "!!null", Value: "null"}
	case kindBool:
		v := "false"
		if n.boolV {
			v = "true"
		}
		return &yaml.Node{Kind: yaml.ScalarNode, Tag: "!!bool", Value: v}
	case kindNumber:
		tag := "!!int"
		if strings.ContainsAny(n.raw, ".eE") {
			tag = "!!float"
		}
		return &yaml.Node{Kind: yaml.ScalarNode, Tag: tag, Value: n.raw}
	case kindString:
		return &yaml.Node{Kind: yaml.ScalarNode, Tag: "!!str", Value: n.raw}
	case kindArray:
		seq := &yaml.Node{Kind: yaml.SequenceNode, Tag: "!!seq"}
		for _, item := range n.items {
			seq.Content = append(seq.Content, astToYAMLNode(item))
		}
		return seq
	case kindObject:
		mp := &yaml.Node{Kind: yaml.MappingNode, Tag: "!!map"}
		for _, kv := range n.fields {
			kNode := &yaml.Node{Kind: yaml.ScalarNode, Tag: "!!str", Value: kv.key}
			mp.Content = append(mp.Content, kNode, astToYAMLNode(kv.val))
		}
		return mp
	default:
		return &yaml.Node{Kind: yaml.ScalarNode, Tag: "!!null", Value: "null"}
	}
}

// ==================== Properties -> AST -> Properties ====================

type pathSeg struct {
	isIndex bool
	key     string
	index   int
}

var validJSONNumRe = regexp.MustCompile(`^-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?$`)

func isValidJSONNumber(s string) bool {
	return validJSONNumRe.MatchString(s)
}

func parsePropertiesToAST(input string, inferTypes bool) (*astNode, error) {
	logicalLines := joinPropertiesLogicalLines(input)
	root := &astNode{kind: kindObject}
	count := 0

	for lineNo, line := range logicalLines {
		trimmed := strings.TrimSpace(line)
		if trimmed == "" || strings.HasPrefix(trimmed, "#") || strings.HasPrefix(trimmed, "!") {
			continue
		}
		keyRaw, valRaw, ok := splitPropertyKeyValue(trimmed)
		if !ok {
			return nil, fmt.Errorf("Properties 第 %d 行格式无效（缺少 '=' 或 ':'）：%s", lineNo+1, trimmed)
		}
		key := unescapePropertyStr(strings.TrimSpace(keyRaw))
		valStr := unescapePropertyStr(strings.TrimLeft(valRaw, " \t"))
		if key == "" {
			return nil, fmt.Errorf("Properties 第 %d 行键名为空", lineNo+1)
		}

		segs, err := parsePropertyKeyPath(key)
		if err != nil {
			return nil, fmt.Errorf("Properties 键「%s」解析失败: %w", key, err)
		}
		valNode := inferPropertyValue(valStr, inferTypes)
		if err := assignPath(root, segs, valNode, key); err != nil {
			return nil, err
		}
		count++
	}

	if count == 0 {
		return nil, errors.New("未解析到任何有效的 Properties 配置项")
	}
	return root, nil
}

func joinPropertiesLogicalLines(input string) []string {
	rawLines := strings.Split(strings.ReplaceAll(input, "\r\n", "\n"), "\n")
	var out []string
	var cur strings.Builder
	continuing := false
	for _, line := range rawLines {
		if !continuing {
			// Java .properties 规范：注释行（# 或 ! 开头）不参与末尾反斜杠续行
			trimmed := strings.TrimLeft(line, " \t")
			if strings.HasPrefix(trimmed, "#") || strings.HasPrefix(trimmed, "!") {
				out = append(out, line)
				continue
			}
		} else {
			line = strings.TrimLeft(line, " \t")
		}
		if endsWithOddBackslashes(line) {
			cur.WriteString(line[:len(line)-1])
			continuing = true
		} else {
			cur.WriteString(line)
			out = append(out, cur.String())
			cur.Reset()
			continuing = false
		}
	}
	if continuing {
		out = append(out, cur.String())
	}
	return out
}

func endsWithOddBackslashes(s string) bool {
	cnt := 0
	for i := len(s) - 1; i >= 0 && s[i] == '\\'; i-- {
		cnt++
	}
	return cnt%2 == 1
}

func splitPropertyKeyValue(line string) (string, string, bool) {
	escaped := false
	inBracket := false
	for i := 0; i < len(line); i++ {
		ch := line[i]
		if escaped {
			escaped = false
			continue
		}
		if ch == '\\' {
			escaped = true
			continue
		}
		if ch == '[' {
			inBracket = true
			continue
		}
		if ch == ']' {
			inBracket = false
			continue
		}
		if !inBracket && (ch == '=' || ch == ':') {
			return line[:i], line[i+1:], true
		}
	}
	return "", "", false
}

func unescapePropertyStr(s string) string {
	var b strings.Builder
	for i := 0; i < len(s); i++ {
		if s[i] == '\\' && i+1 < len(s) {
			i++
			switch s[i] {
			case 'n':
				b.WriteByte('\n')
			case 'r':
				b.WriteByte('\r')
			case 't':
				b.WriteByte('\t')
			case 'f':
				b.WriteByte('\f')
			case '\\':
				b.WriteByte('\\')
			case 'u':
				if i+4 < len(s) {
					if code, err := strconv.ParseUint(s[i+1:i+5], 16, 32); err == nil {
						b.WriteRune(rune(code))
						i += 4
						continue
					}
				}
				b.WriteString(`\u`)
			default:
				b.WriteByte(s[i])
			}
		} else {
			b.WriteByte(s[i])
		}
	}
	return b.String()
}

func parsePropertyKeyPath(key string) ([]pathSeg, error) {
	var segs []pathSeg
	var cur strings.Builder

	flushField := func() {
		if cur.Len() > 0 {
			segs = append(segs, pathSeg{isIndex: false, key: cur.String()})
			cur.Reset()
		}
	}

	for i := 0; i < len(key); i++ {
		switch key[i] {
		case '.':
			flushField()
		case '[':
			flushField()
			end := strings.IndexByte(key[i:], ']')
			if end < 0 {
				return nil, fmt.Errorf("未闭合的 '['")
			}
			inner := key[i+1 : i+end]
			if idx, err := strconv.Atoi(inner); err == nil && idx >= 0 {
				segs = append(segs, pathSeg{isIndex: true, index: idx})
			} else {
				// 支持 spring.map[key.with.dot] 形式的键名
				segs = append(segs, pathSeg{isIndex: false, key: inner})
			}
			i += end
		default:
			cur.WriteByte(key[i])
		}
	}
	flushField()
	if len(segs) == 0 {
		return nil, errors.New("空路径")
	}
	return segs, nil
}

func inferPropertyValue(val string, inferTypes bool) *astNode {
	if !inferTypes {
		return &astNode{kind: kindString, raw: val}
	}
	switch val {
	case "true":
		return &astNode{kind: kindBool, boolV: true}
	case "false":
		return &astNode{kind: kindBool, boolV: false}
	case "null":
		return &astNode{kind: kindNull}
	}
	if isValidJSONNumber(val) {
		return &astNode{kind: kindNumber, raw: val}
	}
	return &astNode{kind: kindString, raw: val}
}

func assignPath(cur *astNode, segs []pathSeg, val *astNode, fullKey string) error {
	seg := segs[0]
	isLast := len(segs) == 1

	if !seg.isIndex {
		if cur.kind != kindObject {
			return fmt.Errorf("配置路径冲突「%s」：不能对非对象节点写入字段 %q", fullKey, seg.key)
		}
		if isLast {
			cur.setField(seg.key, val)
			return nil
		}
		nextNeedKind := kindObject
		if segs[1].isIndex {
			nextNeedKind = kindArray
		}
		child := cur.getField(seg.key)
		if child == nil {
			child = &astNode{kind: nextNeedKind}
			cur.setField(seg.key, child)
		} else if child.kind != nextNeedKind {
			return fmt.Errorf("配置路径冲突「%s」：节点 %q 既是值又是嵌套结构", fullKey, seg.key)
		}
		return assignPath(child, segs[1:], val, fullKey)
	}

	// 数组下标节点
	if cur.kind != kindArray {
		return fmt.Errorf("配置路径冲突「%s」：不能对非数组节点使用下标 [%d]", fullKey, seg.index)
	}
	if seg.index > 10000 {
		return fmt.Errorf("数组下标过大: [%d]", seg.index)
	}
	for len(cur.items) <= seg.index {
		cur.items = append(cur.items, &astNode{kind: kindNull})
	}
	if isLast {
		cur.items[seg.index] = val
		return nil
	}
	nextNeedKind := kindObject
	if segs[1].isIndex {
		nextNeedKind = kindArray
	}
	child := cur.items[seg.index]
	if child == nil || child.kind == kindNull {
		child = &astNode{kind: nextNeedKind}
		cur.items[seg.index] = child
	} else if child.kind != nextNeedKind {
		return fmt.Errorf("配置路径冲突「%s」：数组元素 [%d] 类型冲突", fullKey, seg.index)
	}
	return assignPath(child, segs[1:], val, fullKey)
}

func renderASTToProperties(root *astNode) (string, error) {
	if root == nil {
		return "", nil
	}
	if root.kind != kindObject {
		return "", errors.New("Properties 格式要求顶层必须是键值对象（不支持顶层数组或纯标量）")
	}
	var lines []string
	flattenASTToProperties(root, "", &lines)
	return strings.Join(lines, "\n"), nil
}

func escapePropValue(s string) string {
	r := strings.NewReplacer(
		`\`, `\\`,
		"\n", `\n`,
		"\r", `\r`,
		"\t", `\t`,
	)
	out := r.Replace(s)
	// Java .properties 规范：值前导空格需要转义，避免解析回读时被 TrimLeft 吞掉
	if strings.HasPrefix(out, " ") {
		out = `\` + out
	}
	return out
}

func formatPropKeyPart(prefix, key string) string {
	k := key
	if strings.ContainsAny(k, ".=:[] ") {
		k = "[" + k + "]"
	}
	if prefix == "" {
		return k
	}
	if strings.HasPrefix(k, "[") {
		return prefix + k
	}
	return prefix + "." + k
}

func flattenASTToProperties(n *astNode, prefix string, out *[]string) {
	if n == nil {
		if prefix != "" {
			*out = append(*out, prefix+"=")
		}
		return
	}
	switch n.kind {
	case kindNull:
		if prefix != "" {
			*out = append(*out, prefix+"=")
		}
	case kindBool:
		v := "false"
		if n.boolV {
			v = "true"
		}
		*out = append(*out, prefix+"="+v)
	case kindNumber:
		*out = append(*out, prefix+"="+n.raw)
	case kindString:
		*out = append(*out, prefix+"="+escapePropValue(n.raw))
	case kindArray:
		if len(n.items) == 0 && prefix != "" {
			*out = append(*out, prefix+"=")
			return
		}
		for i, item := range n.items {
			nextPrefix := fmt.Sprintf("%s[%d]", prefix, i)
			flattenASTToProperties(item, nextPrefix, out)
		}
	case kindObject:
		if len(n.fields) == 0 && prefix != "" {
			*out = append(*out, prefix+"=")
			return
		}
		for _, kv := range n.fields {
			nextPrefix := formatPropKeyPart(prefix, kv.key)
			flattenASTToProperties(kv.val, nextPrefix, out)
		}
	}
}
