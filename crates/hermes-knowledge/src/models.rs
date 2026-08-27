use serde::{Deserialize, Serialize};

// 类型枚举 — 受控词汇，不可任意扩展
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryType {
    Case,            // 判例索引
    Statute,         // 法条
    Interpretation,  // 司法解释
    Rule,            // 裁判规则
    Strategy,        // 诉讼策略
    Risk,            // 风险提示
    Preference,      // 用户偏好
    Pattern,         // 模式标签
    Playbook,        // 案型经验包（E3：多案归纳，用户确认）
    Evidence,        // 采信教训事件（E4：路径内可计数，不替代举证路线）
}

impl EntryType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EntryType::Case => "case",
            EntryType::Statute => "statute",
            EntryType::Interpretation => "interpretation",
            EntryType::Rule => "rule",
            EntryType::Strategy => "strategy",
            EntryType::Risk => "risk",
            EntryType::Preference => "preference",
            EntryType::Pattern => "pattern",
            EntryType::Playbook => "playbook",
            EntryType::Evidence => "evidence",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "case" => Some(EntryType::Case),
            "statute" => Some(EntryType::Statute),
            "interpretation" => Some(EntryType::Interpretation),
            "rule" => Some(EntryType::Rule),
            "strategy" => Some(EntryType::Strategy),
            "risk" => Some(EntryType::Risk),
            "preference" => Some(EntryType::Preference),
            "pattern" => Some(EntryType::Pattern),
            "playbook" => Some(EntryType::Playbook),
            "evidence" => Some(EntryType::Evidence),
            _ => None,
        }
    }

    pub fn all() -> &'static [EntryType] {
        &[
            EntryType::Case,
            EntryType::Statute,
            EntryType::Interpretation,
            EntryType::Rule,
            EntryType::Strategy,
            EntryType::Risk,
            EntryType::Preference,
            EntryType::Pattern,
            EntryType::Playbook,
            EntryType::Evidence,
        ]
    }
}

// 知识条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeEntry {
    pub id: String,
    pub entry_type: String,
    pub title: String,
    pub content: String,
    pub summary: String,
    pub source_ref: String,
    pub tags: Vec<String>,
    pub metadata: serde_json::Value,
    pub created_at: String,
    pub updated_at: Option<String>,
    pub version: i32,
    pub superseded_by: String,
    pub is_active: bool,
}

impl KnowledgeEntry {
    pub fn new(
        entry_type: EntryType,
        title: &str,
        content: &str,
    ) -> Self {
        Self {
            id: format!("kb_{}", uuid::Uuid::new_v4().simple()),
            entry_type: entry_type.as_str().to_string(),
            title: title.to_string(),
            content: content.to_string(),
            summary: String::new(),
            source_ref: String::new(),
            tags: Vec::new(),
            metadata: serde_json::Value::Object(serde_json::Map::new()),
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: None,
            version: 1,
            superseded_by: String::new(),
            is_active: true,
        }
    }

    pub fn with_summary(mut self, summary: &str) -> Self {
        self.summary = summary.to_string();
        self
    }

    pub fn with_source(mut self, source: &str) -> Self {
        self.source_ref = source.to_string();
        self
    }

    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    pub fn with_metadata(mut self, meta: serde_json::Value) -> Self {
        self.metadata = meta;
        self
    }
}

// 关系
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeRelation {
    pub source_id: String,
    pub target_id: String,
    pub relation_type: String,
}
