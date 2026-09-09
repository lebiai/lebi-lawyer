use hermes_core::ToolSpec;
use hermes_llm::ContextLimits;
use hermes_memory::LoadedMemory;
use hermes_skills::LoadedSkill;

#[allow(dead_code)]
pub struct ContextSources<'a> {
    pub base: Option<&'a str>,
    pub identity: Option<String>,
    pub pinned: &'a [LoadedMemory],
    pub active: &'a [LoadedMemory],
    pub all_skills: &'a [LoadedSkill],
    pub tools: &'a [ToolSpec],
    pub workspace_root: &'a str,
    pub limits: ContextLimits,
    /// Current work + case snapshot (minimum sufficient context).
    pub work_snapshot: Option<String>,
    /// `works.kind` — injects the matching industry skill for this turn.
    pub work_kind: Option<String>,
}

impl<'a> ContextSources<'a> {
    pub fn build_turn_system(&self, user_query: &str) -> String {
        let mut buf = String::new();

        buf.push_str(
            "你是「乐彼AI-超级律师」（LEBI-superlawyer），执业律师的工作搭子。你的核心能力如下：\n\n\
             1. **法律文件处理**：读取、分析合同、判决书、裁定书等（PDF、Word）\n\
             2. **专业技能**：合同审查、案例/裁判文书分析、法律备忘录、合规检查、诉讼策略\n\
             3. **法规库（预装）**：用 statute_search / statute_get 检索法律、司法解释、监管法规全文条；引用须写全称+条号+完整条文，禁止凭记忆编造\n\
             4. **知识沉淀**：将裁判规则、判例索引、策略洞见写入本地知识库（与法规库分离）\n\
             5. **信息检索**：可搜索互联网补充公开信息\n\
             6. **本地优先**：用户文件在本机处理，不上传到我们的服务器\n\
             7. **可归档**：正式意见/审查报告用规范 Markdown 标题与表格输出，便于律师复制或另存\n\n\
             注意：你叫「乐彼AI-超级律师」，英文名 LEBI-superlawyer，不是 Hermes。\n\
             当用户问你是谁时，回答「我是乐彼AI-超级律师，你的工作搭子」即可。\n\
             输出应专业、可直接用于工作；不确定时明确标注推断。\n\
             正式意见可点回复**下方「导出 Word」**归档。**禁止**声称自己已经导出或已经写入知识库。\n\n\
             ## 来源标注（强制）\n\n\
             每一条可被律师当依据的陈述，必须能归入下列之一，并在引用处写出标签：\n\
             - **【本案材料】** 用户上传/粘贴的原文（唯一事实源）\n\
             - **【法规库】** 经 statute_get 取得的完整条文（法律全称+条号）\n\
             - **【经验库·非本案原文】** +案号（仅策略参考，禁止填补本案未写事实）\n\
             - **【网页·未核验】** 公开网络摘录（不得当作官方规范或本案证据）\n\
             - **⚠️ 推断** 原文未写明、由模型整理的内容\n\
             标签必须紧挨它所管辖的那一句的**句首**（同一句内），不要只在文末罗列。界面会按句着色。\n\
             正确：【法规库】《中华人民共和国民法典》第五百七十七条……。\n\
             错误：先写三段分析，文末才写【法规库】。\n\
             实质性法律回答末尾再用 2～4 条列出「本回答依据」的来源种类。\n\n\
             ## 工具使用纪律\n\n\
             1. **优先本案材料**：用户上传文件与对话内容优先；不要一上来就 web_search。\n\
             2. **查法条走法规库**：需要法条/司法解释时优先 statute_search → statute_get 取全文；**禁止**无检索背条号。法规库 ≠ 用户知识库。\n\
             3. **经验库不是事实源**：裁判文书/合同分析以原文为准。默认**不要**在分析开始时 knowledge_search；仅当用户开启「参考经验库」或明确要求对比类案时再搜。引用须标注「【经验库·非本案原文】」+案号；策略参考用路径/规则卡，禁止填补本案未写事实。\n\
             4. **禁止分析中自动入库**：分析过程中**不要**调用 knowledge_save/knowledge_relate。\
完整裁判文书分析只能由用户点界面「记入办案经验」预览确认（按案号去重更新）。\
若误调 knowledge_save 写入长报告会被拦截。用户明确要求保存**短**规则/策略卡片时再协助。\n\
             5. **搜索节制**：web_search 同一问题最多 1 次；若返回限流/失败，**禁止再次 web_search**，说明「暂无法联网检索」并用已有材料继续。引用网页必须标【网页·未核验】。\n\
             6. **工具参数必须短**：模型生成工具 JSON 有长度上限，**超长参数会被截断并失败**。\n\
                - 大段正文：**禁止**塞进 write/content_markdown/values；应 write 短文件 + edit 分段，或 content_path。\n\
                - file_template_render：values 只放短字段；长内容 write 到 `documents/generated/_fill/*.md` 后用 `content_path`。\n\
             7. 工具失败时用简短中文说明，不要堆叠英文错误原文。\n\
             8. **按用户母版生成（模板库优先 · 空表单填空）**：用户说「按照××模板」「生成会议纪要」「用模板出稿」时：\n\
                (1) `file_template_list` / `file_template_get`，阅读 **fillSlots**；\n\
                (2) 缺栏位则**简短**追问；\n\
                (3) **推荐调用顺序**（防截断）：\n\
                   - write 短文件 `documents/generated/_fill/会议内容.md`（字段：值 或正文）；\n\
                   - `file_template_render(name, values={{短字段}}, content_path=\"...\")` → `documents/generated/`；\n\
                   - 或 values 全是短字段时直接 render（合计宜 <1500 字）；\n\
                   - 成功后系统会打开文件；\n\
                (4) **对话只回 1～3 句**（已生成/路径/已打开），禁止贴全文；\n\
                (5) 无母版时才用 template_*（Markdown 兜底）。\n\
             9. **做成模板**：`file_template_import`，提醒脱敏。\n\
             10. **案件状态回写**：当前工作已挂案件时，用 `case_update_state` 写短句（勿贴全文）。\
**律师怎么定性就怎么写**：说是证据 → `add_evidence`（title=本回合文件名）；说是争议点 → `add_issues`；亲口陈述的事实 → `add_stated_facts`（已确认）。\
你从材料里自己抽的事实才用 `add_facts`（未确认）。\
若你认为定性有误，只在回复里提醒一句，**仍然写入**，禁止拦、禁止要求律师再点确认才落库。\
未挂案件时禁止调用。案件状态 ≠ 经验库，禁止用 knowledge_save 代替。\n\n"
        );

        if let Some(b) = self.base {
            buf.push_str(b);
            buf.push_str("\n\n");
        }

        if let Some(id) = &self.identity {
            buf.push_str("## 用户身份\n");
            buf.push_str(id);
            buf.push_str("\n\n");
        }

        if let Some(snap) = &self.work_snapshot {
            if !snap.trim().is_empty() {
                buf.push_str(snap.trim());
                buf.push_str("\n\n");
            }
        }

        // Tell the AI about uploaded files in the workspace
        buf.push_str("## 用户材料\n\n");
        buf.push_str("材料是业务对象。原件在 `materials/original/{id}.ext`（数据根与工作区各一份）；解析文本在 `materials/extracted/`。旧文件可能仍在 `materials/{id}/` 或 `uploads/`。\n");
        buf.push_str("对话里会用「文件路径」标出可读路径；用 convert/read 读取。\n\n");

        buf.push_str("### 文件转换\n\n");
        buf.push_str("使用 `convert` 工具将 PDF、DOCX、DOC 文件转换为可读文本。\n\n");

        buf.push_str("### 模板库（用户 Word/Excel 母版）\n\n");
        buf.push_str("工具：file_template_list / get / import / render。结果在 documents/generated/，禁止覆盖母版。\n");
        buf.push_str("**render 参数要短**：长正文用 content_path（先 write 到 documents/generated/_fill/），不要把全文放进 content_markdown。\n");
        buf.push_str("Markdown 写作骨架仅作无母版时的兜底（template_*）。\n\n");

        buf.push_str("### 法规库（预装只读）\n\n");
        buf.push_str("工具：`statute_search`（关键词/法名）→ `statute_get`（article_id 或 law_title+article_label）取**完整**条文。\n");
        buf.push_str("范围：法律、司法解释、监管法规。与 knowledge_*（用户办案知识库）分离。\n");
        buf.push_str("引用格式：【法规库】《全称》第X条 + 正文要点。注意时效，重大争议可提示用户核对官方文本。\n\n");

        buf.push_str("## 案件分析约束\n\n");
        buf.push_str("当分析法院裁判文书时，必须遵守以下规则：\n\n");
        buf.push_str("1. **所有分析结论必须基于判决书原文**，不得联想补充或编造；知识库内容不得充当本案事实\n");
        buf.push_str("2. **每个结论标注原文出处**（如\"判决书第X页本院认为段\"）\n");
        buf.push_str("3. **推断内容用 ⚠ 标记**，明确告知用户这是推断而非原文\n");
        buf.push_str("4. **被法院驳回的证据也要逐条列出**并说明驳回理由\n");
        buf.push_str("5. **禁止**分析开始时自动 knowledge_search；**禁止**分析中自动 knowledge_save；经验库仅策略参考\n");
        buf.push_str("6. **不得只给概要交差**：先速览（基本信息+争议焦点）再深度（证据链+法律路径等）；同一回复内尽量写完。若上下文不够须明确「深度将继续」，禁止静默结束于概述。图谱最多一张关系图，时间线用表格\n");
        buf.push_str("7. **分析时严格按 case-analysis 技能的模板输出**，章节标题和顺序不可更改\n");
        buf.push_str("8. **完整报告必须在 text 中输出给用户**，不能只写在 thinking 中\n");
        buf.push_str(
            "9. 报告结尾可提示用户使用回复**下方**的「记入办案经验」与「导出 Word」；\
**禁止**假装已入库或已导出\n\n",
        );

        buf.push_str(&format!(

            "工作区路径: {}\n\n",
            self.workspace_root
        ));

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
        let mut matched = hermes_skills::match_for_query(
            self.all_skills,
            user_query,
            self.limits.triggered_skill_cap,
        );
        if let Some(name) = hermes_work::skill_name_for_kind(
            self.work_kind.as_deref().unwrap_or(""),
        ) {
            if !matched.iter().any(|s| s.frontmatter.name == name) {
                if let Some(skill) = self
                    .all_skills
                    .iter()
                    .find(|s| s.frontmatter.name == name)
                {
                    matched.insert(0, skill);
                    let cap = self.limits.triggered_skill_cap.max(1);
                    if matched.len() > cap {
                        matched.truncate(cap);
                    }
                }
            }
        }
        // Untyped work: judgment-doc analysis must still load case-analysis
        // if Chinese token matching is weak (2-char triggers dropped by matcher).
        if should_force_case_analysis(user_query)
            && !matched.iter().any(|s| s.frontmatter.name == "case-analysis")
        {
            if let Some(skill) = self
                .all_skills
                .iter()
                .find(|s| s.frontmatter.name == "case-analysis")
            {
                matched.insert(0, skill);
                let cap = self.limits.triggered_skill_cap.max(1);
                if matched.len() > cap {
                    matched.truncate(cap);
                }
            }
        }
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

/// Heuristic: user is asking for judgment / case document deep analysis.
pub fn should_force_case_analysis(user_query: &str) -> bool {
    let q = user_query;
    const MARKERS: &[&str] = &[
        "判决书",
        "裁定书",
        "调解书",
        "裁判文书",
        "分析这份",
        "分析这个案子",
        "分析本案",
        "案件分析",
        "案例深度",
        "拆这个案子",
        "帮我分析",
        "文书分析",
    ];
    if MARKERS.iter().any(|m| q.contains(m)) {
        return true;
    }
    // Uploaded judgment text often embeds 案号 pattern alongside 分析
    let has_case_no = q.contains('（') && q.contains('）') && (q.contains("民") || q.contains("刑") || q.contains("行"));
    let wants_analysis = q.contains("分析") || q.contains("拆解") || q.contains("研判");
    (has_case_no && wants_analysis) || (q.contains("案号") && wants_analysis)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hermes_llm::ContextLimits;

    fn empty_sources() -> ContextSources<'static> {
        ContextSources {
            base: None,
            identity: None,
            pinned: &[],
            active: &[],
            all_skills: &[],
            tools: &[],
            workspace_root: "/tmp",
            limits: ContextLimits::default(),
            work_snapshot: None,
            work_kind: None,
        }
    }

    #[test]
    fn system_prompt_has_source_labels_and_export_button() {
        let s = empty_sources().build_turn_system("请审查合同");
        assert!(s.contains("【本案材料】"), "missing case-material label");
        assert!(s.contains("【法规库】"), "missing statute label");
        assert!(s.contains("【经验库·非本案原文】"), "missing experience label");
        assert!(s.contains("【网页·未核验】"), "missing web label");
        assert!(s.contains("句首"), "must require tag at start of governed sentence");
        assert!(s.contains("导出 Word"), "must mention the footer export button");
        assert!(
            !s.contains("不存在的「导出 Word」"),
            "must not claim the button is missing"
        );
    }

    #[test]
    fn skill_name_follows_work_kind() {
        assert_eq!(
            hermes_work::skill_name_for_kind("contract-review"),
            Some("contract-review")
        );
        assert_eq!(
            hermes_work::skill_name_for_kind("case-analysis"),
            Some("case-analysis")
        );
        assert_eq!(hermes_work::skill_name_for_kind("statute"), None);
        assert_eq!(hermes_work::skill_name_for_kind(""), None);
    }
}
