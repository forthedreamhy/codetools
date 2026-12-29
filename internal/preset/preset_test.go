package preset

import (
	"os"
	"path/filepath"
	"testing"
)

func TestPresetImportNoCollisionAndSanitize(t *testing.T) {
	dir := t.TempDir()
	st := &Store{filePath: filepath.Join(dir, "codetools-presets.json")}

	// 批量导入两条无 ID 预设不应碰撞丢失，同时过滤非法 algo XSS 载荷
	raw := `[
		{"name":"p1","algo":"SM4","mode":"CBC","key":"1234567890123456"},
		{"name":"p2","algo":"AES","mode":"ECB","key":"1234567890123456"},
		{"name":"bad","algo":"<img src=x onerror=alert(1)>","mode":"CBC"}
	]`
	items, err := st.ImportJSON(raw)
	if err != nil {
		t.Fatalf("ImportJSON error: %v", err)
	}
	if len(items) != 2 || items[0].ID == items[1].ID {
		t.Fatalf("expected 2 distinct presets, got %+v", items)
	}

	// 文件内容为 null 时应返回空切片而非 nil
	if err := os.WriteFile(st.filePath, []byte("null"), 0600); err != nil {
		t.Fatal(err)
	}
	listed, err := st.List()
	if err != nil || listed == nil || len(listed) != 0 {
		t.Fatalf("expected non-nil empty slice for null json, got %#v err=%v", listed, err)
	}
}
