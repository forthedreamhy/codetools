fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-env-changed=CODETOOLS_VERSION");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let version = std::env::var("CODETOOLS_VERSION")
            .ok()
            .map(|v| v.trim().trim_start_matches(['v', 'V']).to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());

        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "CodeTools");
        res.set("OriginalFilename", "codetools.exe");
        res.set("InternalName", "codetools");
        res.set("FileDescription", "CodeTools — 开发者加解密与实用桌面工具箱");
        res.set("CompanyName", "CodeTools");
        res.set("LegalCopyright", "Copyright © 2026");
        res.set("ProductVersion", &version);
        res.set("FileVersion", &version);
        if let Err(err) = res.compile() {
            eprintln!("cargo:warning=winresource compile failed: {err}");
        }
    }
}
