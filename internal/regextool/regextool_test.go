package regextool

import "testing"

func TestRegexGoRE2AndUTF16Offsets(t *testing.T) {
	res, err := Test(`(?P<key>\w+)=(?P<val>\d+)`, "g", "中文 a=123 和 b=456", "$key:$val")
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if res.MatchCount != 2 {
		t.Fatalf("expected 2 matches, got %d", res.MatchCount)
	}
	if res.Matches[0].Start != 3 || res.Matches[0].End != 8 {
		t.Fatalf("expected UTF-16 offset [3,8), got [%d,%d)", res.Matches[0].Start, res.Matches[0].End)
	}
	if len(res.Matches[0].Groups) != 2 || res.Matches[0].Groups[0].Name != "key" || res.Matches[0].Groups[1].Value != "123" {
		t.Fatalf("unexpected groups: %+v", res.Matches[0].Groups)
	}
	if res.Replaced != "中文 a:123 和 b:456" {
		t.Fatalf("unexpected replaced: %q", res.Replaced)
	}
}
