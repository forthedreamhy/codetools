package casetool

import "testing"

func TestConvertAndAcronyms(t *testing.T) {
	res, err := Convert("XMLHttpRequest\nuser_order_id")
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if res.LineCount != 2 {
		t.Fatalf("expected 2 lines, got %d", res.LineCount)
	}
	byKey := make(map[string]string)
	for _, it := range res.Items {
		byKey[it.Key] = it.Value
	}
	if byKey["snake"] != "xml_http_request\nuser_order_id" {
		t.Fatalf("unexpected snake: %q", byKey["snake"])
	}
	if byKey["camel"] != "xmlHttpRequest\nuserOrderId" {
		t.Fatalf("unexpected camel: %q", byKey["camel"])
	}
	if byKey["kebab"] != "xml-http-request\nuser-order-id" {
		t.Fatalf("unexpected kebab: %q", byKey["kebab"])
	}
	if byKey["screaming_snake"] != "XML_HTTP_REQUEST\nUSER_ORDER_ID" {
		t.Fatalf("unexpected screaming_snake: %q", byKey["screaming_snake"])
	}
}
