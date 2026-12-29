fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "CodeTools");
        res.set("FileDescription", "CodeTools — 开发者加解密与实用桌面工具箱");
        res.set("CompanyName", "CodeTools");
        res.set("LegalCopyright", "Copyright © 2026");
        res.set("ProductVersion", "1.0.0");
        res.set("FileVersion", "1.0.0");
        if let Err(err) = res.compile() {
            eprintln!("cargo:warning=winresource compile failed: {err}");
        }
    }
}
