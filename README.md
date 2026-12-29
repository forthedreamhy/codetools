# CodeTools

基于 Go + Wails v2 的 Windows 单文件开发者桌面工具箱，无需本地环境依赖、不占用端口。

## 使用说明

- **可执行文件**：`build/bin/CodeTools.exe`（绿色单文件，双击即用）
- **密钥预设**：同目录下自动维护 `codetools-presets.json`

## 内置工具

- **加解密与编码**：SM2 / SM3 / SM4、AES、RSA、Base64、MD5、SHA、Hex
- **时间与计划**：时间戳转换、Cron 表达式解析与生成
- **数据与配置**：JSON 格式化、JSON 对比、JSON / YAML / Properties 互转
- **开发处理**：正则测试（JS / Go RE2）、命名风格转换、MyBatis 日志 SQL 还原、SQL 格式化与压缩、进制与字节单位换算
- **效率增强**：本地密钥预设、侧边栏搜索、深浅主题、`Ctrl + Enter` 快捷执行

## 本地构建

```powershell
$env:GOPROXY = "https://goproxy.cn,direct"
wails build -skipbindings -clean -s -ldflags "-s -w"
```
