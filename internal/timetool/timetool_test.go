package timetool

import (
	"strings"
	"testing"
)

func TestTimezoneDSTAndNanosOverflow(t *testing.T) {
	// 夏季 EDT (UTC-04:00) vs 冬季 EST (UTC-05:00)
	summer, err := TimestampToTime("1782864000", "s", "America/New_York") // 2026-07-01
	if err != nil {
		t.Fatalf("summer convert error: %v", err)
	}
	if summer.Timezone != "UTC-04:00" {
		t.Fatalf("expected EDT UTC-04:00, got %s", summer.Timezone)
	}
	winter, err := TimestampToTime("1767225600", "s", "America/New_York") // 2026-01-01
	if err != nil {
		t.Fatalf("winter convert error: %v", err)
	}
	if winter.Timezone != "UTC-05:00" {
		t.Fatalf("expected EST UTC-05:00, got %s", winter.Timezone)
	}

	// 超出 int64 纳秒年份上限（2300 年）不溢出
	far, err := TimeToTimestamp("2300-01-01 00:00:00", "ns", "UTC")
	if err != nil || !strings.HasPrefix(far.Value, "10413792000") {
		t.Fatalf("unexpected far future nanos: %+v err=%v", far, err)
	}
}
