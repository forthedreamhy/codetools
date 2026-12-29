package regextool

import (
	"errors"
	"fmt"
	"regexp"
	"strings"
	"unicode/utf8"
)

// MatchGroup 表示单个捕获组的信息。
type MatchGroup struct {
	Index int    `json:"index"`
	Name  string `json:"name,omitempty"`
	Value string `json:"value"`
	Start int    `json:"start"` // UTF-16 码元偏移，-1 表示未参与匹配
	End   int    `json:"end"`
}

// MatchItem 表示一次完整匹配及其所有捕获组。
type MatchItem struct {
	Index  int          `json:"index"`
	Value  string       `json:"value"`
	Start  int          `json:"start"` // UTF-16 码元偏移（与浏览器 JS string.slice 对齐）
	End    int          `json:"end"`
	Groups []MatchGroup `json:"groups"`
}

// TestResult 表示正则测试结果（Go RE2 引擎）。
type TestResult struct {
	Engine     string      `json:"engine"`
	MatchCount int         `json:"matchCount"`
	Truncated  bool        `json:"truncated"`
	Matches    []MatchItem `json:"matches"`
	Replaced   string      `json:"replaced"`
}

// Test 使用 Go RE2 引擎执行正则匹配与替换。
// flags 支持: g (全局匹配), i (忽略大小写), m (多行 ^/$), s (单行点号匹配换行)。
func Test(pattern, flags, text, replacement string) (*TestResult, error) {
	if pattern == "" {
		return nil, errors.New("正则表达式不能为空")
	}

	global := false
	var flagPrefix strings.Builder
	for _, r := range flags {
		switch r {
		case 'g':
			global = true
		case 'i', 'm', 's':
			flagPrefix.WriteRune(r)
		case 'u':
			// Go regexp 默认按 UTF-8 处理
		default:
			return nil, fmt.Errorf("Go RE2 引擎不支持修饰符：%c", r)
		}
	}

	compiledPattern := pattern
	if flagPrefix.Len() > 0 {
		compiledPattern = "(?" + flagPrefix.String() + ")" + pattern
	}

	re, err := regexp.Compile(compiledPattern)
	if err != nil {
		return nil, fmt.Errorf("正则表达式语法错误（Go RE2）：%s", err.Error())
	}

	// 建立 byte offset -> UTF-16 code unit offset 映射，方便前端直接按 JS string index 高亮
	utf16Offsets := buildUTF16OffsetTable(text)
	subexpNames := re.SubexpNames()

	const maxMatches = 2000
	var allLocs [][]int
	truncated := false
	if global {
		allLocs = re.FindAllStringSubmatchIndex(text, maxMatches+1)
		if len(allLocs) > maxMatches {
			truncated = true
			allLocs = allLocs[:maxMatches]
		}
	} else {
		if loc := re.FindStringSubmatchIndex(text); loc != nil {
			allLocs = [][]int{loc}
		}
	}

	matches := make([]MatchItem, 0, len(allLocs))
	for idx, loc := range allLocs {
		fullStart, fullEnd := loc[0], loc[1]
		item := MatchItem{
			Index: idx + 1,
			Value: text[fullStart:fullEnd],
			Start: utf16Offsets[fullStart],
			End:   utf16Offsets[fullEnd],
		}
		for g := 1; g < len(loc)/2; g++ {
			gs, ge := loc[2*g], loc[2*g+1]
			grp := MatchGroup{
				Index: g,
				Start: -1,
				End:   -1,
			}
			if g < len(subexpNames) {
				grp.Name = subexpNames[g]
			}
			if gs >= 0 && ge >= 0 {
				grp.Value = text[gs:ge]
				grp.Start = utf16Offsets[gs]
				grp.End = utf16Offsets[ge]
			}
			item.Groups = append(item.Groups, grp)
		}
		matches = append(matches, item)
	}

	replaced := text
	if global {
		replaced = re.ReplaceAllString(text, replacement)
	} else if len(allLocs) > 0 {
		loc := allLocs[0]
		expanded := re.ExpandString(nil, replacement, text, loc)
		replaced = text[:loc[0]] + string(expanded) + text[loc[1]:]
	}

	return &TestResult{
		Engine:     "go-re2",
		MatchCount: len(matches),
		Truncated:  truncated,
		Matches:    matches,
		Replaced:   replaced,
	}, nil
}

// buildUTF16OffsetTable 计算每个 UTF-8 字节位置对应的 UTF-16 码元索引，与浏览器 JS string.slice 对齐。
func buildUTF16OffsetTable(s string) []int {
	tbl := make([]int, len(s)+1)
	u16 := 0
	for i := 0; i < len(s); {
		r, size := utf8.DecodeRuneInString(s[i:])
		for k := 0; k < size; k++ {
			tbl[i+k] = u16
		}
		if r > 0xFFFF {
			u16 += 2
		} else {
			u16++
		}
		i += size
	}
	tbl[len(s)] = u16
	return tbl
}
