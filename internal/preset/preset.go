package preset

import (
	"crypto/rand"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"time"
)

// KeyPreset 表示一条本地保存的密钥预设配置（不会硬编码进二进制）。
type KeyPreset struct {
	ID         string `json:"id"`
	Name       string `json:"name"`
	Algo       string `json:"algo"` // SM2 | SM4 | AES | RSA
	PublicKey  string `json:"publicKey,omitempty"`
	PrivateKey string `json:"privateKey,omitempty"`
	Key        string `json:"key,omitempty"`
	IV         string `json:"iv,omitempty"`
	Mode       string `json:"mode,omitempty"`
	Padding    string `json:"padding,omitempty"`
	CipherMode string `json:"cipherMode,omitempty"` // C1C3C2 | C1C2C3
	OutputType string `json:"outputType,omitempty"` // hex | base64 | bcd
	Remark     string `json:"remark,omitempty"`
	UpdatedAt  string `json:"updatedAt,omitempty"`
}

// Store 负责读写本地 codetools-presets.json。
type Store struct {
	mu       sync.Mutex
	filePath string
}

// NewStore 创建本地密钥预设存储，默认保存于可执行文件同目录的 codetools-presets.json。
func NewStore() *Store {
	exe, err := os.Executable()
	var dir string
	if err == nil {
		dir = filepath.Dir(exe)
	} else {
		dir, _ = os.Getwd()
	}
	return &Store{
		filePath: filepath.Join(dir, "codetools-presets.json"),
	}
}

// FilePath 返回当前预设文件的磁盘路径。
func (s *Store) FilePath() string {
	return s.filePath
}

// List 读取全部本地预设。文件不存在时返回空切片。
func (s *Store) List() ([]KeyPreset, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.readLocked()
}

func newPresetID() string {
	var b [8]byte
	if _, err := rand.Read(b[:]); err == nil {
		return "p_" + hex.EncodeToString(b[:])
	}
	return fmt.Sprintf("p_%d", time.Now().UnixNano())
}

func sanitizePreset(item *KeyPreset) error {
	item.Name = strings.TrimSpace(item.Name)
	if item.Name == "" {
		return errors.New("预设名称不能为空")
	}
	item.Algo = strings.ToUpper(strings.TrimSpace(item.Algo))
	switch item.Algo {
	case "SM2", "SM4", "AES", "RSA":
	default:
		return fmt.Errorf("不支持的算法类型: %s", item.Algo)
	}
	if item.Mode != "" {
		item.Mode = strings.ToUpper(strings.TrimSpace(item.Mode))
		switch item.Mode {
		case "CBC", "ECB", "CFB", "OFB", "CTR":
		default:
			return fmt.Errorf("不支持的分组模式: %s", item.Mode)
		}
	}
	if item.Padding != "" {
		item.Padding = strings.TrimSpace(item.Padding)
		switch item.Padding {
		case "ZeroPadding", "PKCS5Padding", "PKCS7Padding", "NoPadding", "ISO10126Padding":
		default:
			return fmt.Errorf("不支持的填充模式: %s", item.Padding)
		}
	}
	if item.CipherMode != "" {
		item.CipherMode = strings.ToUpper(strings.TrimSpace(item.CipherMode))
		if item.CipherMode != "C1C3C2" && item.CipherMode != "C1C2C3" {
			return fmt.Errorf("不支持的密文顺序: %s", item.CipherMode)
		}
	}
	if item.OutputType != "" {
		item.OutputType = strings.ToLower(strings.TrimSpace(item.OutputType))
		switch item.OutputType {
		case "hex", "base64", "bcd":
		default:
			return fmt.Errorf("不支持的输出格式: %s", item.OutputType)
		}
	}
	return nil
}

// Save 新增或更新一条预设（按 ID 匹配，无 ID 时自动生成）。
func (s *Store) Save(item KeyPreset) ([]KeyPreset, error) {
	if err := sanitizePreset(&item); err != nil {
		return nil, err
	}

	s.mu.Lock()
	defer s.mu.Unlock()

	items, err := s.readLocked()
	if err != nil {
		return nil, err
	}

	now := time.Now().Format("2006-01-02 15:04:05")
	item.UpdatedAt = now
	if item.ID == "" {
		item.ID = newPresetID()
		items = append(items, item)
	} else {
		updated := false
		for i := range items {
			if items[i].ID == item.ID {
				items[i] = item
				updated = true
				break
			}
		}
		if !updated {
			items = append(items, item)
		}
	}

	if err := s.writeLocked(items); err != nil {
		return nil, err
	}
	return items, nil
}

// Delete 按 ID 删除预设。
func (s *Store) Delete(id string) ([]KeyPreset, error) {
	s.mu.Lock()
	defer s.mu.Unlock()

	items, err := s.readLocked()
	if err != nil {
		return nil, err
	}
	filtered := make([]KeyPreset, 0, len(items))
	for _, it := range items {
		if it.ID != id {
			filtered = append(filtered, it)
		}
	}
	if err := s.writeLocked(filtered); err != nil {
		return nil, err
	}
	return filtered, nil
}

// ImportJSON 从 JSON 字符串合并导入预设。
func (s *Store) ImportJSON(rawJSON string) ([]KeyPreset, error) {
	var incoming []KeyPreset
	if err := json.Unmarshal([]byte(rawJSON), &incoming); err != nil {
		return nil, fmt.Errorf("JSON 解析失败: %w", err)
	}
	s.mu.Lock()
	defer s.mu.Unlock()

	items, err := s.readLocked()
	if err != nil {
		return nil, err
	}
	idxByID := make(map[string]int, len(items))
	for i, it := range items {
		idxByID[it.ID] = i
	}
	now := time.Now().Format("2006-01-02 15:04:05")
	for _, inc := range incoming {
		if err := sanitizePreset(&inc); err != nil {
			continue
		}
		if inc.ID == "" {
			inc.ID = newPresetID()
		}
		inc.UpdatedAt = now
		if idx, exists := idxByID[inc.ID]; exists {
			items[idx] = inc
		} else {
			idxByID[inc.ID] = len(items)
			items = append(items, inc)
		}
	}
	if err := s.writeLocked(items); err != nil {
		return nil, err
	}
	return items, nil
}

// ExportJSON 导出全部预设为格式化 JSON。
func (s *Store) ExportJSON() (string, error) {
	items, err := s.List()
	if err != nil {
		return "", err
	}
	data, err := json.MarshalIndent(items, "", "  ")
	if err != nil {
		return "", err
	}
	return string(data), nil
}

func (s *Store) readLocked() ([]KeyPreset, error) {
	data, err := os.ReadFile(s.filePath)
	if err != nil {
		if os.IsNotExist(err) {
			return []KeyPreset{}, nil
		}
		return nil, fmt.Errorf("读取预设文件失败: %w", err)
	}
	if len(data) == 0 {
		return []KeyPreset{}, nil
	}
	var items []KeyPreset
	if err := json.Unmarshal(data, &items); err != nil {
		return nil, fmt.Errorf("解析预设文件失败: %w", err)
	}
	if items == nil {
		return []KeyPreset{}, nil
	}
	return items, nil
}

func (s *Store) writeLocked(items []KeyPreset) error {
	if items == nil {
		items = []KeyPreset{}
	}
	data, err := json.MarshalIndent(items, "", "  ")
	if err != nil {
		return err
	}
	dir := filepath.Dir(s.filePath)
	tmp, err := os.CreateTemp(dir, "codetools-presets-*.tmp")
	if err != nil {
		return fmt.Errorf("创建临时预设文件失败: %w", err)
	}
	tmpName := tmp.Name()
	if _, err := tmp.Write(data); err != nil {
		_ = tmp.Close()
		_ = os.Remove(tmpName)
		return fmt.Errorf("写入临时预设文件失败: %w", err)
	}
	if err := tmp.Sync(); err != nil {
		_ = tmp.Close()
		_ = os.Remove(tmpName)
		return fmt.Errorf("同步临时预设文件失败: %w", err)
	}
	if err := tmp.Close(); err != nil {
		_ = os.Remove(tmpName)
		return fmt.Errorf("关闭临时预设文件失败: %w", err)
	}
	if err := os.Rename(tmpName, s.filePath); err != nil {
		_ = os.Remove(tmpName)
		return fmt.Errorf("替换预设文件失败: %w", err)
	}
	return nil
}
