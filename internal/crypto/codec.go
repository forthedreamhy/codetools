package crypto

import (
	"crypto/md5"
	"crypto/sha1"
	"crypto/sha256"
	"crypto/sha512"
	"encoding/base64"
	"encoding/hex"
	"fmt"
	"strings"

	"github.com/emmansun/gmsm/sm3"
	"golang.org/x/text/encoding"
	"golang.org/x/text/encoding/charmap"
	"golang.org/x/text/encoding/unicode"
)

// SM3Hash 计算 SM3 摘要（64 位小写 Hex）。
func SM3Hash(input string) string {
	sum := sm3.Sum([]byte(input))
	return hex.EncodeToString(sum[:])
}

// MD5Hash 计算 MD5 摘要（32 位小写 Hex）。
func MD5Hash(input string) string {
	sum := md5.Sum([]byte(input))
	return hex.EncodeToString(sum[:])
}

// SHAHash 计算 SHA 摘要（支持 SHA1 / SHA256 / SHA512）。
func SHAHash(input, shaType string) (string, error) {
	switch strings.ToUpper(strings.TrimSpace(shaType)) {
	case "1", "SHA1", "SHA-1":
		sum := sha1.Sum([]byte(input))
		return hex.EncodeToString(sum[:]), nil
	case "256", "SHA256", "SHA-256":
		sum := sha256.Sum256([]byte(input))
		return hex.EncodeToString(sum[:]), nil
	case "512", "SHA512", "SHA-512":
		sum := sha512.Sum512([]byte(input))
		return hex.EncodeToString(sum[:]), nil
	default:
		return "", fmt.Errorf("不支持的 SHA 算法类型: %s", shaType)
	}
}

// Base64Encode 标准 Base64 编码。
func Base64Encode(input string) string {
	return base64.StdEncoding.EncodeToString([]byte(input))
}

// Base64Decode 标准 Base64 解码（容错空白字符与省略填充符）。
func Base64Decode(input string) (string, error) {
	b, err := decodeBase64Loose(input)
	if err != nil {
		return "", fmt.Errorf("Base64 解码失败: %w", err)
	}
	return string(b), nil
}

// ToHex 字符串按指定字符集转小写 Hex。
func ToHex(input, charset string) (string, error) {
	b, err := encodeStringWithCharset(input, charset)
	if err != nil {
		return "", err
	}
	return hex.EncodeToString(b), nil
}

// cleanHexInput 去除全部空白字符以及单次 0x/0X 前缀。
func cleanHexInput(s string) string {
	clean := strings.Map(func(r rune) rune {
		if r == ' ' || r == '\n' || r == '\r' || r == '\t' {
			return -1
		}
		return r
	}, s)
	if strings.HasPrefix(clean, "0x") || strings.HasPrefix(clean, "0X") {
		clean = clean[2:]
	}
	return clean
}

// HexToString Hex 字符串按指定字符集解码为文本。
func HexToString(hexInput, charset string) (string, error) {
	s := cleanHexInput(hexInput)
	b, err := hex.DecodeString(s)
	if err != nil {
		return "", fmt.Errorf("不合法的 16 进制字符串: %w", err)
	}
	return decodeBytesWithCharset(b, charset)
}

func decodeBase64Loose(s string) ([]byte, error) {
	clean := strings.Map(func(r rune) rune {
		if r == ' ' || r == '\n' || r == '\r' || r == '\t' {
			return -1
		}
		return r
	}, s)
	if b, err := base64.StdEncoding.DecodeString(clean); err == nil {
		return b, nil
	}
	if b, err := base64.RawStdEncoding.DecodeString(clean); err == nil {
		return b, nil
	}
	if b, err := base64.URLEncoding.DecodeString(clean); err == nil {
		return b, nil
	}
	return base64.RawURLEncoding.DecodeString(clean)
}

func getCharsetEncoding(charset string) (encoding.Encoding, bool, error) {
	cs := strings.ToUpper(strings.TrimSpace(charset))
	cs = strings.ReplaceAll(cs, "_", "-")
	switch cs {
	case "", "UTF-8", "UTF8":
		return nil, true, nil
	case "ISO-8859-1", "LATIN1":
		return charmap.ISO8859_1, false, nil
	case "US-ASCII", "ASCII":
		// ASCII 子集按单字节处理，对齐 Java Charset US_ASCII（高字节替换）
		return charmap.ISO8859_1, false, nil
	case "UTF-16BE":
		return unicode.UTF16(unicode.BigEndian, unicode.IgnoreBOM), false, nil
	case "UTF-16LE":
		return unicode.UTF16(unicode.LittleEndian, unicode.IgnoreBOM), false, nil
	case "UTF-16":
		// 对齐 Java UTF-16：编码时带 FE FF 大端 BOM，解码时识别 BOM（无 BOM 时按大端）
		return unicode.UTF16(unicode.BigEndian, unicode.UseBOM), false, nil
	default:
		return nil, false, fmt.Errorf("不支持的字符编码: %s", charset)
	}
}

func encodeStringWithCharset(s, charset string) ([]byte, error) {
	cs := strings.ToUpper(strings.TrimSpace(charset))
	cs = strings.ReplaceAll(cs, "_", "-")
	if cs == "US-ASCII" || cs == "ASCII" {
		out := make([]byte, 0, len(s))
		for _, r := range s {
			if r <= 0x7F {
				out = append(out, byte(r))
			} else {
				out = append(out, '?')
			}
		}
		return out, nil
	}
	enc, isUTF8, err := getCharsetEncoding(charset)
	if err != nil {
		return nil, err
	}
	if isUTF8 {
		return []byte(s), nil
	}
	out, err := enc.NewEncoder().Bytes([]byte(s))
	if err != nil {
		return nil, fmt.Errorf("文本包含 %s 字符集不支持的字符", cs)
	}
	return out, nil
}

func decodeBytesWithCharset(b []byte, charset string) (string, error) {
	cs := strings.ToUpper(strings.TrimSpace(charset))
	cs = strings.ReplaceAll(cs, "_", "-")
	if cs == "US-ASCII" || cs == "ASCII" {
		runes := make([]rune, len(b))
		for i, ch := range b {
			if ch <= 0x7F {
				runes[i] = rune(ch)
			} else {
				runes[i] = '\uFFFD'
			}
		}
		return string(runes), nil
	}
	enc, isUTF8, err := getCharsetEncoding(charset)
	if err != nil {
		return "", err
	}
	if isUTF8 {
		return string(b), nil
	}
	out, err := enc.NewDecoder().Bytes(b)
	if err != nil {
		return "", err
	}
	return string(out), nil
}
