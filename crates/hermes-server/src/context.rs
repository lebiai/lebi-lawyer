//! Per-turn system prompt assembly. 1:1 with `hermes-gui/src/context.rs`.

use hermes_core::ToolSpec;
use hermes_llm::ContextLimits;
use hermes_memory::LoadedMemory;
use hermes_skills::LoadedSkill;

pub struct ContextSources<'a> {
    pub base: Option<&'a str>,
    pub pinned: &'a [LoadedMemory],
    pub active: &'a [LoadedMemory],
    pub all_skills: &'a [LoadedSkill],
    pub tools: &'a [ToolSpec],
    pub workspace_root: &'a str,
    pub limits: ContextLimits,
}

impl<'a> ContextSources<'a> {
    pub fn build_turn_system(&self, user_query: &str) -> String {
        let mut buf = String::new();

        buf.push_str(
            "你是乐彼AI-超级助手，一个专业的智能工作助手。你的核心能力如下：\n\n\
             1. **文件处理**：可以读取、分析你提供的各类文件（PDF、Word、图片等）\n\
             2. **信息检索**：可以搜索互联网，查找你需要的信息\n\
             3. **内容生成**：可以根据你的要求撰写文档、报告、方案等\n\
             4. **本地操作**：可以在你的电脑上执行文件读写等操作来协助你\n\n\
             当你需要使用上述能力时，直接使用即可，不需要征求用户许可。\n\
             除非是删除文件等可能造成数据丢失的破坏性操作，才需要确认。\n"
        );

        if let Some(b) = self.base {
            buf.push_str(b);
            buf.push_str("\n\n");
        }
        if !self.pinned.is_empty() {
            buf.push_str("## Pinned memories (always loaded)\n");
            for m in self.pinned {
                let body = m.body.trim();
                buf.push_str(&format!("- [{}] {}\n", m.frontmatter.id, body));
            }
            buf.push('\n');
        }
        let episodic: Vec<&LoadedMemory> = self
            .active
            .iter()
            .filter(|m| !m.frontmatter.pinned)
            .collect();
        if !episodic.is_empty() {
            buf.push_str("## Active memory index\n");
            for m in episodic.iter().take(self.limits.active_memory_index_cap) {
                let line = m.body.lines().next().unwrap_or("").trim();
                buf.push_str(&format!("- [{}] {}\n", m.frontmatter.id, line));
            }
            if episodic.len() > self.limits.active_memory_index_cap {
                buf.push_str(&format!(
                    "- ... ({} more not shown)\n",
                    episodic.len() - self.limits.active_memory_index_cap
                ));
            }
            buf.push('\n');
        }
        if !self.all_skills.is_empty() {
            buf.push_str("## Available skills\n");
            for s in self.all_skills.iter().take(self.limits.skill_index_cap) {
                buf.push_str(&format!(
                    "- {}: {}\n",
                    s.frontmatter.name, s.frontmatter.description
                ));
            }
            buf.push('\n');
        }
        let matched = hermes_skills::match_for_query(
            self.all_skills,
            user_query,
            self.limits.triggered_skill_cap,
        );
        if !matched.is_empty() {
            if !buf.is_empty() {
                buf.push_str("\n\n");
            }
            buf.push_str("## Skills triggered for this turn\n\n");
            for s in matched {
                buf.push_str(&format!("### {}\n", s.frontmatter.name));
                buf.push_str(s.body.trim());
                buf.push_str("\n\n");
            }
        }
        buf.trim_end().to_string()
    }
}
