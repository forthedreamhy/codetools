package sqltool

import (
	"strings"
	"testing"
)

func TestSQLFormatAndCompress(t *testing.T) {
	raw := "select u.id, u.name, count(*) as cnt from sys_user u left join sys_org o on u.org_id = o.id where u.status = 1 and u.create_time between '2026-01-01' and '2026-12-31' -- keep comment\ngroup by u.id order by cnt desc limit 10;"
	formatted, err := Format(raw, "2", "upper")
	if err != nil {
		t.Fatalf("Format error: %v", err)
	}
	if !strings.Contains(formatted.Output, "SELECT\n  u.id,") {
		t.Fatalf("expected formatted SELECT fields, got:\n%s", formatted.Output)
	}
	if !strings.Contains(formatted.Output, "BETWEEN '2026-01-01' AND '2026-12-31'") {
		t.Fatalf("BETWEEN ... AND should stay on same line, got:\n%s", formatted.Output)
	}

	compressed, err := Compress(formatted.Output, true)
	if err != nil {
		t.Fatalf("Compress error: %v", err)
	}
	if strings.Contains(compressed.Output, "\n") || strings.Contains(compressed.Output, "keep comment") {
		t.Fatalf("expected single line without comments, got: %q", compressed.Output)
	}

	// 回归：<=> 运算符、数字紧跟关键字、子查询后外层 AND 换行
	edge := "select a <=> b, 1from t where id in (select id from u) and status = 1"
	edgeFmt, err := Format(edge, "2", "upper")
	if err != nil {
		t.Fatalf("Format edge error: %v", err)
	}
	if !strings.Contains(edgeFmt.Output, "<=>") || !strings.Contains(edgeFmt.Output, "1\nFROM t") || !strings.Contains(edgeFmt.Output, "\n  AND status = 1") {
		t.Fatalf("unexpected edge SQL format:\n%s", edgeFmt.Output)
	}
}

func TestRestoreMyBatisComplexParams(t *testing.T) {
	logText := `
2026-12-16 10:20:30.123 DEBUG [main] c.e.Mapper.selectUser - ==>  Preparing: SELECT * FROM sys_user WHERE remark != '?' AND name = ? AND payload = ? AND age >= ? AND deleted_at IS NOT ? AND tag = ?
2026-12-16 10:20:30.124 DEBUG [main] c.e.Mapper.selectUser - ==> Parameters: O'Brien(String), {"a": 1, "b": "x(y)"}(String), 18(Integer), null, foo(bar)(String)
2026-12-16 10:20:30.130 DEBUG [main] c.e.Mapper.selectUser - <==      Total: 1
`
	res, err := RestoreMyBatis(logText, false, "upper", "2")
	if err != nil {
		t.Fatalf("RestoreMyBatis error: %v", err)
	}
	if res.Count != 1 || !res.Items[0].Matched {
		t.Fatalf("expected 1 matched item, got: %+v", res)
	}
	wantSubstrings := []string{
		"remark != '?'",
		"name = 'O''Brien'",
		`payload = '{"a": 1, "b": "x(y)"}'`,
		"age >= 18",
		"deleted_at IS NOT NULL",
		"tag = 'foo(bar)'",
	}
	for _, sub := range wantSubstrings {
		if !strings.Contains(res.Output, sub) {
			t.Fatalf("expected output to contain %q, got:\n%s", sub, res.Output)
		}
	}

	// 回归：参数含 (a), 与 MySQL # 注释中的 ?
	log2 := "Preparing: SELECT * FROM t WHERE expr = ? # why?\nParameters: sum(a), avg(b)(String)"
	res2, err := RestoreMyBatis(log2, false, "upper", "2")
	if err != nil || res2.Count != 1 || !res2.Items[0].Matched || !strings.Contains(res2.Output, "'sum(a), avg(b)'") {
		t.Fatalf("unexpected RestoreMyBatis regression: %+v err=%v", res2, err)
	}
}
