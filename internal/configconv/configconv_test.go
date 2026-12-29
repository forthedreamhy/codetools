package configconv

import (
	"strings"
	"testing"
)

func TestYAMLDoSAndMergeArray(t *testing.T) {
	bomb := `
a: &a [1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
b: &b [*a, *a, *a, *a, *a, *a, *a, *a, *a, *a]
c: &c [*b, *b, *b, *b, *b, *b, *b, *b, *b, *b]
d: &d [*c, *c, *c, *c, *c, *c, *c, *c, *c, *c]
e: &e [*d, *d, *d, *d, *d, *d, *d, *d, *d, *d]
f: [*e, *e, *e, *e, *e, *e, *e, *e, *e, *e]
`
	if _, err := Convert(bomb, "yaml", "json", 2, true); err == nil {
		t.Fatalf("expected YAML alias bomb error")
	}

	merged, err := Convert("a: &a\n  x: 1\nb: &b\n  y: 2\nc:\n  <<: [*a, *b]\n  z: 3\n", "yaml", "json", 2, true)
	if err != nil {
		t.Fatalf("YAML merge array error: %v", err)
	}
	if !strings.Contains(merged.Output, `"x": 1`) || !strings.Contains(merged.Output, `"y": 2`) {
		t.Fatalf("merge array failed:\n%s", merged.Output)
	}
}

func TestPropertiesCommentBackslashAndTopLevelArray(t *testing.T) {
	props := "# Windows dir C:\\\nserver.port=8080\n"
	res, err := Convert(props, "properties", "json", 2, true)
	if err != nil {
		t.Fatalf("properties convert error: %v", err)
	}
	if !strings.Contains(res.Output, `"port": 8080`) {
		t.Fatalf("comment trailing backslash swallowed next line:\n%s", res.Output)
	}
	if _, err := Convert(`["a","b"]`, "json", "properties", 2, true); err == nil {
		t.Fatalf("expected error for top-level array to properties")
	}
}
