# CodeTools

基于 **Rust + egui (`eframe`)** 的纯原生单文件开发者桌面工具箱，零 WebView / 运行时依赖、内存占用低、不占用端口、双击即用。

> 原 Go + Wails v2 版本已完整备份在 `backup/go` 分支。

## 使用说明

- **可执行文件**：`target/release/codetools.exe`（Windows 绿色单文件，无控制台黑窗；Linux / macOS 为 `target/release/codetools`）
- **密钥预设**：同目录下自动维护 `codetools-presets.json`（全小写文件名，与旧版格式 100% 兼容）

## 内置工具（20 项）

- **国密算法**：SM2（公私钥生成 / C1C3C2 / C1C2C3 / Hex / BCD / Base64 / PEM / DER）、SM3 摘要、SM4 对称加解密（CBC / ECB / CFB / OFB / CTR + 5 种填充）
- **国际算法**：AES-128/192/256 对称加解密、RSA-1024/2048/3072/4096 非对称分段加解密
- **摘要与编码**：Base64 编解码、MD5、SHA-1 / SHA-256 / SHA-512、Hex 多字符集编解码（UTF-8 / ISO-8859-1 / US-ASCII / UTF-16BE / UTF-16LE / UTF-16）
- **时间与计划**：Unix 时间戳与日期时间互转（支持夏令时 IANA 时区与超大纳秒）、Cron 表达式解析与 5/6 位可视化生成器
- **数据与配置**：JSON 格式化 / 压缩 / Key 排序 / 树形折叠 / 高亮 / RFC 8259 转义、JSON 并排与语义路径对比（无损保留 64 位大整数）、JSON / YAML / Properties 互转（支持 YAML 别名炸弹防护与 `<<` 合并键）
- **开发处理**：正则测试（Fancy 支持前后瞻 + Rust RE2 线性时间双引擎）、11 种编程命名风格批量转换、MyBatis 日志 SQL 还原、SQL 格式化 / 压缩 / 高亮、任意精度进制与字节/带宽单位换算
- **效率增强**：本地密钥预设管理（增删改 / 导入导出 JSON）、侧边栏实时搜索、深浅主题切换、`Ctrl + Enter` 快捷执行

## 本地构建与测试

```bash
# 运行全部单元测试
cargo test

# 构建发布版单文件（默认使用轻量 glow/OpenGL 渲染后端）
cargo build --release

# 如需在 Windows 上使用 DX12/Vulkan/WARP 软光栅后端（如无 OpenGL 驱动的远程桌面环境）
cargo build --release --no-default-features --features wgpu
```
