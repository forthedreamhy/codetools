package crontool

import (
	"errors"
	"fmt"
	"sort"
	"strconv"
	"strings"
	"time"
)

// FieldBreakdown 表示单个 Cron 字段的中文释义。
type FieldBreakdown struct {
	Label   string `json:"label"`
	Raw     string `json:"raw"`
	Meaning string `json:"meaning"`
}

// NextRunItem 表示一次未来执行时间。
type NextRunItem struct {
	Index    int    `json:"index"`
	Time     string `json:"time"`
	Weekday  string `json:"weekday"`
	Relative string `json:"relative"`
}

// ParseResult 表示 Cron 表达式的完整解析结果。
type ParseResult struct {
	Expression string           `json:"expression"`
	Format     string           `json:"format"`
	Summary    string           `json:"summary"`
	Fields     []FieldBreakdown `json:"fields"`
	NextRuns   []NextRunItem    `json:"nextRuns"`
}

var (
	weekdayCN      = [...]string{"星期日", "星期一", "星期二", "星期三", "星期四", "星期五", "星期六"}
	weekdayShortCN = [...]string{"周日", "周一", "周二", "周三", "周四", "周五", "周六"}
	monthAliases   = map[string]int{
		"JAN": 1, "FEB": 2, "MAR": 3, "APR": 4, "MAY": 5, "JUN": 6,
		"JUL": 7, "AUG": 8, "SEP": 9, "OCT": 10, "NOV": 11, "DEC": 12,
	}
	dowAliases = map[string]int{
		"SUN": 0, "MON": 1, "TUE": 2, "WED": 3, "THU": 4, "FRI": 5, "SAT": 6,
	}
)

type fieldMatcher struct {
	raw         string
	any         bool
	question    bool
	values      map[int]bool
	sortedVals  []int
	lastDay     bool // 日字段 L
	lastWeekday bool // 日字段 LW（每月最后一个工作日）
	lastOffset  int  // L-n
	nearestWD   int  // nW (0 表示未启用)
	lastDOW     int  // nL (-1 表示未启用，0..6 表示周日..周六)
	nthDOW      int  // dow#nth (-1 表示未启用)
	nthOrder    int  // 1..5
}

func (m *fieldMatcher) has(v int) bool {
	if m.any || m.question {
		return true
	}
	return m.values[v]
}

type parsedCron struct {
	hasSeconds bool
	hasYear    bool
	quartzDOW  bool
	sec        *fieldMatcher
	min        *fieldMatcher
	hour       *fieldMatcher
	dom        *fieldMatcher
	month      *fieldMatcher
	dow        *fieldMatcher
	year       *fieldMatcher
}

// ParseAndPreview 解析 Cron 表达式，返回中文释义、字段拆解和接下来 count 次执行时间。
// dowMode: "standard" (0/7=周日, 1=周一..6=周六) | "quartz" (1=周日, 2=周一..7=周六)
func ParseAndPreview(expr, dowMode string, count int) (*ParseResult, error) {
	return ParseAndPreviewFrom(expr, dowMode, count, time.Now())
}

// ParseAndPreviewFrom 从指定基准时间 now 开始解析与计算未来执行时间。
func ParseAndPreviewFrom(expr, dowMode string, count int, now time.Time) (*ParseResult, error) {
	if count <= 0 {
		count = 5
	}
	if count > 20 {
		count = 20
	}

	raw := strings.TrimSpace(expr)
	if raw == "" {
		return nil, errors.New("Cron 表达式不能为空")
	}
	expanded := expandMacro(raw)
	parts := strings.Fields(expanded)
	quartzDOW := strings.EqualFold(strings.TrimSpace(dowMode), "quartz")

	pc := &parsedCron{quartzDOW: quartzDOW}
	var formatLabel string
	var secStr, minStr, hourStr, domStr, monthStr, dowStr, yearStr string

	switch len(parts) {
	case 5:
		formatLabel = "5 位标准 Cron（分 时 日 月 周）"
		pc.hasSeconds = false
		secStr = "0"
		minStr, hourStr, domStr, monthStr, dowStr = parts[0], parts[1], parts[2], parts[3], parts[4]
	case 6:
		formatLabel = "6 位 Cron（秒 分 时 日 月 周）"
		pc.hasSeconds = true
		secStr, minStr, hourStr, domStr, monthStr, dowStr = parts[0], parts[1], parts[2], parts[3], parts[4], parts[5]
	case 7:
		formatLabel = "7 位 Quartz Cron（秒 分 时 日 月 周 年）"
		pc.hasSeconds = true
		pc.hasYear = true
		secStr, minStr, hourStr, domStr, monthStr, dowStr, yearStr = parts[0], parts[1], parts[2], parts[3], parts[4], parts[5], parts[6]
	default:
		return nil, fmt.Errorf("Cron 字段数量应为 5、6 或 7 位，当前为 %d 位", len(parts))
	}

	var err error
	if pc.sec, err = parseNumericField(secStr, 0, 59, false, nil); err != nil {
		return nil, fmt.Errorf("秒字段「%s」不合法: %w", secStr, err)
	}
	if pc.min, err = parseNumericField(minStr, 0, 59, false, nil); err != nil {
		return nil, fmt.Errorf("分字段「%s」不合法: %w", minStr, err)
	}
	if pc.hour, err = parseNumericField(hourStr, 0, 23, false, nil); err != nil {
		return nil, fmt.Errorf("时字段「%s」不合法: %w", hourStr, err)
	}
	if pc.dom, err = parseDOMField(domStr); err != nil {
		return nil, fmt.Errorf("日字段「%s」不合法: %w", domStr, err)
	}
	if pc.month, err = parseNumericField(monthStr, 1, 12, false, monthAliases); err != nil {
		return nil, fmt.Errorf("月字段「%s」不合法: %w", monthStr, err)
	}
	if pc.dow, err = parseDOWField(dowStr, quartzDOW); err != nil {
		return nil, fmt.Errorf("周字段「%s」不合法: %w", dowStr, err)
	}
	if pc.hasYear {
		if pc.year, err = parseNumericField(yearStr, 1970, 2099, false, nil); err != nil {
			return nil, fmt.Errorf("年字段「%s」不合法: %w", yearStr, err)
		}
	}

	fields := buildFieldBreakdowns(pc, secStr, minStr, hourStr, domStr, monthStr, dowStr, yearStr)
	summary := buildChineseSummary(pc, secStr, minStr, hourStr, domStr, monthStr, dowStr, yearStr)
	nextTimes := computeNextRuns(pc, now, count)

	runs := make([]NextRunItem, 0, len(nextTimes))
	for i, nt := range nextTimes {
		runs = append(runs, NextRunItem{
			Index:    i + 1,
			Time:     nt.Format("2006-01-02 15:04:05"),
			Weekday:  weekdayCN[nt.Weekday()],
			Relative: formatRelativeDuration(nt.Sub(now)),
		})
	}

	return &ParseResult{
		Expression: raw,
		Format:     formatLabel,
		Summary:    summary,
		Fields:     fields,
		NextRuns:   runs,
	}, nil
}

func expandMacro(s string) string {
	switch strings.ToLower(s) {
	case "@yearly", "@annually":
		return "0 0 0 1 1 *"
	case "@monthly":
		return "0 0 0 1 * *"
	case "@weekly":
		return "0 0 0 * * SUN"
	case "@daily", "@midnight":
		return "0 0 0 * * *"
	case "@hourly":
		return "0 0 * * * *"
	default:
		return s
	}
}

func newMatcher(raw string) *fieldMatcher {
	return &fieldMatcher{
		raw:     raw,
		values:  make(map[int]bool),
		lastDOW: -1,
		nthDOW:  -1,
	}
}

func finalizeMatcher(m *fieldMatcher) *fieldMatcher {
	if len(m.values) > 0 {
		m.sortedVals = make([]int, 0, len(m.values))
		for k := range m.values {
			m.sortedVals = append(m.sortedVals, k)
		}
		sort.Ints(m.sortedVals)
	}
	return m
}

func parseTokenNum(tok string, minV, maxV int, aliases map[string]int) (int, error) {
	u := strings.ToUpper(strings.TrimSpace(tok))
	if aliases != nil {
		if v, ok := aliases[u]; ok {
			return v, nil
		}
	}
	v, err := strconv.Atoi(u)
	if err != nil {
		return 0, fmt.Errorf("无效数值 %q", tok)
	}
	if v < minV || v > maxV {
		return 0, fmt.Errorf("数值 %d 超出范围 [%d, %d]", v, minV, maxV)
	}
	return v, nil
}

func parseNumericField(raw string, minV, maxV int, allowQuestion bool, aliases map[string]int) (*fieldMatcher, error) {
	m := newMatcher(raw)
	s := strings.TrimSpace(raw)
	if s == "*" {
		m.any = true
		return m, nil
	}
	if allowQuestion && s == "?" {
		m.question = true
		return m, nil
	}

	segments := strings.Split(s, ",")
	for _, seg := range segments {
		seg = strings.TrimSpace(seg)
		if seg == "" {
			return nil, errors.New("包含空项")
		}
		if err := parseRangeOrStep(seg, minV, maxV, aliases, m.values); err != nil {
			return nil, err
		}
	}
	return finalizeMatcher(m), nil
}

func parseRangeOrStep(seg string, minV, maxV int, aliases map[string]int, out map[int]bool) error {
	step := 1
	rangePart := seg
	if strings.Contains(seg, "/") {
		sp := strings.Split(seg, "/")
		if len(sp) != 2 {
			return fmt.Errorf("步长语法错误: %q", seg)
		}
		rangePart = strings.TrimSpace(sp[0])
		st, err := strconv.Atoi(strings.TrimSpace(sp[1]))
		if err != nil || st <= 0 {
			return fmt.Errorf("步长必须为正整数: %q", sp[1])
		}
		step = st
	}

	var start, end int
	var err error
	if rangePart == "*" {
		start, end = minV, maxV
	} else if strings.Contains(rangePart, "-") {
		rp := strings.Split(rangePart, "-")
		if len(rp) != 2 {
			return fmt.Errorf("范围语法错误: %q", rangePart)
		}
		start, err = parseTokenNum(rp[0], minV, maxV, aliases)
		if err != nil {
			return err
		}
		end, err = parseTokenNum(rp[1], minV, maxV, aliases)
		if err != nil {
			return err
		}
		if start > end {
			return fmt.Errorf("起始值 %d 不能大于结束值 %d", start, end)
		}
	} else {
		start, err = parseTokenNum(rangePart, minV, maxV, aliases)
		if err != nil {
			return err
		}
		if strings.Contains(seg, "/") {
			end = maxV
		} else {
			end = start
		}
	}

	for v := start; v <= end; v += step {
		out[v] = true
	}
	return nil
}

func parseDOMField(raw string) (*fieldMatcher, error) {
	s := strings.ToUpper(strings.TrimSpace(raw))
	m := newMatcher(raw)
	if s == "*" {
		m.any = true
		return m, nil
	}
	if s == "?" {
		m.question = true
		return m, nil
	}
	if s == "L" {
		m.lastDay = true
		return m, nil
	}
	if s == "LW" {
		m.lastWeekday = true
		return m, nil
	}
	if strings.HasPrefix(s, "L-") {
		off, err := strconv.Atoi(strings.TrimPrefix(s, "L-"))
		if err != nil || off < 1 || off > 30 {
			return nil, fmt.Errorf("无效的倒数天数: %s", raw)
		}
		m.lastDay = true
		m.lastOffset = off
		return m, nil
	}
	if strings.HasSuffix(s, "W") && len(s) > 1 {
		day, err := strconv.Atoi(strings.TrimSuffix(s, "W"))
		if err != nil || day < 1 || day > 31 {
			return nil, fmt.Errorf("无效的工作日设置: %s", raw)
		}
		m.nearestWD = day
		return m, nil
	}
	return parseNumericField(raw, 1, 31, true, nil)
}

func parseDOWValue(tok string, quartzDOW bool) (int, error) {
	u := strings.ToUpper(strings.TrimSpace(tok))
	if v, ok := dowAliases[u]; ok {
		return v, nil
	}
	v, err := strconv.Atoi(u)
	if err != nil {
		return 0, fmt.Errorf("无效星期值 %q", tok)
	}
	if quartzDOW {
		// Quartz: 1=SUN(0), 2=MON(1), ..., 7=SAT(6)
		if v < 1 || v > 7 {
			return 0, fmt.Errorf("Quartz 星期值 %d 超出范围 [1, 7]", v)
		}
		return v - 1, nil
	}
	// Standard: 0 or 7=SUN(0), 1=MON..6=SAT
	if v < 0 || v > 7 {
		return 0, fmt.Errorf("星期值 %d 超出范围 [0, 7]", v)
	}
	if v == 7 {
		return 0, nil
	}
	return v, nil
}

func parseDOWField(raw string, quartzDOW bool) (*fieldMatcher, error) {
	s := strings.ToUpper(strings.TrimSpace(raw))
	m := newMatcher(raw)
	if s == "*" {
		m.any = true
		return m, nil
	}
	if s == "?" {
		m.question = true
		return m, nil
	}
	if s == "L" {
		// 单独 L 在 Quartz 周字段代表周六 (6)
		m.values[6] = true
		return finalizeMatcher(m), nil
	}
	if strings.HasSuffix(s, "L") && len(s) > 1 {
		v, err := parseDOWValue(strings.TrimSuffix(s, "L"), quartzDOW)
		if err != nil {
			return nil, err
		}
		m.lastDOW = v
		return m, nil
	}
	if strings.Contains(s, "#") {
		sp := strings.Split(s, "#")
		if len(sp) != 2 {
			return nil, fmt.Errorf("第 N 个星期语法错误: %s", raw)
		}
		dowVal, err := parseDOWValue(sp[0], quartzDOW)
		if err != nil {
			return nil, err
		}
		nth, err := strconv.Atoi(strings.TrimSpace(sp[1]))
		if err != nil || nth < 1 || nth > 5 {
			return nil, fmt.Errorf("周序号必须在 1-5 之间: %s", sp[1])
		}
		m.nthDOW = dowVal
		m.nthOrder = nth
		return m, nil
	}

	segments := strings.Split(s, ",")
	for _, seg := range segments {
		seg = strings.TrimSpace(seg)
		if seg == "" {
			return nil, errors.New("周字段包含空项")
		}
		step := 1
		rangePart := seg
		if strings.Contains(seg, "/") {
			sp := strings.Split(seg, "/")
			if len(sp) != 2 {
				return nil, fmt.Errorf("步长语法错误: %q", seg)
			}
			rangePart = strings.TrimSpace(sp[0])
			st, err := strconv.Atoi(strings.TrimSpace(sp[1]))
			if err != nil || st <= 0 {
				return nil, fmt.Errorf("步长必须为正整数: %q", sp[1])
			}
			step = st
		}

		if rangePart == "*" {
			for v := 0; v <= 6; v += step {
				m.values[v] = true
			}
		} else if strings.Contains(rangePart, "-") {
			rp := strings.Split(rangePart, "-")
			if len(rp) != 2 {
				return nil, fmt.Errorf("星期范围语法错误: %q", rangePart)
			}
			start, err := parseDOWValue(rp[0], quartzDOW)
			if err != nil {
				return nil, err
			}
			end, err := parseDOWValue(rp[1], quartzDOW)
			if err != nil {
				return nil, err
			}
			// 支持跨周范围如 FRI-MON 或 5-0
			cur := start
			for i := 0; i < 7; i++ {
				if i%step == 0 {
					m.values[cur] = true
				}
				if cur == end {
					break
				}
				cur = (cur + 1) % 7
			}
		} else {
			start, err := parseDOWValue(rangePart, quartzDOW)
			if err != nil {
				return nil, err
			}
			if strings.Contains(seg, "/") {
				for v := start; v <= 6; v += step {
					m.values[v] = true
				}
			} else {
				m.values[start] = true
			}
		}
	}
	return finalizeMatcher(m), nil
}

// ==================== 未来执行时间计算（跳跃推进） ====================

func daysInMonth(year int, month time.Month) int {
	return time.Date(year, month+1, 0, 0, 0, 0, 0, time.UTC).Day()
}

func matchDOM(m *fieldMatcher, t time.Time) bool {
	if m.any || m.question {
		return true
	}
	last := daysInMonth(t.Year(), t.Month())
	if m.lastWeekday {
		target := last
		cand := time.Date(t.Year(), t.Month(), target, 0, 0, 0, 0, t.Location())
		switch cand.Weekday() {
		case time.Saturday:
			target = last - 1
		case time.Sunday:
			target = last - 2
		}
		return t.Day() == target
	}
	if m.lastDay {
		target := last - m.lastOffset
		if target < 1 {
			target = 1
		}
		return t.Day() == target
	}
	if m.nearestWD > 0 {
		if m.nearestWD > last {
			return false
		}
		target := m.nearestWD
		cand := time.Date(t.Year(), t.Month(), target, 0, 0, 0, 0, t.Location())
		switch cand.Weekday() {
		case time.Saturday:
			if target == 1 {
				target = 3
			} else {
				target--
			}
		case time.Sunday:
			if target == last {
				target = last - 2
			} else {
				target++
			}
		}
		return t.Day() == target
	}
	return m.values[t.Day()]
}

func matchDOW(m *fieldMatcher, t time.Time) bool {
	if m.any || m.question {
		return true
	}
	wd := int(t.Weekday())
	if m.lastDOW >= 0 {
		if wd != m.lastDOW {
			return false
		}
		last := daysInMonth(t.Year(), t.Month())
		return t.Day()+7 > last
	}
	if m.nthDOW >= 0 {
		if wd != m.nthDOW {
			return false
		}
		order := (t.Day()-1)/7 + 1
		return order == m.nthOrder
	}
	return m.values[wd]
}

func matchDay(pc *parsedCron, t time.Time) bool {
	domRestricted := !pc.dom.any && !pc.dom.question
	dowRestricted := !pc.dow.any && !pc.dow.question
	if domRestricted && dowRestricted {
		// 传统 Cron 语义：日与周均指定具体条件时取并集（OR）
		return matchDOM(pc.dom, t) || matchDOW(pc.dow, t)
	}
	if domRestricted {
		return matchDOM(pc.dom, t)
	}
	if dowRestricted {
		return matchDOW(pc.dow, t)
	}
	return true
}

func computeNextRuns(pc *parsedCron, from time.Time, count int) []time.Time {
	loc := from.Location()
	t := from.Truncate(time.Second).Add(time.Second)
	if !pc.hasSeconds {
		if t.Second() != 0 {
			t = t.Truncate(time.Minute).Add(time.Minute)
		}
	}

	maxYear := from.Year() + 100
	if pc.hasYear && !pc.year.any && len(pc.year.sortedVals) > 0 {
		lastY := pc.year.sortedVals[len(pc.year.sortedVals)-1]
		if lastY > maxYear {
			maxYear = lastY
		}
	}

	results := make([]time.Time, 0, count)
	const maxSteps = 500000
	for steps := 0; steps < maxSteps && len(results) < count; steps++ {
		if t.Year() > maxYear {
			break
		}
		if pc.hasYear && !pc.year.has(t.Year()) {
			t = time.Date(t.Year()+1, 1, 1, 0, 0, 0, 0, loc)
			continue
		}
		if !pc.month.has(int(t.Month())) {
			t = time.Date(t.Year(), t.Month()+1, 1, 0, 0, 0, 0, loc)
			continue
		}
		if !matchDay(pc, t) {
			t = time.Date(t.Year(), t.Month(), t.Day()+1, 0, 0, 0, 0, loc)
			continue
		}
		if !pc.hour.has(t.Hour()) {
			t = time.Date(t.Year(), t.Month(), t.Day(), t.Hour()+1, 0, 0, 0, loc)
			continue
		}
		if !pc.min.has(t.Minute()) {
			t = time.Date(t.Year(), t.Month(), t.Day(), t.Hour(), t.Minute()+1, 0, 0, loc)
			continue
		}
		if !pc.sec.has(t.Second()) {
			t = t.Add(time.Second)
			continue
		}

		results = append(results, t)
		if pc.hasSeconds {
			t = t.Add(time.Second)
		} else {
			t = t.Add(time.Minute)
		}
	}
	return results
}

func formatRelativeDuration(d time.Duration) string {
	if d < 0 {
		return "即将执行"
	}
	totalSec := int64(d.Seconds())
	if totalSec < 60 {
		return fmt.Sprintf("%d 秒后", totalSec)
	}
	days := totalSec / 86400
	hours := (totalSec % 86400) / 3600
	mins := (totalSec % 3600) / 60
	secs := totalSec % 60
	if days > 0 {
		if hours > 0 {
			return fmt.Sprintf("%d 天 %d 小时后", days, hours)
		}
		return fmt.Sprintf("%d 天后", days)
	}
	if hours > 0 {
		if mins > 0 {
			return fmt.Sprintf("%d 小时 %d 分钟后", hours, mins)
		}
		return fmt.Sprintf("%d 小时后", hours)
	}
	if secs > 0 {
		return fmt.Sprintf("%d 分 %d 秒后", mins, secs)
	}
	return fmt.Sprintf("%d 分钟后", mins)
}

// ==================== 中文自然语言翻译 ====================

func describeSimpleNumeric(raw, unit string, suffix string) string {
	s := strings.TrimSpace(raw)
	if s == "*" {
		return "每" + unit
	}
	if s == "?" {
		return "不指定"
	}
	if strings.HasPrefix(s, "*/") {
		return fmt.Sprintf("每隔 %s %s", strings.TrimPrefix(s, "*/"), unit)
	}
	if !strings.Contains(s, ",") {
		if strings.Contains(s, "/") {
			sp := strings.Split(s, "/")
			if strings.Contains(sp[0], "-") {
				return fmt.Sprintf("在 %s 范围内每隔 %s %s", sp[0], sp[1], unit)
			}
			return fmt.Sprintf("从第 %s %s开始，每隔 %s %s", sp[0], unit, sp[1], unit)
		}
		if strings.Contains(s, "-") {
			sp := strings.Split(s, "-")
			return fmt.Sprintf("第 %s 至 %s %s", sp[0], sp[1], suffix)
		}
		return fmt.Sprintf("第 %s %s", s, suffix)
	}
	return fmt.Sprintf("第 %s %s", strings.ReplaceAll(s, ",", "、"), suffix)
}

func describeDOM(m *fieldMatcher) string {
	s := strings.ToUpper(strings.TrimSpace(m.raw))
	if m.any {
		return "每天"
	}
	if m.question {
		return "不指定"
	}
	if s == "L" {
		return "每月最后一天"
	}
	if s == "LW" {
		return "每月最后一个工作日"
	}
	if m.lastDay && m.lastOffset > 0 {
		return fmt.Sprintf("每月倒数第 %d 天", m.lastOffset+1)
	}
	if m.nearestWD > 0 {
		return fmt.Sprintf("每月最接近 %d 日的工作日", m.nearestWD)
	}
	if strings.HasPrefix(s, "*/") {
		return fmt.Sprintf("每隔 %s 天", strings.TrimPrefix(s, "*/"))
	}
	if !strings.Contains(s, ",") && !strings.Contains(s, "/") {
		if strings.Contains(s, "-") {
			sp := strings.Split(s, "-")
			return fmt.Sprintf("每月 %s 至 %s 日", sp[0], sp[1])
		}
		return fmt.Sprintf("每月 %s 日", s)
	}
	return fmt.Sprintf("每月 %s 日", strings.ReplaceAll(s, ",", "、"))
}

func describeDOW(m *fieldMatcher, quartzDOW bool) string {
	if m.any {
		return "每天（不限星期）"
	}
	if m.question {
		return "不指定"
	}
	if m.lastDOW >= 0 {
		return fmt.Sprintf("每月最后一个%s", weekdayCN[m.lastDOW])
	}
	if m.nthDOW >= 0 {
		return fmt.Sprintf("每月第 %d 个%s", m.nthOrder, weekdayCN[m.nthDOW])
	}
	if len(m.sortedVals) == 5 && !m.values[0] && !m.values[6] {
		return "每周一至周五（工作日）"
	}
	if len(m.sortedVals) == 2 && m.values[0] && m.values[6] {
		return "每周末（周六、周日）"
	}
	names := make([]string, 0, len(m.sortedVals))
	for _, v := range m.sortedVals {
		names = append(names, weekdayShortCN[v])
	}
	label := "每" + strings.Join(names, "、")
	if quartzDOW {
		label += "（Quartz周规则）"
	}
	return label
}

func buildFieldBreakdowns(pc *parsedCron, secStr, minStr, hourStr, domStr, monthStr, dowStr, yearStr string) []FieldBreakdown {
	out := make([]FieldBreakdown, 0, 7)
	if pc.hasSeconds {
		out = append(out, FieldBreakdown{Label: "秒", Raw: secStr, Meaning: describeSimpleNumeric(secStr, "秒", "秒")})
	}
	out = append(out,
		FieldBreakdown{Label: "分", Raw: minStr, Meaning: describeSimpleNumeric(minStr, "分钟", "分")},
		FieldBreakdown{Label: "时", Raw: hourStr, Meaning: describeSimpleNumeric(hourStr, "小时", "点")},
		FieldBreakdown{Label: "日", Raw: domStr, Meaning: describeDOM(pc.dom)},
		FieldBreakdown{Label: "月", Raw: monthStr, Meaning: describeSimpleNumeric(monthStr, "个月", "月")},
		FieldBreakdown{Label: "周", Raw: dowStr, Meaning: describeDOW(pc.dow, pc.quartzDOW)},
	)
	if pc.hasYear {
		out = append(out, FieldBreakdown{Label: "年", Raw: yearStr, Meaning: describeSimpleNumeric(yearStr, "年", "年")})
	}
	return out
}

func isSingleFixed(m *fieldMatcher) (int, bool) {
	if !m.any && !m.question && len(m.sortedVals) == 1 {
		return m.sortedVals[0], true
	}
	return 0, false
}

func buildChineseSummary(pc *parsedCron, secStr, minStr, hourStr, domStr, monthStr, dowStr, yearStr string) string {
	var parts []string

	// 1. 年
	if pc.hasYear && !pc.year.any {
		parts = append(parts, describeSimpleNumeric(yearStr, "年", "年"))
	}

	// 2. 月
	if !pc.month.any {
		if mVal, ok := isSingleFixed(pc.month); ok {
			parts = append(parts, fmt.Sprintf("每年 %d 月", mVal))
		} else {
			parts = append(parts, describeSimpleNumeric(monthStr, "个月", "月"))
		}
	}

	// 3. 日 / 周
	domRestricted := !pc.dom.any && !pc.dom.question
	dowRestricted := !pc.dow.any && !pc.dow.question
	switch {
	case domRestricted && dowRestricted:
		parts = append(parts, fmt.Sprintf("(%s 或 %s)", describeDOM(pc.dom), describeDOW(pc.dow, pc.quartzDOW)))
	case domRestricted:
		parts = append(parts, describeDOM(pc.dom))
	case dowRestricted:
		parts = append(parts, describeDOW(pc.dow, pc.quartzDOW))
	default:
		if len(parts) == 0 {
			// 若只有分/秒频次且小时为 *，避免说“每天每5分钟”显得啰嗦
			if !pc.hour.any {
				parts = append(parts, "每天")
			}
		} else {
			parts = append(parts, "每天")
		}
	}

	// 4. 时:分:秒 精细组合
	hFixed, hOk := isSingleFixed(pc.hour)
	mFixed, mOk := isSingleFixed(pc.min)
	sFixed, sOk := isSingleFixed(pc.sec)

	if hOk && mOk && sOk {
		if len(parts) == 0 {
			parts = append(parts, "每天")
		}
		if pc.hasSeconds {
			parts = append(parts, fmt.Sprintf("%02d:%02d:%02d", hFixed, mFixed, sFixed))
		} else {
			parts = append(parts, fmt.Sprintf("%02d:%02d", hFixed, mFixed))
		}
	} else {
		if !pc.hour.any {
			parts = append(parts, describeSimpleNumeric(hourStr, "小时", "点"))
		} else if len(parts) > 0 && (mOk || !pc.min.any) {
			parts = append(parts, "每小时")
		}

		if pc.min.any && (!pc.hasSeconds || sOk) {
			if pc.hour.any && len(parts) == 0 {
				parts = append(parts, "每分钟")
			} else {
				parts = append(parts, "每分钟")
			}
			if pc.hasSeconds && sOk && sFixed != 0 {
				parts = append(parts, fmt.Sprintf("第 %d 秒", sFixed))
			}
		} else if !pc.min.any {
			if pc.hour.any && len(parts) == 0 && strings.HasPrefix(strings.TrimSpace(minStr), "*/") {
				parts = append(parts, fmt.Sprintf("每隔 %s 分钟", strings.TrimPrefix(strings.TrimSpace(minStr), "*/")))
			} else if pc.hour.any && len(parts) == 0 && mOk {
				parts = append(parts, fmt.Sprintf("每小时第 %02d 分", mFixed))
			} else {
				parts = append(parts, describeSimpleNumeric(minStr, "分钟", "分"))
			}
			if pc.hasSeconds && !pc.sec.any && !(sOk && sFixed == 0) {
				parts = append(parts, describeSimpleNumeric(secStr, "秒", "秒"))
			} else if pc.hasSeconds && pc.sec.any {
				parts = append(parts, "每秒")
			}
		} else if pc.hasSeconds {
			if pc.sec.any {
				parts = append(parts, "每秒")
			} else {
				parts = append(parts, describeSimpleNumeric(secStr, "秒", "秒"))
			}
		}
	}

	return strings.Join(parts, " ") + " 执行"
}
