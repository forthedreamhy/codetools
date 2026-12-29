package jsontool

import (
	"strings"
	"testing"
)

func TestDiffSemanticAndLosslessInt64(t *testing.T) {
	left := `{"b": 2, "id": 1868482910384729184, "tags": ["b", "a"], "onlyLeft": true}`
	right := `{"id": 1868482910384729185, "b": 2, "tags": ["a", "b"], "onlyRight": "hi"}`

	res, err := Diff(left, right, true, false, "2")
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if res.Equal {
		t.Fatalf("expected not equal")
	}
	if !strings.Contains(res.LeftFormatted, "1868482910384729184") || !strings.Contains(res.RightFormatted, "1868482910384729185") {
		t.Fatalf("64-bit integer precision lost:\nL=%s\nR=%s", res.LeftFormatted, res.RightFormatted)
	}
	if res.Stats.Added != 1 || res.Stats.Removed != 1 || res.Stats.Modified < 1 {
		t.Fatalf("unexpected stats: %+v, changes=%+v", res.Stats, res.Changes)
	}

	// 忽略数组顺序 + 相同值应当相等
	eqRes, err := Diff(`{"a":1,"arr":[2,1]}`, `{"arr":[1,2],"a":1}`, true, true, "2")
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if !eqRes.Equal || len(eqRes.Changes) != 0 {
		t.Fatalf("expected equal when ignoring key & array order, got changes=%+v", eqRes.Changes)
	}

	// 仅键序不同时标注 orderOnlyDiff
	ordRes, err := Diff(`{"a":1,"b":2}`, `{"b":2,"a":1}`, false, false, "2")
	if err != nil || !ordRes.OrderOnlyDiff || len(ordRes.Changes) != 0 {
		t.Fatalf("expected orderOnlyDiff=true, got %+v err=%v", ordRes, err)
	}

	// 中文超长差异截断不产生无效 UTF-8
	longCN := strings.Repeat("中", 260)
	cnRes, err := Diff(`{"s":"a"}`, `{"s":"`+longCN+`"}`, true, false, "2")
	if err != nil || len(cnRes.Changes) != 1 || strings.ContainsRune(cnRes.Changes[0].NewValue, '\uFFFD') {
		t.Fatalf("unexpected utf8 truncation result: %+v err=%v", cnRes, err)
	}
}

func TestEscapeUnescapeRFC8259(t *testing.T) {
	u1, err := Unescape(`"https:\/\/example.com"`, "2")
	if err != nil || u1.Output != "https://example.com" {
		t.Fatalf("expected unescaped slash, got %+v err=%v", u1, err)
	}
	u2, err := Unescape(`"\uD83D\uDE00"`, "2")
	if err != nil || u2.Output != "😀" {
		t.Fatalf("expected surrogate pair emoji, got %+v err=%v", u2, err)
	}
	esc, err := Escape("a\x00b")
	if err != nil || !strings.Contains(esc.Output, `\u0000`) {
		t.Fatalf("expected RFC8259 \\u0000 escape, got %+v err=%v", esc, err)
	}
}
