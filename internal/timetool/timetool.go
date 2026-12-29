package timetool

import (
	"errors"
	"fmt"
	"math/big"
	"strconv"
	"strings"
	"time"
	_ "time/tzdata"
)

// TimestampToTimeResult 表示 Unix 时间戳转时间的结果。
type TimestampToTimeResult struct {
	Formatted   string `json:"formatted"`
	FormattedMs string `json:"formattedMs"`
	ISO8601     string `json:"iso8601"`
	Weekday     string `json:"weekday"`
	Timezone    string `json:"timezone"`
	Seconds     int64  `json:"seconds"`
	Millis      int64  `json:"millis"`
}

// TimeToTimestampResult 表示时间字符串转 Unix 时间戳的结果。
type TimeToTimestampResult struct {
	Value     string `json:"value"`
	Unit      string `json:"unit"`
	Seconds   int64  `json:"seconds"`
	Millis    int64  `json:"millis"`
	Micros    int64  `json:"micros"`
	Nanos     string `json:"nanos"`
	Formatted string `json:"formatted"`
	Timezone  string `json:"timezone"`
}

// CommonTimestampItem 表示常用零点时间戳表格中的一行。
type CommonTimestampItem struct {
	Name      string `json:"name"`
	Formatted string `json:"formatted"`
	Seconds   int64  `json:"seconds"`
	Millis    int64  `json:"millis"`
}

var weekdayCN = [...]string{"星期日", "星期一", "星期二", "星期三", "星期四", "星期五", "星期六"}

func resolveLocation(tz string) (*time.Location, string, error) {
	switch strings.ToUpper(strings.TrimSpace(tz)) {
	case "", "LOCAL":
		loc := time.Local
		_, offset := time.Now().In(loc).Zone()
		return loc, formatOffsetLabel(offset), nil
	case "UTC", "GMT":
		return time.UTC, "UTC+00:00", nil
	default:
		loc, err := time.LoadLocation(tz)
		if err != nil {
			return nil, "", fmt.Errorf("不支持的时区: %s", tz)
		}
		_, offset := time.Now().In(loc).Zone()
		return loc, formatOffsetLabel(offset), nil
	}
}

func formatOffsetLabel(offsetSec int) string {
	sign := "+"
	if offsetSec < 0 {
		sign = "-"
		offsetSec = -offsetSec
	}
	h := offsetSec / 3600
	m := (offsetSec % 3600) / 60
	return fmt.Sprintf("UTC%s%02d:%02d", sign, h, m)
}

// TimestampToTime 将 Unix 时间戳转换为格式化时间。
// unit: "s" | "ms" | "us" | "ns"
func TimestampToTime(tsStr, unit, tz string) (*TimestampToTimeResult, error) {
	raw := strings.TrimSpace(tsStr)
	if raw == "" {
		return nil, errors.New("时间戳不能为空")
	}
	val, err := strconv.ParseInt(raw, 10, 64)
	if err != nil {
		return nil, fmt.Errorf("不合法的时间戳整数: %s", raw)
	}
	loc, _, err := resolveLocation(tz)
	if err != nil {
		return nil, err
	}

	var t time.Time
	normalizedUnit := strings.ToLower(strings.TrimSpace(unit))
	switch normalizedUnit {
	case "", "s", "sec", "second":
		normalizedUnit = "s"
		t = time.Unix(val, 0)
	case "ms", "milli", "millisecond":
		normalizedUnit = "ms"
		t = time.UnixMilli(val)
	case "us", "μs", "micro", "microsecond":
		normalizedUnit = "us"
		t = time.UnixMicro(val)
	case "ns", "nano", "nanosecond":
		normalizedUnit = "ns"
		t = time.Unix(0, val)
	default:
		return nil, fmt.Errorf("不支持的时间戳单位: %s", unit)
	}
	t = t.In(loc)
	_, offset := t.Zone()

	formattedSub := t.Format("2006-01-02 15:04:05.000")
	iso := t.Format(time.RFC3339)
	switch normalizedUnit {
	case "us":
		formattedSub = t.Format("2006-01-02 15:04:05.000000")
		iso = t.Format(time.RFC3339Nano)
	case "ns":
		formattedSub = t.Format("2006-01-02 15:04:05.000000000")
		iso = t.Format(time.RFC3339Nano)
	}

	return &TimestampToTimeResult{
		Formatted:   t.Format("2006-01-02 15:04:05"),
		FormattedMs: formattedSub,
		ISO8601:     iso,
		Weekday:     weekdayCN[t.Weekday()],
		Timezone:    formatOffsetLabel(offset),
		Seconds:     t.Unix(),
		Millis:      t.UnixMilli(),
	}, nil
}

// TimeToTimestamp 将日期时间字符串转换为指定单位的 Unix 时间戳。
func TimeToTimestamp(timeStr, unit, tz string) (*TimeToTimestampResult, error) {
	raw := strings.TrimSpace(timeStr)
	if raw == "" {
		return nil, errors.New("时间字符串不能为空")
	}
	loc, _, err := resolveLocation(tz)
	if err != nil {
		return nil, err
	}

	t, err := parseFlexibleTime(raw, loc)
	if err != nil {
		return nil, err
	}
	t = t.In(loc)
	_, offset := t.Zone()

	// 使用 big.Int 计算纳秒，避免 1678~2262 年外 int64 溢出
	nanosBig := new(big.Int).Mul(big.NewInt(t.Unix()), big.NewInt(1e9))
	nanosBig.Add(nanosBig, big.NewInt(int64(t.Nanosecond())))
	nanosStr := nanosBig.String()

	u := strings.ToLower(strings.TrimSpace(unit))
	if u == "" {
		u = "s"
	}
	var out string
	switch u {
	case "s", "sec", "second":
		u = "s"
		out = strconv.FormatInt(t.Unix(), 10)
	case "ms", "milli", "millisecond":
		u = "ms"
		out = strconv.FormatInt(t.UnixMilli(), 10)
	case "us", "μs", "micro", "microsecond":
		u = "us"
		out = strconv.FormatInt(t.UnixMicro(), 10)
	case "ns", "nano", "nanosecond":
		u = "ns"
		out = nanosStr
	default:
		return nil, fmt.Errorf("不支持的时间戳单位: %s", unit)
	}

	return &TimeToTimestampResult{
		Value:     out,
		Unit:      u,
		Seconds:   t.Unix(),
		Millis:    t.UnixMilli(),
		Micros:    t.UnixMicro(),
		Nanos:     nanosStr,
		Formatted: t.Format("2006-01-02 15:04:05"),
		Timezone:  formatOffsetLabel(offset),
	}, nil
}

func parseFlexibleTime(s string, loc *time.Location) (time.Time, error) {
	// 优先尝试带时区的 RFC3339 格式
	for _, layout := range []string{time.RFC3339Nano, time.RFC3339} {
		if t, err := time.Parse(layout, s); err == nil {
			return t.In(loc), nil
		}
	}

	// 常见本地时间格式
	layouts := []string{
		"2006-01-02 15:04:05.999999999",
		"2006-01-02 15:04:05",
		"2006-01-02 15:04",
		"2006-01-02",
		"2006/01/02 15:04:05.999999999",
		"2006/01/02 15:04:05",
		"2006/01/02 15:04",
		"2006/01/02",
		"2006-01-02T15:04:05.999999999",
		"2006-01-02T15:04:05",
		"20060102150405",
		"20060102",
	}
	for _, layout := range layouts {
		if t, err := time.ParseInLocation(layout, s, loc); err == nil {
			return t, nil
		}
	}
	return time.Time{}, errors.New("无法解析时间格式（示例：2026-12-16 09:25:51 或 2026-12-16）")
}

// GetCommonTimestamps 返回今日零点、本周一零点、本月初零点、今年初零点对照表。
func GetCommonTimestamps(tz string) ([]CommonTimestampItem, error) {
	loc, _, err := resolveLocation(tz)
	if err != nil {
		return nil, err
	}
	now := time.Now().In(loc)
	today := time.Date(now.Year(), now.Month(), now.Day(), 0, 0, 0, 0, loc)

	// 计算本周一（周日 Weekday()==0，偏移 6 天；周一偏移 0 天）
	offsetDays := (int(today.Weekday()) + 6) % 7
	monday := today.AddDate(0, 0, -offsetDays)
	monthStart := time.Date(now.Year(), now.Month(), 1, 0, 0, 0, 0, loc)
	yearStart := time.Date(now.Year(), time.January, 1, 0, 0, 0, 0, loc)

	build := func(name string, t time.Time) CommonTimestampItem {
		return CommonTimestampItem{
			Name:      name,
			Formatted: t.Format("2006-01-02 15:04:05"),
			Seconds:   t.Unix(),
			Millis:    t.UnixMilli(),
		}
	}

	return []CommonTimestampItem{
		build("今日零点", today),
		build("本周一零点", monday),
		build("本月初零点", monthStart),
		build("今年初零点", yearStart),
	}, nil
}
