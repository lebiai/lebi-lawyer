use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identity {
    pub version: i32,
    pub name: String,
    pub role: String,
    pub practice_areas: Vec<String>,
    pub preferred_courts: Vec<String>,
    pub preferences: Preferences,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preferences {
    pub output_style: String,
    pub detail_level: i32,
    pub auto_summarize: bool,
}

impl Default for Identity {
    fn default() -> Self {
        Self {
            version: 1,
            name: String::new(),
            role: "lawyer".to_string(),
            practice_areas: Vec::new(),
            preferred_courts: Vec::new(),
            preferences: Preferences::default(),
        }
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            output_style: "detailed".to_string(),
            detail_level: 3,
            auto_summarize: true,
        }
    }
}

impl Identity {
    /// 格式化为系统提示词片段
    pub fn to_prompt(&self) -> String {
        let mut s = String::new();
        s.push_str("## 用户身份\n");
        if !self.name.is_empty() {
            s.push_str(&format!("姓名: {}\n", self.name));
        }
        s.push_str(&format!("角色: {}\n", self.role));
        if !self.practice_areas.is_empty() {
            s.push_str(&format!("业务领域: {}\n", self.practice_areas.join(", ")));
        }
        if !self.preferred_courts.is_empty() {
            s.push_str(&format!("常用法院: {}\n", self.preferred_courts.join(", ")));
        }
        s.push_str(&format!(
            "输出风格: {} (详细程度 {}/5)\n",
            self.preferences.output_style,
            self.preferences.detail_level
        ));
        s
    }
}

fn identity_path() -> PathBuf {
    hermes_core::data_path("identity.yaml")
}

/// 加载身份信息，文件不存在时创建默认值
pub fn load_identity() -> Identity {
    let path = identity_path();
    if !path.exists() {
        let identity = Identity::default();
        let _ = save_identity(&identity);
        return identity;
    }

    match std::fs::read_to_string(&path) {
        Ok(content) => {
            serde_yaml::from_str(&content).unwrap_or_else(|e| {
                tracing::warn!(error=%e, path=%path.display(), "identity.yaml 解析失败，使用默认值");
                Identity::default()
            })
        }
        Err(e) => {
            tracing::warn!(error=%e, path=%path.display(), "identity.yaml 读取失败");
            Identity::default()
        }
    }
}

/// 保存身份信息
pub fn save_identity(identity: &Identity) -> Result<(), String> {
    let path = identity_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let yaml = serde_yaml::to_string(identity).map_err(|e| e.to_string())?;
    std::fs::write(&path, yaml).map_err(|e| e.to_string())
}
