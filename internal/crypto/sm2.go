package crypto

import (
	"crypto/ecdsa"
	"crypto/rand"
	"encoding/base64"
	"encoding/hex"
	"encoding/pem"
	"errors"
	"fmt"
	"math/big"
	"strings"

	"github.com/emmansun/gmsm/sm2"
	"github.com/emmansun/gmsm/smx509"
)

// SM2KeyPair 表示生成的 SM2 密钥对（Hex 编码，兼容 Hutool / BouncyCastle）。
type SM2KeyPair struct {
	PublicKey  string `json:"publicKey"`
	PrivateKey string `json:"privateKey"`
}

// GenerateSM2KeyPair 生成一对 SM2 密钥（未压缩公钥带 04 前缀 130 位 Hex，私钥 64 位 Hex）。
func GenerateSM2KeyPair() (*SM2KeyPair, error) {
	priv, err := sm2.GenerateKey(rand.Reader)
	if err != nil {
		return nil, fmt.Errorf("生成 SM2 密钥对失败: %w", err)
	}
	privBytes := make([]byte, 32)
	priv.D.FillBytes(privBytes)

	pubBytes := make([]byte, 65)
	pubBytes[0] = 0x04
	priv.X.FillBytes(pubBytes[1:33])
	priv.Y.FillBytes(pubBytes[33:65])

	return &SM2KeyPair{
		PublicKey:  hex.EncodeToString(pubBytes),
		PrivateKey: hex.EncodeToString(privBytes),
	}, nil
}

func parseSM2PublicKey(pubStr string) (*ecdsa.PublicKey, error) {
	s := strings.TrimSpace(pubStr)
	if s == "" {
		return nil, errors.New("公钥不能为空")
	}

	// 支持 PEM / X.509 Base64
	if strings.Contains(s, "-----BEGIN ") {
		block, _ := pem.Decode([]byte(s))
		if block != nil {
			pub, err := smx509.ParsePKIXPublicKey(block.Bytes)
			if err != nil {
				return nil, fmt.Errorf("不合法的 SM2 PEM 公钥: %w", err)
			}
			ecPub, ok := pub.(*ecdsa.PublicKey)
			if !ok || ecPub.Curve != sm2.P256() {
				return nil, errors.New("不合法的 SM2 公钥（非 SM2 P-256 曲线）")
			}
			return ecPub, nil
		}
	}

	cleanHex := cleanHexInput(s)
	if raw, err := hex.DecodeString(cleanHex); err == nil {
		if len(raw) == 64 {
			prefixed := make([]byte, 65)
			prefixed[0] = 0x04
			copy(prefixed[1:], raw)
			raw = prefixed
		}
		if (len(raw) == 65 && raw[0] == 0x04) || (len(raw) == 33 && (raw[0] == 0x02 || raw[0] == 0x03)) {
			pub, err := sm2.NewPublicKey(raw)
			if err != nil {
				return nil, fmt.Errorf("不合法的公钥: %w", err)
			}
			return pub, nil
		}
		if pub, err := smx509.ParsePKIXPublicKey(raw); err == nil {
			if ecPub, ok := pub.(*ecdsa.PublicKey); ok && ecPub.Curve == sm2.P256() {
				return ecPub, nil
			}
		}
	}

	// 尝试 Base64 编码的 X.509 或未压缩/压缩点
	if raw, err := decodeBase64Loose(s); err == nil {
		if pub, err := smx509.ParsePKIXPublicKey(raw); err == nil {
			if ecPub, ok := pub.(*ecdsa.PublicKey); ok && ecPub.Curve == sm2.P256() {
				return ecPub, nil
			}
		}
		if (len(raw) == 65 && raw[0] == 0x04) || (len(raw) == 33 && (raw[0] == 0x02 || raw[0] == 0x03)) {
			if pub, err := sm2.NewPublicKey(raw); err == nil {
				return pub, nil
			}
		}
	}

	return nil, errors.New("不合法的 SM2 公钥（需 128/130 位或 66 位压缩 Hex，或 SM2 X.509/PEM 格式）")
}

func parseSM2PrivateKey(privStr string) (*sm2.PrivateKey, error) {
	s := strings.TrimSpace(privStr)
	if s == "" {
		return nil, errors.New("私钥不能为空")
	}

	if strings.Contains(s, "-----BEGIN ") {
		block, _ := pem.Decode([]byte(s))
		if block != nil {
			return parseSM2PrivateKeyDER(block.Bytes)
		}
	}

	cleanHex := cleanHexInput(s)
	if raw, err := hex.DecodeString(cleanHex); err == nil {
		// 兼容 Java BigInteger.toByteArray() 产生的 33 字节带前导 0x00 私钥
		if len(raw) == 33 && raw[0] == 0x00 {
			raw = raw[1:]
		}
		if len(raw) > 0 && len(raw) <= 32 {
			d := new(big.Int).SetBytes(raw)
			priv, err := sm2.NewPrivateKeyFromInt(d)
			if err != nil {
				return nil, fmt.Errorf("不合法的私钥: %w", err)
			}
			return priv, nil
		}
		if priv, err := parseSM2PrivateKeyDER(raw); err == nil {
			return priv, nil
		}
	}

	if raw, err := decodeBase64Loose(s); err == nil {
		if priv, err := parseSM2PrivateKeyDER(raw); err == nil {
			return priv, nil
		}
	}

	return nil, errors.New("不合法的私钥（需 64 位 Hex 或 PKCS#8/PEM 格式）")
}

func parseSM2PrivateKeyDER(der []byte) (*sm2.PrivateKey, error) {
	if priv, err := smx509.ParsePKCS8PrivateKey(der); err == nil {
		if sm2Priv, ok := priv.(*sm2.PrivateKey); ok {
			return sm2Priv, nil
		}
		if ecPriv, ok := priv.(*ecdsa.PrivateKey); ok {
			return (&sm2.PrivateKey{}).FromECPrivateKey(ecPriv)
		}
	}
	if ecPriv, err := smx509.ParseECPrivateKey(der); err == nil {
		return (&sm2.PrivateKey{}).FromECPrivateKey(ecPriv)
	}
	return nil, errors.New("不合法的 SM2 DER 私钥")
}

// SM2Encrypt 使用 SM2 公钥加密。
// outputMode: "hex" (0), "bcd" (1), "base64" (2)
// cipherMode: "C1C3C2" (1), "C1C2C3" (2)
func SM2Encrypt(pubKeyHex, plaintext, outputMode, cipherMode, charset string) (string, error) {
	pub, err := parseSM2PublicKey(pubKeyHex)
	if err != nil {
		return "", err
	}
	data, err := encodeStringWithCharset(plaintext, charset)
	if err != nil {
		return "", err
	}
	if len(data) == 0 {
		return "", errors.New("待加密内容不能为空")
	}

	order := sm2.C1C3C2
	if strings.EqualFold(cipherMode, "C1C2C3") || cipherMode == "2" {
		order = sm2.C1C2C3
	}
	opts := sm2.NewPlainEncrypterOpts(sm2.MarshalUncompressed, order)
	cipherBytes, err := sm2.Encrypt(rand.Reader, pub, data, opts)
	if err != nil {
		return "", fmt.Errorf("SM2 加密失败: %w", err)
	}

	switch strings.ToLower(strings.TrimSpace(outputMode)) {
	case "", "0", "hex":
		return hex.EncodeToString(cipherBytes), nil
	case "1", "bcd":
		return strings.ToUpper(hex.EncodeToString(cipherBytes)), nil
	case "2", "base64":
		return base64.StdEncoding.EncodeToString(cipherBytes), nil
	default:
		return "", fmt.Errorf("不支持的输出模式: %s", outputMode)
	}
}

// SM2Decrypt 使用 SM2 私钥解密。
// inputMode: "hex" (0), "bcd" (1), "base64" (2)
// cipherMode: "C1C3C2" (1), "C1C2C3" (2)
func SM2Decrypt(privKeyHex, ciphertext, inputMode, cipherMode, charset string) (string, error) {
	priv, err := parseSM2PrivateKey(privKeyHex)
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

	order := sm2.C1C3C2
	if strings.EqualFold(cipherMode, "C1C2C3") || cipherMode == "2" {
		order = sm2.C1C2C3
	}
	opts := sm2.NewPlainDecrypterOpts(order)

	plainBytes, err := priv.Decrypt(nil, cipherBytes, opts)
	if err != nil && len(cipherBytes) > 0 && cipherBytes[0] == 0x30 {
		// 兼容 ASN.1 DER 编码密文
		if plainCT, errConv := sm2.ASN1Ciphertext2Plain(cipherBytes, sm2.NewPlainEncrypterOpts(sm2.MarshalUncompressed, order)); errConv == nil {
			if pAsn1, errAsn1 := priv.Decrypt(nil, plainCT, opts); errAsn1 == nil {
				plainBytes, err = pAsn1, nil
			}
		}
	}
	if err != nil && len(cipherBytes) >= 96 {
		// 无条件兼容省略 04 前缀的密文（消除 C1.X 首字节恰为 02/03/04/30 时的随机解密失败）
		prefixed := make([]byte, len(cipherBytes)+1)
		prefixed[0] = 0x04
		copy(prefixed[1:], cipherBytes)
		if p2, err2 := priv.Decrypt(nil, prefixed, opts); err2 == nil {
			plainBytes, err = p2, nil
		}
	}
	if err != nil {
		return "", errors.New("SM2 解密失败，请检查密文、私钥与 C1C3C2/C1C2C3 模式是否匹配")
	}

	return decodeBytesWithCharset(plainBytes, charset)
}
