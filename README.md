# CodeTools

**简体中文** | [English](README.en.md)

CodeTools 是一款基于 **Rust + egui** 开发的轻量级、离线、单文件免安装开发者桌面工具箱，支持 Windows、Linux 和 macOS，无 WebView 或额外运行时依赖，下载即用。

## 内置功能

- **加解密与编码**：SM2、SM3、SM4、AES（128/192/256）、RSA、Base64、MD5、SHA（SHA-1 / SHA-256 / SHA-512）、Hex 多字符集编解码
- **时间与调度**：Unix 时间戳与日期时间互转（支持 IANA 时区与夏令时）、Cron 表达式解析与可视化生成
- **数据与配置**：JSON 格式化 / 压缩 / 排序 / 树形浏览 / 转义、JSON 对比（并排与路径差异，无损保留 64 位整数）、JSON / YAML / Properties 互转
- **开发辅助**：正则表达式测试与替换、11 种命名风格批量转换、MyBatis 日志 SQL 还原、SQL 格式化 / 压缩、进制与字节单位换算、本地密钥预设管理

## 使用方式

### 1. 下载即用（推荐）

前往 [Releases](https://github.com/forthedreamhy/codetools/releases) 页面下载对应平台的最新版本：

- **Windows**：下载 `codetools.exe`，直接双击运行
- **Linux / macOS**：下载对应平台的 `.tar.gz` 压缩包，解压后运行：
  ```bash
  tar -xzf codetools-*.tar.gz
  ./codetools
  ```

### 2. 日常使用

- **快速查找**：在左侧搜索框中输入关键词可实时过滤工具
- **快捷执行**：按 `Ctrl + Enter`（macOS 为 `Cmd + Enter`）执行当前面板的主操作
- **主题切换**：点击左侧栏底部按钮即可在深色 / 浅色模式之间切换
- **本地密钥预设**：保存的常用密钥配置会自动保存在程序同目录的 `codetools-presets.json` 文件中，支持 JSON 导入与导出

### 3. 从源码构建（可选）

需要安装 Rust 工具链：

```bash
# 构建发布版本（产物位于 target/release/codetools 或 target/release/codetools.exe）
cargo build --release

# 如在无 OpenGL 驱动的 Windows 远程桌面环境运行，可改用 wgpu 渲染后端
cargo build --release --no-default-features --features wgpu
```
