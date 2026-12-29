use chrono::Local;
use rand::RngExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// 本地保存的密钥预设配置（不会硬编码进二进制）。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KeyPreset {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub algo: String, // SM2 | SM4 | AES | RSA
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub public_key: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub private_key: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub iv: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mode: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub padding: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub cipher_mode: String, // C1C3C2 | C1C2C3
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub output_type: String, // hex | base64 | bcd
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub remark: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub updated_at: String,
}

/// 负责读写本地 `codetools-presets.json`。
pub struct Store {
    mu: Mutex<()>,
    file_path: PathBuf,
}

impl Default for Store {
    fn default() -> Self {
        Self::new()
    }
}

impl Store {
    /// 创建本地密钥预设存储，默认保存于可执行文件同目录的 `codetools-presets.json`。
    pub fn new() -> Self {
        let dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        Self {
            mu: Mutex::new(()),
            file_path: dir.join("codetools-presets.json"),
        }
    }

    pub fn with_path(file_path: PathBuf) -> Self {
        Self {
            mu: Mutex::new(()),
            file_path,
        }
    }

    /// 返回当前预设文件的磁盘路径。
    pub fn file_path(&self) -> String {
        self.file_path.to_string_lossy().into_owned()
    }

    /// 读取全部本地预设。文件不存在时返回空 Vec。
    pub fn list(&self) -> Result<Vec<KeyPreset>, String> {
        let _guard = self.mu.lock().map_err(|_| "预设存储锁异常".to_string())?;
        self.read_locked()
    }

    /// 新增或更新一条预设（按 ID 匹配，无 ID 时自动生成）。
    pub fn save(&self, mut item: KeyPreset) -> Result<Vec<KeyPreset>, String> {
        sanitize_preset(&mut item)?;

        let _guard = self.mu.lock().map_err(|_| "预设存储锁异常".to_string())?;
        let mut items = self.read_locked()?;

        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        item.updated_at = now;
        if item.id.is_empty() {
            item.id = new_preset_id();
            items.push(item);
        } else if let Some(existing) = items.iter_mut().find(|it| it.id == item.id) {
            *existing = item;
        } else {
            items.push(item);
        }

        self.write_locked(&items)?;
        Ok(items)
    }

    /// 按 ID 删除预设。
    pub fn delete(&self, id: &str) -> Result<Vec<KeyPreset>, String> {
        let _guard = self.mu.lock().map_err(|_| "预设存储锁异常".to_string())?;
        let mut items = self.read_locked()?;
        items.retain(|it| it.id != id);
        self.write_locked(&items)?;
        Ok(items)
    }

    /// 从 JSON 字符串合并导入预设。
    pub fn import_json(&self, raw_json: &str) -> Result<Vec<KeyPreset>, String> {
        let incoming: Vec<KeyPreset> =
            serde_json::from_str(raw_json).map_err(|e| format!("JSON 解析失败: {e}"))?;

        let _guard = self.mu.lock().map_err(|_| "预设存储锁异常".to_string())?;
        let mut items = self.read_locked()?;

        let mut idx_by_id: HashMap<String, usize> = items
            .iter()
            .enumerate()
            .map(|(i, it)| (it.id.clone(), i))
            .collect();
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

        for mut inc in incoming {
            if sanitize_preset(&mut inc).is_err() {
                continue;
            }
            if inc.id.is_empty() {
                inc.id = new_preset_id();
            }
            inc.updated_at = now.clone();
            if let Some(&idx) = idx_by_id.get(&inc.id) {
                items[idx] = inc;
            } else {
                idx_by_id.insert(inc.id.clone(), items.len());
                items.push(inc);
            }
        }

        self.write_locked(&items)?;
        Ok(items)
    }

    /// 导出全部预设为格式化 JSON。
    pub fn export_json(&self) -> Result<String, String> {
        let items = self.list()?;
        serde_json::to_string_pretty(&items).map_err(|e| format!("序列化预设失败: {e}"))
    }

    fn read_locked(&self) -> Result<Vec<KeyPreset>, String> {
        let data = match fs::read(&self.file_path) {
            Ok(d) => d,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("读取预设文件失败: {e}")),
        };
        if data.is_empty() {
            return Ok(Vec::new());
        }
        let parsed: Option<Vec<KeyPreset>> =
            serde_json::from_slice(&data).map_err(|e| format!("解析预设文件失败: {e}"))?;
        Ok(parsed.unwrap_or_default())
    }

    fn write_locked(&self, items: &[KeyPreset]) -> Result<(), String> {
        let data =
            serde_json::to_vec_pretty(items).map_err(|e| format!("序列化预设失败: {e}"))?;
        let dir = self
            .file_path
            .parent()
            .unwrap_or_else(|| Path::new("."));
        let mut rng = rand::rng();
        let suffix: u64 = rng.random();
        let tmp_path = dir.join(format!("codetools-presets-{suffix:016x}.tmp"));

        let write_result = (|| -> std::io::Result<()> {
            let mut f = fs::File::create(&tmp_path)?;
            f.write_all(&data)?;
            f.sync_all()?;
            Ok(())
        })();

        if let Err(e) = write_result {
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("写入临时预设文件失败: {e}"));
        }

        if let Err(e) = fs::rename(&tmp_path, &self.file_path) {
            // Windows 上若目标文件已存在，某些环境 rename 可能冲突，回退先删后移
            #[cfg(windows)]
            {
                if self.file_path.exists() {
                    let _ = fs::remove_file(&self.file_path);
                    if fs::rename(&tmp_path, &self.file_path).is_ok() {
                        return Ok(());
                    }
                }
            }
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("替换预设文件失败: {e}"));
        }
        Ok(())
    }
}

fn new_preset_id() -> String {
    let mut rng = rand::rng();
    let mut b = [0u8; 8];
    for byte in &mut b {
        *byte = rng.random();
    }
    format!("p_{}", hex::encode(b))
}

fn sanitize_preset(item: &mut KeyPreset) -> Result<(), String> {
    item.name = item.name.trim().to_string();
    if item.name.is_empty() {
        return Err("预设名称不能为空".to_string());
    }
    item.algo = item.algo.trim().to_ascii_uppercase();
    match item.algo.as_str() {
        "SM2" | "SM4" | "AES" | "RSA" => {}
        _ => return Err(format!("不支持的算法类型: {}", item.algo)),
    }
    if !item.mode.is_empty() {
        item.mode = item.mode.trim().to_ascii_uppercase();
        match item.mode.as_str() {
            "CBC" | "ECB" | "CFB" | "OFB" | "CTR" => {}
            _ => return Err(format!("不支持的分组模式: {}", item.mode)),
        }
    }
    if !item.padding.is_empty() {
        item.padding = item.padding.trim().to_string();
        match item.padding.as_str() {
            "ZeroPadding" | "PKCS5Padding" | "PKCS7Padding" | "NoPadding" | "ISO10126Padding" => {}
            _ => return Err(format!("不支持的填充模式: {}", item.padding)),
        }
    }
    if !item.cipher_mode.is_empty() {
        item.cipher_mode = item.cipher_mode.trim().to_ascii_uppercase();
        if item.cipher_mode != "C1C3C2" && item.cipher_mode != "C1C2C3" {
            return Err(format!("不支持的密文顺序: {}", item.cipher_mode));
        }
    }
    if !item.output_type.is_empty() {
        item.output_type = item.output_type.trim().to_ascii_lowercase();
        match item.output_type.as_str() {
            "hex" | "base64" | "bcd" => {}
            _ => return Err(format!("不支持的输出格式: {}", item.output_type)),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preset_import_no_collision_and_sanitize() {
        let mut rng = rand::rng();
        let rand_id: u64 = rng.random();
        let dir = std::env::temp_dir().join(format!("codetools_preset_test_{rand_id:x}"));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("codetools-presets.json");
        let st = Store::with_path(path.clone());

        let raw = r#"[
            {"name":"p1","algo":"SM4","mode":"CBC","key":"1234567890123456"},
            {"name":"p2","algo":"AES","mode":"ECB","key":"1234567890123456"},
            {"name":"bad","algo":"<img src=x onerror=alert(1)>","mode":"CBC"}
        ]"#;
        let items = st.import_json(raw).unwrap();
        assert_eq!(items.len(), 2);
        assert_ne!(items[0].id, items[1].id);

        // 文件内容为 null 时应返回空切片
        fs::write(&path, "null").unwrap();
        let listed = st.list().unwrap();
        assert!(listed.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }
}
