package unitconv

import (
	"errors"
	"fmt"
	"math/big"
	"strings"
)

const base62Alphabet = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz"

// RadixItem 表示一种目标进制的转换结果。
type RadixItem struct {
	Base    int    `json:"base"`
	Label   string `json:"label"`
	Value   string `json:"value"`
	Grouped string `json:"grouped,omitempty"`
}

// RadixResult 表示进制换算全部结果。
type RadixResult struct {
	FromBase   int         `json:"fromBase"`
	Negative   bool        `json:"negative"`
	BitLength  int         `json:"bitLength"`
	ByteLength int         `json:"byteLength"`
	Items      []RadixItem `json:"items"`
}

// ConvertRadix 将任意精度整数（支持 2/8/10/16/32/36/62 进制）转换为全部常用进制。
func ConvertRadix(input string, fromBase int) (*RadixResult, error) {
	raw := strings.TrimSpace(input)
	if raw == "" {
		return nil, errors.New("请输入待转换的数值")
	}

	// 允许去掉空格、下划线、逗号等可读分隔符
	cleaned := strings.NewReplacer(" ", "", "_", "", ",", "").Replace(raw)
	if len(cleaned) > 4096 {
		return nil, errors.New("输入长度超出限制（最多支持 4096 位字符）")
	}
	negative := false
	if strings.HasPrefix(cleaned, "-") {
		negative = true
		cleaned = cleaned[1:]
	} else if strings.HasPrefix(cleaned, "+") {
		cleaned = cleaned[1:]
	}

	// 单次剥离常见进制前缀（避免重复剥离如 0x0Xff）
	switch fromBase {
	case 2:
		if strings.HasPrefix(cleaned, "0b") || strings.HasPrefix(cleaned, "0B") {
			cleaned = cleaned[2:]
		}
	case 8:
		if strings.HasPrefix(cleaned, "0o") || strings.HasPrefix(cleaned, "0O") {
			cleaned = cleaned[2:]
		}
	case 16:
		if strings.HasPrefix(cleaned, "0x") || strings.HasPrefix(cleaned, "0X") {
			cleaned = cleaned[2:]
		}
	}

	if cleaned == "" {
		return nil, errors.New("请输入有效的数字内容")
	}

	val, err := parseBigIntWithBase(cleaned, fromBase)
	if err != nil {
		return nil, err
	}
	if negative && val.Sign() != 0 {
		val.Neg(val)
	}

	absVal := new(big.Int).Abs(val)
	bitLen := absVal.BitLen()
	if bitLen == 0 {
		bitLen = 1
	}
	byteLen := (bitLen + 7) / 8

	signPrefix := ""
	if val.Sign() < 0 {
		signPrefix = "-"
	}

	binStr := absVal.Text(2)
	octStr := absVal.Text(8)
	decStr := absVal.Text(10)
	hexLower := absVal.Text(16)
	hexUpper := strings.ToUpper(hexLower)
	b32Str := strings.ToUpper(absVal.Text(32))
	b36Str := strings.ToUpper(absVal.Text(36))
	b62Str := encodeBase62(absVal)

	items := []RadixItem{
		{Base: 2, Label: "二进制 (BIN)", Value: signPrefix + binStr, Grouped: signPrefix + groupFromRight(binStr, 4, " ")},
		{Base: 8, Label: "八进制 (OCT)", Value: signPrefix + octStr},
		{Base: 10, Label: "十进制 (DEC)", Value: signPrefix + decStr, Grouped: signPrefix + groupFromRight(decStr, 3, ",")},
		{Base: 16, Label: "十六进制大写 (HEX)", Value: signPrefix + hexUpper, Grouped: signPrefix + "0x" + hexUpper},
		{Base: 16, Label: "十六进制小写 (hex)", Value: signPrefix + hexLower, Grouped: signPrefix + "0x" + hexLower},
		{Base: 32, Label: "32 进制 (Base32)", Value: signPrefix + b32Str},
		{Base: 36, Label: "36 进制 (Base36)", Value: signPrefix + b36Str},
		{Base: 62, Label: "62 进制 (0-9A-Za-z)", Value: signPrefix + b62Str},
	}

	return &RadixResult{
		FromBase:   fromBase,
		Negative:   val.Sign() < 0,
		BitLength:  bitLen,
		ByteLength: byteLen,
		Items:      items,
	}, nil
}

func parseBigIntWithBase(s string, base int) (*big.Int, error) {
	switch base {
	case 2, 8, 10, 16, 32, 36:
		v, ok := new(big.Int).SetString(s, base)
		if !ok {
			return nil, fmt.Errorf("输入内容不是合法的 %d 进制数", base)
		}
		return v, nil
	case 62:
		return decodeBase62(s)
	default:
		return nil, fmt.Errorf("不支持的进制：%d（支持 2 / 8 / 10 / 16 / 32 / 36 / 62）", base)
	}
}

func decodeBase62(s string) (*big.Int, error) {
	res := big.NewInt(0)
	base := big.NewInt(62)
	for i := 0; i < len(s); i++ {
		idx := strings.IndexByte(base62Alphabet, s[i])
		if idx < 0 {
			return nil, fmt.Errorf("62 进制包含非法字符：%c（仅允许 0-9、A-Z、a-z）", s[i])
		}
		res.Mul(res, base)
		res.Add(res, big.NewInt(int64(idx)))
	}
	return res, nil
}

func encodeBase62(v *big.Int) string {
	if v.Sign() == 0 {
		return "0"
	}
	tmp := new(big.Int).Set(v)
	base := big.NewInt(62)
	rem := new(big.Int)
	var chars []byte
	for tmp.Sign() > 0 {
		tmp.QuoRem(tmp, base, rem)
		chars = append(chars, base62Alphabet[rem.Int64()])
	}
	for i, j := 0, len(chars)-1; i < j; i, j = i+1, j-1 {
		chars[i], chars[j] = chars[j], chars[i]
	}
	return string(chars)
}

func groupFromRight(s string, size int, sep string) string {
	if len(s) <= size {
		return s
	}
	var parts []string
	rem := len(s) % size
	if rem > 0 {
		parts = append(parts, s[:rem])
	}
	for i := rem; i < len(s); i += size {
		parts = append(parts, s[i:i+size])
	}
	return strings.Join(parts, sep)
}

// ==================== 字节单位换算 ====================

// ByteUnitItem 表示单个单位的换算值。
type ByteUnitItem struct {
	Unit  string `json:"unit"`
	Label string `json:"label"`
	Group string `json:"group"` // bit | iec | si
	Value string `json:"value"`
}

// ByteUnitResult 表示完整的字节单位换算表。
type ByteUnitResult struct {
	InputValue string         `json:"inputValue"`
	InputUnit  string         `json:"inputUnit"`
	HumanIEC   string         `json:"humanIEC"`
	HumanSI    string         `json:"humanSI"`
	TotalBytes string         `json:"totalBytes"`
	TotalBits  string         `json:"totalBits"`
	Items      []ByteUnitItem `json:"items"`
}

type unitDef struct {
	unit  string
	label string
	group string
	bits  *big.Int // 1 个该单位等于多少 bit
}

func buildUnitDefs() []unitDef {
	pow := func(base, exp int64) *big.Int {
		return new(big.Int).Exp(big.NewInt(base), big.NewInt(exp), nil)
	}
	mul8 := func(n *big.Int) *big.Int {
		return new(big.Int).Mul(n, big.NewInt(8))
	}
	return []unitDef{
		// 比特类
		{unit: "bit", label: "比特 (bit)", group: "bit", bits: big.NewInt(1)},
		{unit: "Kbit", label: "千比特 (Kbit / Kb)", group: "bit", bits: pow(1000, 1)},
		{unit: "Mbit", label: "兆比特 (Mbit / Mb)", group: "bit", bits: pow(1000, 2)},
		{unit: "Gbit", label: "吉比特 (Gbit / Gb)", group: "bit", bits: pow(1000, 3)},
		{unit: "Tbit", label: "太比特 (Tbit / Tb)", group: "bit", bits: pow(1000, 4)},
		// 字节与二进制 IEC (1024 制)
		{unit: "B", label: "字节 (Byte)", group: "iec", bits: big.NewInt(8)},
		{unit: "KiB", label: "KiB (1024 B)", group: "iec", bits: mul8(pow(1024, 1))},
		{unit: "MiB", label: "MiB (1024² B)", group: "iec", bits: mul8(pow(1024, 2))},
		{unit: "GiB", label: "GiB (1024³ B)", group: "iec", bits: mul8(pow(1024, 3))},
		{unit: "TiB", label: "TiB (1024⁴ B)", group: "iec", bits: mul8(pow(1024, 4))},
		{unit: "PiB", label: "PiB (1024⁵ B)", group: "iec", bits: mul8(pow(1024, 5))},
		// 十进制 SI (1000 制)
		{unit: "KB", label: "KB (1000 B)", group: "si", bits: mul8(pow(1000, 1))},
		{unit: "MB", label: "MB (1000² B)", group: "si", bits: mul8(pow(1000, 2))},
		{unit: "GB", label: "GB (1000³ B)", group: "si", bits: mul8(pow(1000, 3))},
		{unit: "TB", label: "TB (1000⁴ B)", group: "si", bits: mul8(pow(1000, 4))},
		{unit: "PB", label: "PB (1000⁵ B)", group: "si", bits: mul8(pow(1000, 5))},
	}
}

// ConvertBytes 使用高精度有理数进行 bit / Byte / IEC(1024) / SI(1000) 全量换算。
func ConvertBytes(valueStr, unit string) (*ByteUnitResult, error) {
	cleaned := strings.NewReplacer(" ", "", "_", "", ",", "").Replace(strings.TrimSpace(valueStr))
	if cleaned == "" {
		return nil, errors.New("请输入待换算的数值")
	}
	if len(cleaned) > 128 {
		return nil, errors.New("输入数值过长（最多 128 位字符）")
	}
	if strings.Contains(cleaned, "/") {
		return nil, errors.New("请输入十进制整数或小数（不支持分数格式）")
	}
	// 防护：限制科学计数法指数范围，避免 big.Rat 分配超大整数引发 OOM
	if idx := strings.IndexAny(cleaned, "eE"); idx >= 0 {
		expPart := cleaned[idx+1:]
		if len(expPart) == 0 || len(expPart) > 6 {
			return nil, errors.New("科学计数法指数超出合理范围（允许 -1000 至 1000）")
		}
		expVal, ok := new(big.Int).SetString(expPart, 10)
		if !ok || expVal.Cmp(big.NewInt(1000)) > 0 || expVal.Cmp(big.NewInt(-1000)) < 0 {
			return nil, errors.New("科学计数法指数超出合理范围（允许 -1000 至 1000）")
		}
	}

	inputRat, ok := new(big.Rat).SetString(cleaned)
	if !ok {
		return nil, errors.New("请输入合法的数字（支持整数与小数）")
	}
	if inputRat.Sign() < 0 {
		return nil, errors.New("存储容量数值不能为负数")
	}

	defs := buildUnitDefs()
	srcDef := resolveByteUnit(defs, strings.TrimSpace(unit))
	if srcDef == nil {
		return nil, fmt.Errorf("不支持的单位：%s", unit)
	}

	// 总比特数 = inputRat * srcDef.bits
	totalBits := new(big.Rat).Mul(inputRat, new(big.Rat).SetInt(srcDef.bits))
	totalBytes := new(big.Rat).Quo(totalBits, big.NewRat(8, 1))

	items := make([]ByteUnitItem, 0, len(defs))
	for _, d := range defs {
		val := new(big.Rat).Quo(totalBits, new(big.Rat).SetInt(d.bits))
		items = append(items, ByteUnitItem{
			Unit:  d.unit,
			Label: d.label,
			Group: d.group,
			Value: formatRat(val, 8),
		})
	}

	return &ByteUnitResult{
		InputValue: cleaned,
		InputUnit:  srcDef.unit,
		HumanIEC:   formatHumanBytes(totalBytes, 1024, []string{"B", "KiB", "MiB", "GiB", "TiB", "PiB"}),
		HumanSI:    formatHumanBytes(totalBytes, 1000, []string{"B", "KB", "MB", "GB", "TB", "PB"}),
		TotalBytes: formatRat(totalBytes, 6),
		TotalBits:  formatRat(totalBits, 6),
		Items:      items,
	}, nil
}

func formatHumanBytes(bytesRat *big.Rat, step int64, units []string) string {
	cur := new(big.Rat).Set(bytesRat)
	divisor := big.NewRat(step, 1)
	idx := 0
	for idx < len(units)-1 && cur.Cmp(divisor) >= 0 {
		cur.Quo(cur, divisor)
		idx++
	}
	return formatRat(cur, 4) + " " + units[idx]
}

func formatRat(r *big.Rat, maxDecimals int) string {
	if r.Sign() == 0 {
		return "0"
	}
	if r.IsInt() {
		return r.Num().String()
	}
	s := r.FloatString(maxDecimals)
	if strings.Contains(s, ".") {
		s = strings.TrimRight(s, "0")
		s = strings.TrimRight(s, ".")
	}
	// 极小正数防止四舍五入显示成 "0"
	if s == "0" && r.Sign() > 0 {
		f, _ := r.Float64()
		if f == 0 {
			return "< 1e-300"
		}
		return fmt.Sprintf("%.6e", f)
	}
	return s
}

// resolveByteUnit 优先按区分大小写精确匹配，避免 Kb(比特) 误匹配 KB(字节) 造成 8 倍错误。
func resolveByteUnit(defs []unitDef, u string) *unitDef {
	if u == "" {
		return nil
	}
	// 1. 精确区分大小写匹配
	for i := range defs {
		if defs[i].unit == u {
			return &defs[i]
		}
	}
	// 2. 明确区分大小写的常见简写别名（小写 b 表示比特）
	aliases := map[string]string{
		"b":  "bit",
		"Kb": "Kbit", "kb": "Kbit", "kbit": "Kbit",
		"Mb": "Mbit", "mb": "Mbit", "mbit": "Mbit",
		"Gb": "Gbit", "gb": "Gbit", "gbit": "Gbit",
		"Tb": "Tbit", "tb": "Tbit", "tbit": "Tbit",
		"Byte": "B", "byte": "B", "bytes": "B",
		"kib": "KiB", "mib": "MiB", "gib": "GiB", "tib": "TiB", "pib": "PiB",
	}
	if target, ok := aliases[u]; ok {
		for i := range defs {
			if defs[i].unit == target {
				return &defs[i]
			}
		}
	}
	// 3. 其余非歧义形式做忽略大小写回退
	for i := range defs {
		if strings.EqualFold(defs[i].unit, u) {
			return &defs[i]
		}
	}
	return nil
}
