package crypto

import (
	"crypto/rand"
	"crypto/rsa"
	"crypto/x509"
	"encoding/base64"
	"encoding/hex"
	"encoding/pem"
	"errors"
	"fmt"
	"strings"
)

// RSAKeyPair 表示生成的 RSA 密钥对（裸 Base64，兼容 Hutool / X.509 + PKCS#8）。
type RSAKeyPair struct {
	PublicKey  string `json:"publicKey"`
	PrivateKey string `json:"privateKey"`
	Bits       int    `json:"bits"`
}

// GenerateRSAKeyPair 生成指定位数的 RSA 密钥对（默认 2048 位，支持 1024/2048/3072/4096）。
func GenerateRSAKeyPair(bits int) (*RSAKeyPair, error) {
	if bits != 1024 && bits != 2048 && bits != 3072 && bits != 4096 {
		bits = 2048
	}
	priv, err := rsa.GenerateKey(rand.Reader, bits)
	if err != nil {
		return nil, fmt.Errorf("生成 RSA 密钥对失败: %w", err)
	}
	pubDER, err := x509.MarshalPKIXPublicKey(&priv.PublicKey)
	if err != nil {
		return nil, err
	}
	privDER, err := x509.MarshalPKCS8PrivateKey(priv)
	if err != nil {
		return nil, err
	}
	return &RSAKeyPair{
		PublicKey:  base64.StdEncoding.EncodeToString(pubDER),
		PrivateKey: base64.StdEncoding.EncodeToString(privDER),
		Bits:       bits,
	}, nil
}

func parseRSAPublicKey(pubStr string) (*rsa.PublicKey, error) {
	s := strings.TrimSpace(pubStr)
	if s == "" {
		return nil, errors.New("RSA 公钥不能为空")
	}
	var der []byte
	if strings.Contains(s, "-----BEGIN ") {
		if block, _ := pem.Decode([]byte(s)); block != nil {
			der = block.Bytes
		}
	}
	if der == nil {
		var err error
		der, err = decodeBase64Loose(s)
		if err != nil {
			return nil, fmt.Errorf("RSA 公钥 Base64 解码失败: %w", err)
		}
	}

	if pub, err := x509.ParsePKIXPublicKey(der); err == nil {
		if rsaPub, ok := pub.(*rsa.PublicKey); ok {
			return rsaPub, nil
		}
	}
	if rsaPub, err := x509.ParsePKCS1PublicKey(der); err == nil {
		return rsaPub, nil
	}
	return nil, errors.New("无法解析 RSA 公钥（支持 X.509 / PKCS#1 的 Base64 或 PEM 格式）")
}

func parseRSAPrivateKey(privStr string) (*rsa.PrivateKey, error) {
	s := strings.TrimSpace(privStr)
	if s == "" {
		return nil, errors.New("RSA 私钥不能为空")
	}
	var der []byte
	if strings.Contains(s, "-----BEGIN ") {
		if block, _ := pem.Decode([]byte(s)); block != nil {
			der = block.Bytes
		}
	}
	if der == nil {
		var err error
		der, err = decodeBase64Loose(s)
		if err != nil {
			return nil, fmt.Errorf("RSA 私钥 Base64 解码失败: %w", err)
		}
	}

	if priv, err := x509.ParsePKCS8PrivateKey(der); err == nil {
		if rsaPriv, ok := priv.(*rsa.PrivateKey); ok {
			return rsaPriv, nil
		}
	}
	if rsaPriv, err := x509.ParsePKCS1PrivateKey(der); err == nil {
		return rsaPriv, nil
	}
	return nil, errors.New("无法解析 RSA 私钥（支持 PKCS#8 / PKCS#1 的 Base64 或 PEM 格式）")
}

// RSAEncrypt 使用 RSA 公钥（PKCS1v15）自动分段加密。
// outputMode: "hex" (0) | "bcd" (1) | "base64" (2)
func RSAEncrypt(pubKeyStr, plaintext, outputMode, charset string) (string, error) {
	pub, err := parseRSAPublicKey(pubKeyStr)
	if err != nil {
		return "", err
	}
	data, err := encodeStringWithCharset(plaintext, charset)
	if err != nil {
		return "", err
	}

	maxBlock := pub.Size() - 11
	if maxBlock <= 0 {
		return "", errors.New("RSA 密钥长度过短")
	}

	var out []byte
	if len(data) == 0 {
		enc, err := rsa.EncryptPKCS1v15(rand.Reader, pub, data)
		if err != nil {
			return "", fmt.Errorf("RSA 加密失败: %w", err)
		}
		out = enc
	} else {
		for offset := 0; offset < len(data); offset += maxBlock {
			end := offset + maxBlock
			if end > len(data) {
				end = len(data)
			}
			enc, err := rsa.EncryptPKCS1v15(rand.Reader, pub, data[offset:end])
			if err != nil {
				return "", fmt.Errorf("RSA 加密失败: %w", err)
			}
			out = append(out, enc...)
		}
	}

	switch strings.ToLower(strings.TrimSpace(outputMode)) {
	case "", "0", "hex":
		return hex.EncodeToString(out), nil
	case "1", "bcd":
		return strings.ToUpper(hex.EncodeToString(out)), nil
	case "2", "base64":
		return base64.StdEncoding.EncodeToString(out), nil
	default:
		return "", fmt.Errorf("不支持的输出模式: %s", outputMode)
	}
}

// RSADecrypt 使用 RSA 私钥（PKCS1v15）自动分段解密。
// inputMode: "hex" (0) | "bcd" (1) | "base64" (2)
func RSADecrypt(privKeyStr, ciphertext, inputMode, charset string) (string, error) {
	priv, err := parseRSAPrivateKey(privKeyStr)
	if err != nil {
		return "", err
	}
	ctStr := strings.TrimSpace(ciphertext)
	if ctStr == "" {
		return "", errors.New("密文不能为空")
	}

	var cipherBytes []byte
	switch strings.ToLower(strings.TrimSpace(inputMode)) {
	case "", "0", "hex", "1", "bcd":
		cipherBytes, err = hex.DecodeString(cleanHexInput(ctStr))
		if err != nil {
			return "", fmt.Errorf("不合法的 Hex/BCD 密文: %w", err)
		}
	case "2", "base64":
		cipherBytes, err = decodeBase64Loose(ctStr)
		if err != nil {
			return "", fmt.Errorf("不合法的 Base64 密文: %w", err)
		}
	default:
		return "", fmt.Errorf("不支持的输入模式: %s", inputMode)
	}

	blockSize := priv.Size()
	if len(cipherBytes)%blockSize != 0 {
		return "", fmt.Errorf("RSA 密文字节长度(%d)不是密钥块大小(%d)的整数倍", len(cipherBytes), blockSize)
	}

	var out []byte
	for offset := 0; offset < len(cipherBytes); offset += blockSize {
		dec, err := rsa.DecryptPKCS1v15(rand.Reader, priv, cipherBytes[offset:offset+blockSize])
		if err != nil {
			return "", fmt.Errorf("RSA 解密失败: %w", err)
		}
		out = append(out, dec...)
	}

	return decodeBytesWithCharset(out, charset)
}
