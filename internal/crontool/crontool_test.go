package crontool

import (
	"testing"
	"time"
)

func TestCronLWAndWeeklyQuartzAnd31W(t *testing.T) {
	// 2026-10-31 是周六，LW 应当命中 2026-10-30（周五）
	from := time.Date(2026, 10, 1, 0, 0, 0, 0, time.UTC)
	res, err := ParseAndPreviewFrom("0 0 9 LW * ?", "quartz", 1, from)
	if err != nil {
		t.Fatalf("LW parse error: %v", err)
	}
	if len(res.NextRuns) != 1 || res.NextRuns[0].Time != "2026-10-30 09:00:00" {
		t.Fatalf("expected 2026-10-30 09:00:00, got %+v", res.NextRuns)
	}

	// @weekly 在 Quartz 模式下不报错
	if _, err := ParseAndPreviewFrom("@weekly", "quartz", 2, from); err != nil {
		t.Fatalf("@weekly in quartz mode failed: %v", err)
	}

	// 31W 在 2 月不应触发（跳过 2026-02 直接命中 2026-03-31）
	febFrom := time.Date(2026, 2, 1, 0, 0, 0, 0, time.UTC)
	resW, err := ParseAndPreviewFrom("0 0 9 31W * ?", "quartz", 1, febFrom)
	if err != nil {
		t.Fatalf("31W parse error: %v", err)
	}
	if len(resW.NextRuns) != 1 || resW.NextRuns[0].Time != "2026-03-31 09:00:00" {
		t.Fatalf("expected 2026-03-31 09:00:00, got %+v", resW.NextRuns)
	}
}
