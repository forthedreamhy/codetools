package main

import (
	"context"
	"errors"

	"codetools/internal/casetool"
	"codetools/internal/configconv"
	"codetools/internal/crontool"
	"codetools/internal/crypto"
	"codetools/internal/jsontool"
	"codetools/internal/preset"
	"codetools/internal/regextool"
	"codetools/internal/sqltool"
	"codetools/internal/timetool"
	"codetools/internal/unitconv"

	"github.com/wailsapp/wails/v2/pkg/runtime"
)

// Response 统一的桌面前端调用返回结构。
type Response struct {
	OK      bool        `json:"ok"`
	Message string      `json:"message"`
	Data    interface{} `json:"data,omitempty"`
}

func okResp(data interface{}) Response {
	return Response{OK: true, Message: "成功", Data: data}
}

func errResp(err error) Response {
	return Response{OK: false, Message: err.Error()}
}

// App 承载 Wails 绑定的全部加解密与本地预设能力。
type App struct {
	ctx     context.Context
	presets *preset.Store
}

// NewApp 创建 App 实例。
func NewApp() *App {
	return &App{
		presets: preset.NewStore(),
	}
}

func (a *App) startup(ctx context.Context) {
	a.ctx = ctx
}

// ---------- SM2 ----------

func (a *App) SM2Encrypt(pubKey, plaintext, outputMode, cipherMode, charset string) Response {
	res, err := crypto.SM2Encrypt(pubKey, plaintext, outputMode, cipherMode, charset)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) SM2Decrypt(privKey, ciphertext, inputMode, cipherMode, charset string) Response {
	res, err := crypto.SM2Decrypt(privKey, ciphertext, inputMode, cipherMode, charset)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) GenerateSM2KeyPair() Response {
	kp, err := crypto.GenerateSM2KeyPair()
	if err != nil {
		return errResp(err)
	}
	return okResp(kp)
}

// ---------- SM3 ----------

func (a *App) SM3Hash(input string) Response {
	return okResp(crypto.SM3Hash(input))
}

// ---------- SM4 ----------

func (a *App) SM4Encrypt(plaintext, key, iv, mode, padding, outputFormat, charset string) Response {
	res, err := crypto.SymmetricEncrypt("SM4", plaintext, key, iv, mode, padding, outputFormat, charset)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) SM4Decrypt(ciphertext, key, iv, mode, padding, inputFormat, charset string) Response {
	res, err := crypto.SymmetricDecrypt("SM4", ciphertext, key, iv, mode, padding, inputFormat, charset)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

// ---------- AES ----------

func (a *App) AESEncrypt(plaintext, key, iv, mode, padding, outputFormat, charset string) Response {
	res, err := crypto.SymmetricEncrypt("AES", plaintext, key, iv, mode, padding, outputFormat, charset)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) AESDecrypt(ciphertext, key, iv, mode, padding, inputFormat, charset string) Response {
	res, err := crypto.SymmetricDecrypt("AES", ciphertext, key, iv, mode, padding, inputFormat, charset)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

// ---------- RSA ----------

func (a *App) RSAEncrypt(pubKey, plaintext, outputMode, charset string) Response {
	res, err := crypto.RSAEncrypt(pubKey, plaintext, outputMode, charset)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) RSADecrypt(privKey, ciphertext, inputMode, charset string) Response {
	res, err := crypto.RSADecrypt(privKey, ciphertext, inputMode, charset)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) GenerateRSAKeyPair(bits int) Response {
	kp, err := crypto.GenerateRSAKeyPair(bits)
	if err != nil {
		return errResp(err)
	}
	return okResp(kp)
}

// ---------- 编解码与摘要 ----------

func (a *App) Base64Encode(input string) Response {
	return okResp(crypto.Base64Encode(input))
}

func (a *App) Base64Decode(input string) Response {
	res, err := crypto.Base64Decode(input)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) MD5Hash(input string) Response {
	return okResp(crypto.MD5Hash(input))
}

func (a *App) ToHex(input, charset string) Response {
	res, err := crypto.ToHex(input, charset)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) HexToString(hexInput, charset string) Response {
	res, err := crypto.HexToString(hexInput, charset)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) SHAHash(input, shaType string) Response {
	res, err := crypto.SHAHash(input, shaType)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

// ---------- 时间戳转换 ----------

func (a *App) TimestampToTime(tsStr, unit, tz string) Response {
	res, err := timetool.TimestampToTime(tsStr, unit, tz)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) TimeToTimestamp(timeStr, unit, tz string) Response {
	res, err := timetool.TimeToTimestamp(timeStr, unit, tz)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) GetCommonTimestamps(tz string) Response {
	res, err := timetool.GetCommonTimestamps(tz)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

// ---------- CRON 表达式解析 ----------

func (a *App) ParseCron(expr, dowMode string, count int) Response {
	res, err := crontool.ParseAndPreview(expr, dowMode, count)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

// ---------- JSON 美化与处理 ----------

func (a *App) JSONFormat(input, indent string) Response {
	res, err := jsontool.Format(input, indent)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) JSONCompress(input string) Response {
	res, err := jsontool.Compress(input)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) JSONSortKeys(input, indent string) Response {
	res, err := jsontool.SortKeys(input, indent)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) JSONEscape(input string) Response {
	res, err := jsontool.Escape(input)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) JSONUnescape(input, indent string) Response {
	res, err := jsontool.Unescape(input, indent)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

// ---------- 配置格式转换 (JSON / YAML / Properties) ----------

func (a *App) ConvertConfig(input, fromFmt, toFmt string, indent int, inferTypes bool) Response {
	res, err := configconv.Convert(input, fromFmt, toFmt, indent, inferTypes)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

// ---------- JSON 对比 ----------

func (a *App) JSONDiff(left, right string, sortKeys, ignoreArrayOrder bool, indent string) Response {
	res, err := jsontool.Diff(left, right, sortKeys, ignoreArrayOrder, indent)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

// ---------- 正则表达式测试 (Go RE2) ----------

func (a *App) TestRegex(pattern, flags, text, replacement string) Response {
	res, err := regextool.Test(pattern, flags, text, replacement)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

// ---------- 命名风格转换 ----------

func (a *App) ConvertCase(input string) Response {
	res, err := casetool.Convert(input)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

// ---------- MyBatis 日志 SQL 还原 & SQL 格式化/压缩 ----------

func (a *App) RestoreMyBatisSQL(logText string, formatOutput bool, keywordCase, indent string) Response {
	res, err := sqltool.RestoreMyBatis(logText, formatOutput, keywordCase, indent)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) FormatSQL(input, indent, keywordCase string) Response {
	res, err := sqltool.Format(input, indent, keywordCase)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) CompressSQL(input string, removeComments bool) Response {
	res, err := sqltool.Compress(input, removeComments)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

// ---------- 进制与字节单位换算 ----------

func (a *App) ConvertRadix(input string, fromBase int) Response {
	res, err := unitconv.ConvertRadix(input, fromBase)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

func (a *App) ConvertBytes(valueStr, unit string) Response {
	res, err := unitconv.ConvertBytes(valueStr, unit)
	if err != nil {
		return errResp(err)
	}
	return okResp(res)
}

// ---------- 本地预设管理 ----------

func (a *App) GetPresetFilePath() string {
	return a.presets.FilePath()
}

func (a *App) ListPresets() Response {
	items, err := a.presets.List()
	if err != nil {
		return errResp(err)
	}
	return okResp(items)
}

func (a *App) SavePreset(item preset.KeyPreset) Response {
	items, err := a.presets.Save(item)
	if err != nil {
		return errResp(err)
	}
	return okResp(items)
}

func (a *App) DeletePreset(id string) Response {
	items, err := a.presets.Delete(id)
	if err != nil {
		return errResp(err)
	}
	return okResp(items)
}

func (a *App) ExportPresetsJSON() Response {
	raw, err := a.presets.ExportJSON()
	if err != nil {
		return errResp(err)
	}
	return okResp(raw)
}

func (a *App) ImportPresetsJSON(rawJSON string) Response {
	items, err := a.presets.ImportJSON(rawJSON)
	if err != nil {
		return errResp(err)
	}
	return okResp(items)
}

// ---------- 桌面剪贴板 ----------

func (a *App) CopyToClipboard(text string) Response {
	if a.ctx == nil {
		return errResp(errors.New("桌面运行时尚未就绪"))
	}
	if err := runtime.ClipboardSetText(a.ctx, text); err != nil {
		return errResp(err)
	}
	return okResp(nil)
}
