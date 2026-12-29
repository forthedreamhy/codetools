package crypto

import (
	"crypto/aes"
	"crypto/cipher"
	"crypto/rand"
	"encoding/base64"
	"encoding/hex"
	"errors"
	"fmt"
	"strings"

	"github.com/emmansun/gmsm/sm4"
)

// SymmetricEncrypt 统一的 SM4 / AES 加密入口。
// algo: "SM4" | "AES"
// mode: "CBC" | "ECB" | "CFB" | "OFB" | "CTR"
// padding: "ZeroPadding" | "PKCS5Padding" | "PKCS7Padding" | "NoPadding" | "ISO10126Padding"
// outputFormat: "hex" | "base64"
func SymmetricEncrypt(algo, plaintext, key, iv, mode, padding, outputFormat, charset string) (string, error) {
	if key == "" {
		return "", errors.New("key 不能为空")
	}
	keyBytes := []byte(key)
	block, err := newSymmetricBlock(algo, keyBytes)
	if err != nil {
		return "", err
	}

	plainBytes, err := encodeStringWithCharset(plaintext, charset)
	if err != nil {
		return "", err
	}

	upperMode := strings.ToUpper(strings.TrimSpace(mode))
	if upperMode == "" {
		upperMode = "CBC"
	}

	// 流模式（CFB/OFB/CTR）不需要块填充；CBC/ECB 按 padding 处理
	var dataToEncrypt []byte
	if upperMode == "CBC" || upperMode == "ECB" {
		dataToEncrypt, err = padBlock(plainBytes, block.BlockSize(), padding)
		if err != nil {
			return "", err
		}
	} else {
		dataToEncrypt = plainBytes
	}

	cipherBytes, err := encryptWithMode(block, dataToEncrypt, []byte(iv), upperMode)
	if err != nil {
		return "", err
	}

	switch strings.ToLower(strings.TrimSpace(outputFormat)) {
	case "", "0", "hex":
		return hex.EncodeToString(cipherBytes), nil
	case "1", "base64":
		return base64.StdEncoding.EncodeToString(cipherBytes), nil
	default:
		return "", fmt.Errorf("不支持的输出格式: %s", outputFormat)
	}
}

// SymmetricDecrypt 统一的 SM4 / AES 解密入口。
func SymmetricDecrypt(algo, ciphertext, key, iv, mode, padding, inputFormat, charset string) (string, error) {
	if key == "" {
		return "", errors.New("key 不能为空")
	}
	ctStr := strings.TrimSpace(ciphertext)
	if ctStr == "" {
		return "", errors.New("密文不能为空")
	}

	keyBytes := []byte(key)
	block, err := newSymmetricBlock(algo, keyBytes)
	if err != nil {
		return "", err
	}

	var cipherBytes []byte
	switch strings.ToLower(strings.TrimSpace(inputFormat)) {
	case "", "0", "hex":
		cipherBytes, err = hex.DecodeString(cleanHexInput(ctStr))
		if err != nil {
			return "", fmt.Errorf("不合法的 Hex 密文: %w", err)
		}
	case "1", "base64":
		cipherBytes, err = decodeBase64Loose(ctStr)
		if err != nil {
			return "", fmt.Errorf("不合法的 Base64 密文: %w", err)
		}
	default:
		return "", fmt.Errorf("不支持的输入格式: %s", inputFormat)
	}

	upperMode := strings.ToUpper(strings.TrimSpace(mode))
	if upperMode == "" {
		upperMode = "CBC"
	}

	plainPadded, err := decryptWithMode(block, cipherBytes, []byte(iv), upperMode)
	if err != nil {
		return "", err
	}

	var plainBytes []byte
	if upperMode == "CBC" || upperMode == "ECB" {
		plainBytes, err = unpadBlock(plainPadded, block.BlockSize(), padding)
		if err != nil {
			return "", err
		}
	} else {
		plainBytes = plainPadded
	}

	return decodeBytesWithCharset(plainBytes, charset)
}

func newSymmetricBlock(algo string, keyBytes []byte) (cipher.Block, error) {
	switch strings.ToUpper(strings.TrimSpace(algo)) {
	case "SM4":
		if len(keyBytes) != sm4.BlockSize {
			return nil, fmt.Errorf("不合法的 SM4 key（需 16 字节，当前 %d 字节）", len(keyBytes))
		}
		return sm4.NewCipher(keyBytes)
	case "AES":
		if len(keyBytes) != 16 && len(keyBytes) != 24 && len(keyBytes) != 32 {
			return nil, fmt.Errorf("不合法的 AES key（需 16/24/32 字节，当前 %d 字节）", len(keyBytes))
		}
		return aes.NewCipher(keyBytes)
	default:
		return nil, fmt.Errorf("不支持的对称算法: %s", algo)
	}
}

func encryptWithMode(block cipher.Block, src, iv []byte, mode string) ([]byte, error) {
	bs := block.BlockSize()
	switch mode {
	case "ECB":
		if len(src)%bs != 0 {
			return nil, fmt.Errorf("ECB 加密数据长度必须是 %d 的整数倍", bs)
		}
		dst := make([]byte, len(src))
		for i := 0; i < len(src); i += bs {
			block.Encrypt(dst[i:i+bs], src[i:i+bs])
		}
		return dst, nil
	case "CBC":
		if len(iv) != bs {
			return nil, fmt.Errorf("不合法的 iv（CBC 模式需 %d 字节，当前 %d 字节）", bs, len(iv))
		}
		if len(src)%bs != 0 {
			return nil, fmt.Errorf("CBC 加密数据长度必须是 %d 的整数倍", bs)
		}
		dst := make([]byte, len(src))
		cipher.NewCBCEncrypter(block, iv).CryptBlocks(dst, src)
		return dst, nil
	case "CFB":
		if len(iv) != bs {
			return nil, fmt.Errorf("不合法的 iv（CFB 模式需 %d 字节，当前 %d 字节）", bs, len(iv))
		}
		dst := make([]byte, len(src))
		cipher.NewCFBEncrypter(block, iv).XORKeyStream(dst, src)
		return dst, nil
	case "OFB":
		if len(iv) != bs {
			return nil, fmt.Errorf("不合法的 iv（OFB 模式需 %d 字节，当前 %d 字节）", bs, len(iv))
		}
		dst := make([]byte, len(src))
		cipher.NewOFB(block, iv).XORKeyStream(dst, src)
		return dst, nil
	case "CTR":
		if len(iv) != bs {
			return nil, fmt.Errorf("不合法的 iv（CTR 模式需 %d 字节，当前 %d 字节）", bs, len(iv))
		}
		dst := make([]byte, len(src))
		cipher.NewCTR(block, iv).XORKeyStream(dst, src)
		return dst, nil
	default:
		return nil, fmt.Errorf("不支持的加密模式: %s", mode)
	}
}

func decryptWithMode(block cipher.Block, src, iv []byte, mode string) ([]byte, error) {
	bs := block.BlockSize()
	switch mode {
	case "ECB":
		if len(src) == 0 || len(src)%bs != 0 {
			return nil, fmt.Errorf("ECB 密文长度必须是 %d 的整数倍", bs)
		}
		dst := make([]byte, len(src))
		for i := 0; i < len(src); i += bs {
			block.Decrypt(dst[i:i+bs], src[i:i+bs])
		}
		return dst, nil
	case "CBC":
		if len(iv) != bs {
			return nil, fmt.Errorf("不合法的 iv（CBC 模式需 %d 字节，当前 %d 字节）", bs, len(iv))
		}
		if len(src) == 0 || len(src)%bs != 0 {
			return nil, fmt.Errorf("CBC 密文长度必须是 %d 的整数倍", bs)
		}
		dst := make([]byte, len(src))
		cipher.NewCBCDecrypter(block, iv).CryptBlocks(dst, src)
		return dst, nil
	case "CFB":
		if len(iv) != bs {
			return nil, fmt.Errorf("不合法的 iv（CFB 模式需 %d 字节，当前 %d 字节）", bs, len(iv))
		}
		dst := make([]byte, len(src))
		cipher.NewCFBDecrypter(block, iv).XORKeyStream(dst, src)
		return dst, nil
	case "OFB":
		if len(iv) != bs {
			return nil, fmt.Errorf("不合法的 iv（OFB 模式需 %d 字节，当前 %d 字节）", bs, len(iv))
		}
		dst := make([]byte, len(src))
		cipher.NewOFB(block, iv).XORKeyStream(dst, src)
		return dst, nil
	case "CTR":
		if len(iv) != bs {
			return nil, fmt.Errorf("不合法的 iv（CTR 模式需 %d 字节，当前 %d 字节）", bs, len(iv))
		}
		dst := make([]byte, len(src))
		cipher.NewCTR(block, iv).XORKeyStream(dst, src)
		return dst, nil
	default:
		return nil, fmt.Errorf("不支持的加密模式: %s", mode)
	}
}

func normalizePadding(padding string) string {
	switch strings.ToLower(strings.TrimSpace(padding)) {
	case "0", "nopadding":
		return "NoPadding"
	case "", "1", "zeropadding":
		return "ZeroPadding"
	case "2", "iso10126padding":
		return "ISO10126Padding"
	case "5", "pkcs5padding", "pkcs7padding":
		return "PKCS5Padding"
	default:
		return padding
	}
}

func padBlock(src []byte, blockSize int, padding string) ([]byte, error) {
	switch normalizePadding(padding) {
	case "NoPadding":
		if len(src)%blockSize != 0 {
			return nil, fmt.Errorf("NoPadding 模式下明文字节长度(%d)必须是 %d 的整数倍", len(src), blockSize)
		}
		dst := make([]byte, len(src))
		copy(dst, src)
		return dst, nil
	case "ZeroPadding":
		// 对齐 Hutool SymmetricCrypto ZeroPadding：长度不是 blockSize 倍数时补 0x00；空串补一个块，整块倍数不额外补块
		rem := len(src) % blockSize
		if len(src) > 0 && rem == 0 {
			dst := make([]byte, len(src))
			copy(dst, src)
			return dst, nil
		}
		padLen := blockSize - rem
		dst := make([]byte, len(src)+padLen)
		copy(dst, src)
		return dst, nil
	case "PKCS5Padding":
		padLen := blockSize - (len(src) % blockSize)
		dst := make([]byte, len(src)+padLen)
		copy(dst, src)
		for i := len(src); i < len(dst); i++ {
			dst[i] = byte(padLen)
		}
		return dst, nil
	case "ISO10126Padding":
		padLen := blockSize - (len(src) % blockSize)
		dst := make([]byte, len(src)+padLen)
		copy(dst, src)
		if padLen > 1 {
			if _, err := rand.Read(dst[len(src) : len(dst)-1]); err != nil {
				return nil, err
			}
		}
		dst[len(dst)-1] = byte(padLen)
		return dst, nil
	default:
		return nil, fmt.Errorf("对称分组加密不支持填充模式: %s", padding)
	}
}

func unpadBlock(src []byte, blockSize int, padding string) ([]byte, error) {
	if len(src) == 0 {
		return src, nil
	}
	switch normalizePadding(padding) {
	case "NoPadding":
		return src, nil
	case "ZeroPadding":
		end := len(src)
		for end > 0 && src[end-1] == 0x00 {
			end--
		}
		return src[:end], nil
	case "PKCS5Padding":
		padLen := int(src[len(src)-1])
		if padLen <= 0 || padLen > blockSize || padLen > len(src) {
			return nil, errors.New("PKCS5/PKCS7 解密去填充失败，请检查密钥、IV、模式或填充方式")
		}
		for i := len(src) - padLen; i < len(src); i++ {
			if int(src[i]) != padLen {
				return nil, errors.New("PKCS5/PKCS7 解密去填充校验失败，请检查密钥、IV、模式或填充方式")
			}
		}
		return src[:len(src)-padLen], nil
	case "ISO10126Padding":
		padLen := int(src[len(src)-1])
		if padLen <= 0 || padLen > blockSize || padLen > len(src) {
			return nil, errors.New("ISO10126 解密去填充失败，请检查密钥、IV、模式或填充方式")
		}
		return src[:len(src)-padLen], nil
	default:
		return nil, fmt.Errorf("对称分组解密不支持填充模式: %s", padding)
	}
}
