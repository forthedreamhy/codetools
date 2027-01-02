# CodeTools

[简体中文](README.md) | **English**

CodeTools is a lightweight, offline, single-binary desktop developer toolbox built with **Rust + egui**. It runs natively on Windows, Linux, and macOS with no WebView or external runtime dependencies—just download and run.

## Features

- **Crypto & Encoding**: SM2, SM3, SM4, AES (128/192/256), RSA, Base64, MD5, SHA (SHA-1 / SHA-256 / SHA-512), and multi-charset Hex encoding/decoding
- **Time & Scheduling**: Unix timestamp converter (IANA timezones & DST) and Cron expression parser / generator
- **Data & Config**: JSON formatter / minifier / key sorter / tree viewer / escape & unescape, lossless 64-bit integer JSON Diff, and JSON / YAML / Properties converter
- **Developer Utilities**: Regex tester & replacer, batch case converter (11 styles), MyBatis SQL log restorer, SQL formatter / minifier, arbitrary-precision radix & byte/bandwidth unit converter, and local key preset manager

## Usage

### 1. Download & Run (Recommended)

Download the latest binary for your platform from the [Releases](https://github.com/forthedreamhy/codetools/releases) page:

- **Windows**: Download `codetools.exe` and double-click to launch
- **Linux / macOS**: Download the `.tar.gz` archive, extract, and run:
  ```bash
  tar -xzf codetools-*.tar.gz
  ./codetools
  ```

### 2. Quick Tips

- **Search**: Use the sidebar search box to filter tools in real time
- **Shortcut**: Press `Ctrl + Enter` (`Cmd + Enter` on macOS) to run the primary action in the current tool
- **Theme**: Toggle dark/light mode from the button at the bottom of the sidebar
- **Key Presets**: Saved key presets are stored locally in `codetools-presets.json` beside the executable and support JSON import/export

### 3. Build from Source (Optional)

Requires the Rust toolchain:

```bash
# Build release binary (output: target/release/codetools or target/release/codetools.exe)
cargo build --release

# Optional: use the wgpu backend on Windows environments without OpenGL drivers
cargo build --release --no-default-features --features wgpu
```
