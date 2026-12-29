package unitconv

import "testing"

func TestConvertRadixBigIntAndBase62(t *testing.T) {
	// 超过 JS Number.MAX_SAFE_INTEGER 的 64 位雪花 ID
	res, err := ConvertRadix("1868482910384729184", 10)
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	var b62, hexUpper string
	for _, it := range res.Items {
		if it.Base == 62 {
			b62 = it.Value
		}
		if it.Label == "十六进制大写 (HEX)" {
			hexUpper = it.Value
		}
	}
	// 用 62 进制逆转回十进制必须完全一致
	back, err := ConvertRadix(b62, 62)
	if err != nil {
		t.Fatalf("decode base62 error: %v", err)
	}
	for _, it := range back.Items {
		if it.Base == 10 && it.Value != "1868482910384729184" {
			t.Fatalf("roundtrip base62 mismatch: got %s", it.Value)
		}
	}
	if hexUpper != "19EE2F4EAE5EAC60" {
		t.Fatalf("unexpected hex: %s", hexUpper)
	}
}

func TestConvertBytesPrecision(t *testing.T) {
	res, err := ConvertBytes("1", "GiB")
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if res.TotalBytes != "1073741824" {
		t.Fatalf("expected 1073741824 bytes, got %s", res.TotalBytes)
	}
	if res.TotalBits != "8589934592" {
		t.Fatalf("expected 8589934592 bits, got %s", res.TotalBits)
	}
	byUnit := make(map[string]string)
	for _, it := range res.Items {
		byUnit[it.Unit] = it.Value
	}
	if _, err := ConvertBytes("1e99999999", "B"); err == nil {
		t.Fatalf("expected error on huge scientific exponent")
	}
	if _, err := ConvertRadix("0x0Xff", 16); err == nil {
		t.Fatalf("expected error on duplicate 0x prefix")
	}
	kbBit, err := ConvertBytes("8", "Kb")
	if err != nil {
		t.Fatalf("ConvertBytes Kb error: %v", err)
	}
	if kbBit.TotalBytes != "1000" {
		t.Fatalf("expected 8 Kb == 1000 B, got %s", kbBit.TotalBytes)
	}
}
