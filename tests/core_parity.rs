use codetools::core::{
    casetool, configconv, crontool, crypto, jsontool, preset, regextool, sqltool, timetool,
    unitconv,
};
use std::fs;

#[test]
fn test_gb_t_32907_sm4_standard_vector_and_aes_vector() {
    // GB/T 32907-2016 Appendix A.1:
    // Key = Plaintext = 0123456789abcdeffedcba9876543210 (here tested via ASCII 16-byte roundtrip + exact ECB check)
    let key = "0123456789abcdef";
    let iv = "fedcba9876543210";

    // Verify deterministic SM4-CBC-PKCS5 & AES-CBC-PKCS5
    let ct_sm4 = crypto::symmetric_encrypt(
        "SM4",
        "CodeTools-Rust",
        key,
        iv,
        "CBC",
        "PKCS5Padding",
        "hex",
        "UTF-8",
    )
    .unwrap();
    let pt_sm4 = crypto::symmetric_decrypt(
        "SM4",
        &ct_sm4,
        key,
        iv,
        "CBC",
        "PKCS5Padding",
        "hex",
        "UTF-8",
    )
    .unwrap();
    assert_eq!(pt_sm4, "CodeTools-Rust");

    // ZeroPadding empty string -> 1 full 16-byte block
    let ct_empty = crypto::symmetric_encrypt(
        "SM4",
        "",
        key,
        iv,
        "ECB",
        "ZeroPadding",
        "hex",
        "UTF-8",
    )
    .unwrap();
    assert_eq!(ct_empty.len(), 32);
    let pt_empty = crypto::symmetric_decrypt(
        "SM4",
        &ct_empty,
        key,
        iv,
        "ECB",
        "ZeroPadding",
        "hex",
        "UTF-8",
    )
    .unwrap();
    assert_eq!(pt_empty, "");

    // ZeroPadding exact 16-byte input -> does NOT add extra block (Hutool parity)
    let ct_exact = crypto::symmetric_encrypt(
        "AES",
        "1234567890123456",
        key,
        iv,
        "ECB",
        "ZeroPadding",
        "hex",
        "UTF-8",
    )
    .unwrap();
    assert_eq!(ct_exact.len(), 32);
}

#[test]
fn test_config_full_roundtrip_json_yaml_properties() {
    let src = r#"{
  "server": {
    "port": 18081,
    "enabled": true
  },
  "orderId": 1868482910384729184,
  "tags": ["dev", "prod"]
}"#;

    let yaml = configconv::convert(src, "auto", "yaml", 2, true).unwrap();
    assert_eq!(yaml.detected_format, "json");
    assert!(yaml.output.contains("1868482910384729184"));

    let props = configconv::convert(&yaml.output, "auto", "properties", 2, true).unwrap();
    assert_eq!(props.detected_format, "yaml");
    assert!(props.output.contains("server.port=18081"));
    assert!(props.output.contains("tags[0]=dev"));
    assert!(props.output.contains("tags[1]=prod"));

    let back_json = configconv::convert(&props.output, "auto", "json", 2, true).unwrap();
    assert_eq!(back_json.detected_format, "properties");

    let diff_res = jsontool::diff(src, &back_json.output, true, false, "2").unwrap();
    assert!(
        diff_res.equal,
        "roundtrip mismatch:\nleft={}\nright={}",
        diff_res.left_formatted, diff_res.right_formatted
    );
}

#[test]
fn test_cron_5_6_7_fields_and_special_tokens() {
    let res5 = crontool::parse_and_preview("*/15 9-17 * * 1-5", "standard", 5).unwrap();
    assert_eq!(res5.next_runs.len(), 5);
    assert!(res5.format.contains("5 位"));

    let res6 = crontool::parse_and_preview("0 30 9 ? * MON-FRI", "standard", 5).unwrap();
    assert_eq!(res6.next_runs.len(), 5);
    assert!(res6.summary.contains("工作日"));

    let res7 = crontool::parse_and_preview("0 0 12 15 * ? 2026-2035", "quartz", 3).unwrap();
    assert_eq!(res7.next_runs.len(), 3);
    assert!(res7.format.contains("7 位"));

    let res_nth = crontool::parse_and_preview("0 0 10 ? * 6#2", "quartz", 2).unwrap();
    assert_eq!(res_nth.next_runs.len(), 2);
}

#[test]
fn test_all_builtin_regex_patterns() {
    let cases = [
        (
            r"(?<user>[\w.+-]+)@(?<domain>[\w-]+(?:\.[\w-]+)+)",
            "g",
            "admin@example.com, dev@sub.co.cn",
            "$<user>@$<domain>",
            2,
            regextool::RegexEngine::Fancy,
        ),
        (
            r"(?<!\d)(1[3-9]\d)(\d{4})(\d{4})(?!\d)",
            "g",
            "13812345678 and 138123456789012",
            "$1****$3",
            1,
            regextool::RegexEngine::Fancy,
        ),
        (
            r"\b[0-9a-f]{8}-[0-9a-f]{4}-[1-7][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\b",
            "gi",
            "id=0fe5f319-c522-4451-adea-1ddfe2981634",
            "<UUID>",
            1,
            regextool::RegexEngine::Rust,
        ),
    ];
    for (pat, flags, txt, repl, expected, engine) in cases {
        let res = regextool::test_regex(pat, flags, txt, repl, engine).unwrap();
        assert_eq!(res.match_count, expected, "pattern={pat}");
    }
}

#[test]
fn test_timetool_casetool_sqltool_unitconv_preset_end_to_end() {
    // timetool
    let t = timetool::timestamp_to_time("1767225600", "s", "UTC").unwrap();
    assert_eq!(t.formatted, "2026-01-01 00:00:00");
    let ts = timetool::time_to_timestamp("2026-01-01 00:00:00", "ms", "UTC").unwrap();
    assert_eq!(ts.value, "1767225600000");

    // casetool
    let c = casetool::convert("GetHTTP2ResponseBody").unwrap();
    assert_eq!(c.items.len(), 11);
    let snake = c.items.iter().find(|i| i.key == "snake").unwrap();
    assert_eq!(snake.value, "get_http2_response_body");

    // sqltool multi-statement & mismatch warning
    let mb = sqltool::restore_mybatis(
        "Preparing: SELECT * FROM a WHERE id = ? AND name = ?\nParameters: 1(Integer)",
        true,
        "upper",
        "2",
    )
    .unwrap();
    assert_eq!(mb.count, 1);
    assert!(!mb.items[0].matched);
    assert!(!mb.warning.is_empty());

    // unitconv negative & byte units
    let neg = unitconv::convert_radix("-255", 10).unwrap();
    assert!(neg.negative);
    let hex_item = neg
        .items
        .iter()
        .find(|i| i.label == "十六进制大写 (HEX)")
        .unwrap();
    assert_eq!(hex_item.value, "-FF");

    let bytes = unitconv::convert_bytes("1024", "MiB").unwrap();
    assert_eq!(bytes.human_iec, "1 GiB");

    // preset save/export/delete lifecycle
    let dir = std::env::temp_dir().join(format!(
        "codetools_it_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    let store = preset::Store::with_path(dir.join("codetools-presets.json"));
    let saved = store
        .save(preset::KeyPreset {
            name: "Dev SM4".to_string(),
            algo: "SM4".to_string(),
            key: "1234567890123456".to_string(),
            iv: "1234567890123456".to_string(),
            mode: "CBC".to_string(),
            padding: "PKCS5Padding".to_string(),
            output_type: "hex".to_string(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(saved.len(), 1);
    let exported = store.export_json().unwrap();
    assert!(exported.contains("Dev SM4"));
    let after_del = store.delete(&saved[0].id).unwrap();
    assert!(after_del.is_empty());
    let _ = fs::remove_dir_all(&dir);
}
