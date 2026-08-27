//! Case-analysis completeness gate (product: no silent partial finish).

/// Whether this user turn should be treated as judgment-document deep analysis.
pub fn is_case_analysis_intent(user_query: &str) -> bool {
    crate::context::should_force_case_analysis(user_query)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseReportGate {
    pub has_focus: bool,
    pub has_evidence: bool,
    pub has_law: bool,
    /// E1+：文末【经验弹药】— 可沉淀的硬门槛
    pub has_ammo: bool,
    pub char_count: usize,
}

impl CaseReportGate {
    pub fn evaluate(text: &str) -> Self {
        let t = text;
        Self {
            has_focus: t.contains("争议焦点") || t.contains("核心争议"),
            has_evidence: t.contains("证据链")
                || (t.contains("证据")
                    && (t.contains("采信") || t.contains("原告") || t.contains("被告"))),
            has_law: t.contains("法律路径")
                || t.contains("引用法条")
                || (t.contains("法条")
                    && (t.contains("民法典") || t.contains("诉讼法") || t.contains("适用"))),
            has_ammo: t.contains("【经验弹药】")
                || t.contains("experience-ammo-v1")
                || t.contains("经验弹药】experience-ammo"),
            char_count: t.chars().count(),
        }
    }

    /// Deep chapters present (evidence + law path). Used mid-pipeline.
    pub fn is_deep_complete(&self) -> bool {
        self.char_count >= 500 && self.has_focus && self.has_evidence && self.has_law
    }

    /// Full report: deep + ammo appendix. Auto-continue stops only when this is true
    /// (unless user cancelled). MaxTokens still forces continue when incomplete.
    pub fn is_report_complete(&self) -> bool {
        self.is_deep_complete() && self.has_ammo
    }

    /// Missing pieces for user-facing / continue prompt.
    pub fn missing_labels(&self) -> Vec<&'static str> {
        let mut m = Vec::new();
        if !self.has_focus {
            m.push("争议焦点");
        }
        if !self.has_evidence {
            m.push("证据链");
        }
        if !self.has_law {
            m.push("法律路径");
        }
        if self.char_count < 500 {
            m.push("足够篇幅的深度正文");
        }
        if !self.has_ammo {
            m.push("文末【经验弹药】");
        }
        m
    }

    pub fn continue_user_prompt(&self) -> String {
        let missing = self.missing_labels().join("、");
        format!(
            "【系统续写指令 · 用户已要求裁判文书深度分析】\n\
             上一轮输出不完整，缺少：{missing}。\n\
             请**立刻从断点继续**补全，规则：\n\
             1. **禁止**重写已输出的速览/基本信息/争议焦点全文；\n\
             2. 若缺证据链：写 `## 四、证据链分析`（双方逐条，含采信状态）；\n\
             3. 若缺法律路径：写 `## 五、法律路径`（实体法；有程序则写程序法）；\n\
             4. 实战启示或推理链条至少其一（若尚未写）；\n\
             5. **必须**以 `## 【经验弹药】experience-ammo-v1` 结尾（可溯源本案，禁止通识凑步数）；\n\
             6. 不要 knowledge_save；不要声称已入库或已导出 Word。\n\
             基于对话中的裁判文书原文继续。"
        )
    }

    /// Whether the engine should schedule another auto-continue turn.
    pub fn needs_auto_continue(&self, hit_max_tokens: bool) -> bool {
        if self.is_report_complete() {
            // Complete content but model hit length mid-tail → still continue once
            // only if ammo missing; if complete, MaxTokens on last token is rare.
            return false;
        }
        // Incomplete chapters, or cut off by max_tokens before complete.
        hit_max_tokens || !self.is_deep_complete() || !self.has_ammo
    }
}

/// Collect assistant-visible text from turn messages.
pub fn collect_assistant_text(messages: &[hermes_core::Message]) -> String {
    let mut out = String::new();
    for m in messages {
        if m.role != hermes_core::Role::Assistant {
            continue;
        }
        for b in &m.content {
            if let hermes_core::ContentBlock::Text { text } = b {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(text);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overview_incomplete() {
        let g = CaseReportGate::evaluate(
            "本案是一起纠纷。案号（2024）京01民终1号。双方争议较大，概述如下。",
        );
        assert!(!g.is_deep_complete());
        assert!(!g.is_report_complete());
        assert!(!g.missing_labels().is_empty());
        assert!(g.needs_auto_continue(false));
    }

    #[test]
    fn deep_without_ammo_not_report_complete() {
        let text = format!(
            "争议焦点：是否违约\n{}\n证据链分析：原告转账记录 fully_admitted\n法律路径：适用民法典合同编\n引用法条：中华人民共和国民法典第五百七十七条\n",
            "详".repeat(500)
        );
        let g = CaseReportGate::evaluate(&text);
        assert!(g.is_deep_complete(), "{g:?}");
        assert!(!g.is_report_complete(), "ammo required");
        assert!(g.missing_labels().contains(&"文末【经验弹药】"));
        assert!(g.needs_auto_continue(false));
    }

    #[test]
    fn full_with_ammo_complete() {
        let text = format!(
            "争议焦点：是否违约\n{}\n证据链分析：原告转账记录 fully_admitted\n法律路径：适用民法典\n引用法条：民法典\n## 【经验弹药】experience-ammo-v1\n- 案号：x\n",
            "详".repeat(500)
        );
        let g = CaseReportGate::evaluate(&text);
        assert!(g.is_report_complete());
        assert!(!g.needs_auto_continue(false));
        assert!(!g.needs_auto_continue(true)); // complete → no continue even on length
    }
}
