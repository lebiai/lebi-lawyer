//! Parse and validate「经验弹药」blocks (experience-ammo-v1).
//!
//! Gates (T1–T4): only real-case grounded ammo; no free-text distill from full report.
//! See docs/experience-pack/SCHEMA.md

use crate::error::GuiError;

const SCHEMA_MARKERS: &[&str] = &["【经验弹药】", "experience-ammo-v1"];

const FORBIDDEN_SUBSTRINGS: &[&str] = &["完整分析见会话", "法条引入位置"];

const GENERIC_WARN: &[&str] = &[
    "一般法院",
    "实践中通常",
    "司法实践中普遍",
    "各地法院一般",
];

#[derive(Debug, Clone)]
pub struct ExperienceAmmo {
    pub case_no: String,
    pub cause: String,
    pub matter_type: String,
    pub pattern_tags: Vec<String>,
    pub court: String,
    pub instance: String,
    pub outcome: String,
    pub holding: String,
    pub key_facts: Vec<String>,
    pub rules: Vec<String>,
    pub pathway: Vec<String>,
    pub proof_plan: Vec<ProofGoal>,
    pub opposition: Vec<String>,
    pub procedure: Vec<String>,
    pub strategy_actions: Vec<String>,
    /// E4: path-internal admission lessons (countable); empty if none extractable
    pub evidence_events: Vec<EvidenceEvent>,
    /// E4: sample-level scale notes (amount/ratio); never national stats
    pub scale_notes: String,
}

#[derive(Debug, Clone)]
pub struct ProofGoal {
    pub goal: String,
    pub body: String,
}

/// Structured evidence admission lesson (E4).
#[derive(Debug, Clone)]
pub struct EvidenceEvent {
    pub evidence_type: String,
    /// admitted | rejected | partial | unknown
    pub admitted: String,
    pub reason_tag: String,
    pub note: String,
}

/// Full report → validated ammo (deep report + section + schema).
pub fn parse_report(md: &str) -> Result<ExperienceAmmo, GuiError> {
    if md.chars().count() < 400 {
        return Err(GuiError::Internal(
            "内容过短，无法沉淀。请先完成深度分析报告后再保存。".into(),
        ));
    }
    if !looks_like_deep_case_report(md) {
        return Err(GuiError::Internal(
            "未检测到完整深度分析（需含证据链与法律路径等）。仅有概要时不能写入知识库（程序门禁）。"
                .into(),
        ));
    }
    let section = extract_ammo_section(md)?;
    parse_ammo(section)
}

pub fn extract_ammo_section(md: &str) -> Result<&str, GuiError> {
    let start = SCHEMA_MARKERS
        .iter()
        .find_map(|m| md.find(m))
        .ok_or_else(|| {
            GuiError::Internal(
                "未找到【经验弹药】块。请先完成深度分析并输出文末「## 【经验弹药】experience-ammo-v1」\
                 （须基于本案原文、可溯源；无该块不能入库）。"
                    .into(),
            )
        })?;
    let rest = &md[start..];
    if let Some(end) = rest.find("════════════════════════════════") {
        Ok(rest[..end].trim())
    } else {
        Ok(rest.trim())
    }
}

pub fn parse_ammo(section: &str) -> Result<ExperienceAmmo, GuiError> {
    for bad in FORBIDDEN_SUBSTRINGS {
        if section.contains(bad) {
            return Err(GuiError::Internal(format!(
                "经验弹药含禁止内容「{bad}」，请删除后重试。"
            )));
        }
    }

    let case_no = meta_line(section, &["案号"])
        .or_else(|| extract_case_number_in(section))
        .ok_or_else(|| {
            GuiError::Internal("经验弹药缺少案号（程序门禁：无案号不可入库）。".into())
        })?;

    let cause = meta_line(section, &["案由"]).unwrap_or_else(|| "未列明案由".into());
    let matter_type = meta_line(section, &["案型"]).unwrap_or_else(|| cause.clone());
    let court = meta_line(section, &["法院"]).unwrap_or_default();
    let instance = meta_line(section, &["审级", "审判程序"]).unwrap_or_default();
    let outcome =
        meta_line(section, &["结果", "判决结果", "判决结果类型"]).unwrap_or_default();

    let tags_raw = meta_line(section, &["模式标签"]).unwrap_or_default();
    let pattern_tags: Vec<String> = tags_raw
        .split(['；', ';', '、', ',', '，'])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let holding = section_body(section, &["裁判要旨", "### 裁判要旨"])
        .map(|s| collapse_paragraph(&s))
        .filter(|s| s.chars().count() >= 12)
        .ok_or_else(|| {
            GuiError::Internal(
                "经验弹药缺少「裁判要旨」（须概括本案裁判，禁止空模板）。".into(),
            )
        })?;

    if holding.contains("就「") && holding.contains("之争") {
        return Err(GuiError::Internal(
            "裁判要旨疑似空模板（「就「焦点」之争…」）。请按本案本院认为改写后再保存。".into(),
        ));
    }

    let key_facts =
        numbered_or_bullets(&section_body(section, &["关键事实", "### 关键事实"]).unwrap_or_default());
    if key_facts.len() < 2 {
        return Err(GuiError::Internal(
            "经验弹药「关键事实」至少 2 条（须为本案可对照事实，宁少勿编）。".into(),
        ));
    }

    let rules_raw =
        section_body(section, &["可引用规则", "### 可引用规则"]).unwrap_or_default();
    let rules = parse_rules(&rules_raw);
    if rules.is_empty() {
        return Err(GuiError::Internal(
            "经验弹药缺少「可引用规则」（须要件→法条→结论，禁止仅写条号位置）。".into(),
        ));
    }

    let pathway = numbered_or_bullets(
        &section_body(section, &["应对路径", "### 应对路径"]).unwrap_or_default(),
    );
    if pathway.is_empty() {
        return Err(GuiError::Internal(
            "经验弹药缺少「应对路径」（须从本案提炼律师动作；无则宁可不写整包）。".into(),
        ));
    }

    let proof_raw =
        section_body(section, &["举证路线", "### 举证路线"]).unwrap_or_default();
    let proof_plan = parse_proof_plan(&proof_raw);
    if proof_plan.is_empty() {
        return Err(GuiError::Internal(
            "经验弹药缺少「举证路线」（须按证明目标组织，对应本案证据链）。".into(),
        ));
    }

    let blob = format!("{holding}{}", pathway.join(""));
    for g in GENERIC_WARN {
        if blob.contains(g) {
            return Err(GuiError::Internal(format!(
                "经验弹药含案件外通识表述「{g}」。请删改，仅保留可回溯本案的步骤。"
            )));
        }
    }

    let opposition = numbered_or_bullets(
        &section_body(section, &["对方攻防", "### 对方攻防"]).unwrap_or_default(),
    );
    let procedure = numbered_or_bullets(
        &section_body(section, &["程序要点", "### 程序要点"]).unwrap_or_default(),
    );
    let strategy_actions = numbered_or_bullets(
        &section_body(section, &["策略动作", "### 策略动作"]).unwrap_or_default(),
    );

    // E4: structured 采信教训 + fallback from proof_plan 教训 lines
    let lessons_raw =
        section_body(section, &["采信教训", "### 采信教训"]).unwrap_or_default();
    let mut evidence_events = parse_evidence_events_section(&lessons_raw);
    if evidence_events.is_empty() {
        evidence_events = evidence_events_from_proof(&proof_plan);
    }

    let scale_notes = section_body(section, &["尺度线索", "### 尺度线索"])
        .map(|s| collapse_paragraph(&s))
        .filter(|s| s.chars().count() >= 4)
        .or_else(|| meta_line(section, &["尺度", "尺度线索"]))
        .unwrap_or_default();

    if pattern_tags.len() < 2 {
        return Err(GuiError::Internal(
            "经验弹药「模式标签」至少 2 个（从本案事实/证据/程序提炼）。".into(),
        ));
    }

    Ok(ExperienceAmmo {
        case_no: case_no.trim().to_string(),
        cause,
        matter_type,
        pattern_tags,
        court,
        instance,
        outcome,
        holding,
        key_facts,
        rules,
        pathway,
        proof_plan,
        opposition,
        procedure,
        strategy_actions,
        evidence_events,
        scale_notes,
    })
}

fn looks_like_deep_case_report(md: &str) -> bool {
    let has_evidence = md.contains("证据") || md.contains("证据链");
    let has_law =
        md.contains("法律路径") || md.contains("法条") || md.contains("民法典") || md.contains("诉讼法");
    let has_focus = md.contains("争议焦点") || md.contains("核心争议");
    let long_enough = md.chars().count() >= 800;
    long_enough && has_evidence && has_law && has_focus
}

fn meta_line(section: &str, labels: &[&str]) -> Option<String> {
    for line in section.lines() {
        let t = line.trim().trim_start_matches(['*', '-', '•', '·', ' ']).trim();
        for label in labels {
            for sep in [":", "："] {
                let p2 = format!("{label}{sep}");
                if let Some(rest) = t.strip_prefix(&p2) {
                    let v = rest.trim();
                    if !v.is_empty() && v.chars().count() < 200 {
                        return Some(v.to_string());
                    }
                }
                // "- 模式标签：a；b" after stripping leading dash
                if t.starts_with(label) {
                    if let Some(idx) = t.find(sep) {
                        let v = t[idx + sep.len()..].trim();
                        if !v.is_empty() && v.chars().count() < 200 {
                            return Some(v.to_string());
                        }
                    }
                }
            }
        }
    }
    None
}

fn section_body(md: &str, headings: &[&str]) -> Option<String> {
    let lines: Vec<&str> = md.lines().collect();
    let mut start = None;
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if headings.iter().any(|h| t.contains(h)) {
            start = Some(i + 1);
            break;
        }
    }
    let start = start?;
    let mut buf = String::new();
    for line in lines.iter().skip(start) {
        let t = line.trim();
        if t.starts_with("### ") && !buf.is_empty() {
            break;
        }
        if t.starts_with("## 【") && !buf.is_empty() {
            break;
        }
        if !buf.is_empty() {
            buf.push('\n');
        }
        buf.push_str(line);
        if buf.chars().count() > 8000 {
            break;
        }
    }
    let b = buf.trim().to_string();
    if b.is_empty() {
        None
    } else {
        Some(b)
    }
}

fn numbered_or_bullets(block: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in block.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("####") {
            continue;
        }
        let cleaned = t
            .trim_start_matches(['*', '-', '•', '·', '>'])
            .trim()
            .trim_start_matches(|c: char| {
                c.is_ascii_digit() || matches!(c, '.' | '、' | ')' | '（' | '(')
            })
            .trim()
            .trim_start_matches('*')
            .trim();
        if cleaned.chars().count() < 6 {
            continue;
        }
        if cleaned.starts_with("建议证据")
            || cleaned.starts_with("常见缺口")
            || cleaned.starts_with("教训")
        {
            continue;
        }
        out.push(cleaned.to_string());
        if out.len() >= 12 {
            break;
        }
    }
    out
}

fn parse_rules(block: &str) -> Vec<String> {
    let mut rules = Vec::new();
    let mut cur = String::new();
    for line in block.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let is_new = t.starts_with("【要件】")
            || (t.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
                && (t.contains("【要件】") || t.contains('.') || t.contains("法条")));
        if is_new && !cur.is_empty() {
            let text = cur.trim().to_string();
            if text.chars().count() >= 15 && !text.contains("法条引入位置") {
                rules.push(text);
            }
            cur.clear();
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(t.trim_start_matches(['*', '-']).trim());
        if rules.len() >= 3 {
            break;
        }
    }
    if !cur.is_empty() && rules.len() < 3 {
        let text = cur.trim().to_string();
        if text.chars().count() >= 15 {
            rules.push(text);
        }
    }
    if rules.is_empty() {
        for chunk in block.split("\n\n") {
            let t = collapse_paragraph(chunk);
            if t.chars().count() >= 20 {
                rules.push(t);
            }
            if rules.len() >= 3 {
                break;
            }
        }
    }
    rules
}

fn parse_proof_plan(block: &str) -> Vec<ProofGoal> {
    let mut out = Vec::new();
    let mut goal = String::new();
    let mut body = String::new();
    for line in block.lines() {
        let t = line.trim();
        let is_goal_header = t.starts_with("####")
            || (t.contains("目标") && (t.contains('：') || t.contains(':')));
        if is_goal_header {
            if !goal.is_empty() {
                out.push(ProofGoal {
                    goal: goal.clone(),
                    body: body.trim().to_string(),
                });
                body.clear();
            }
            if let Some(pos) = t.find('：') {
                goal = t[pos + '：'.len_utf8()..].trim().to_string();
            } else if let Some(pos) = t.find(':') {
                goal = t[pos + 1..].trim().to_string();
            } else {
                goal = t.trim_start_matches('#').trim().to_string();
            }
            continue;
        }
        if !goal.is_empty() {
            if !body.is_empty() {
                body.push('\n');
            }
            body.push_str(t);
        }
    }
    if !goal.is_empty() {
        out.push(ProofGoal {
            goal,
            body: body.trim().to_string(),
        });
    }
    out.retain(|p| p.goal.chars().count() >= 4 && p.body.chars().count() >= 8);
    out
}

/// E4: parse `### 采信教训` structured lines.
fn parse_evidence_events_section(block: &str) -> Vec<EvidenceEvent> {
    let mut out = Vec::new();
    for line in block.lines() {
        let t = line
            .trim()
            .trim_start_matches(|c: char| {
                c.is_ascii_digit()
                    || c == '.'
                    || c == ')'
                    || c == '、'
                    || c == '•'
                    || c == '-'
                    || c == '·'
                    || c == '*'
            })
            .trim();
        if t.is_empty() || (!t.contains("类型") && !t.contains("证据")) {
            // still allow 教训-only lines
            if t.contains("教训") || t.contains("采信") || t.contains("驳回") {
                if let Some(ev) = lesson_line_to_event(t, "（本案）") {
                    out.push(ev);
                }
            }
            continue;
        }
        if let Some(ev) = structured_evidence_line(t) {
            out.push(ev);
        }
    }
    out
}

fn evidence_events_from_proof(plan: &[ProofGoal]) -> Vec<EvidenceEvent> {
    let mut out = Vec::new();
    for p in plan {
        let mut suggested = String::new();
        for line in p.body.lines() {
            let t = line.trim();
            if t.contains("建议证据") {
                if let Some(pos) = t.find('：').or_else(|| t.find(':')) {
                    let sep_len = if t[pos..].starts_with('：') {
                        '：'.len_utf8()
                    } else {
                        1
                    };
                    suggested = t[pos + sep_len..].trim().to_string();
                    // first item before顿号
                    if let Some((first, _)) = suggested.split_once(['、', '，', ',', ';', '；']) {
                        if first.chars().count() >= 2 {
                            suggested = first.trim().to_string();
                        }
                    }
                }
            }
            if t.contains("教训") {
                let note = if let Some(pos) = t.find('：').or_else(|| t.find(':')) {
                    let sep_len = if t[pos..].starts_with('：') {
                        '：'.len_utf8()
                    } else {
                        1
                    };
                    t[pos + sep_len..].trim().to_string()
                } else {
                    t.to_string()
                };
                if note.chars().count() < 4 {
                    continue;
                }
                let et = if suggested.chars().count() >= 2 {
                    suggested.chars().take(40).collect()
                } else {
                    "（见教训）".into()
                };
                let admitted = infer_admitted(&note);
                out.push(EvidenceEvent {
                    evidence_type: et,
                    admitted,
                    reason_tag: p.goal.chars().take(40).collect(),
                    note: note.chars().take(200).collect(),
                });
            }
        }
    }
    out
}

fn structured_evidence_line(t: &str) -> Option<EvidenceEvent> {
    let evidence_type = field_val(t, &["类型", "证据类型"])?;
    if evidence_type.chars().count() < 2 {
        return None;
    }
    let admitted_raw = field_val(t, &["结果", "采信结果"]).unwrap_or_default();
    let admitted = if admitted_raw.is_empty() {
        infer_admitted(t)
    } else {
        infer_admitted(&admitted_raw)
    };
    let reason_tag = field_val(t, &["标签", "理由标签", "理由"]).unwrap_or_default();
    let note = field_val(t, &["说明", "教训", "备注"]).unwrap_or_else(|| t.chars().take(160).collect());
    Some(EvidenceEvent {
        evidence_type: evidence_type.chars().take(40).collect(),
        admitted,
        reason_tag: reason_tag.chars().take(40).collect(),
        note: note.chars().take(200).collect(),
    })
}

fn lesson_line_to_event(t: &str, default_type: &str) -> Option<EvidenceEvent> {
    let note = if let Some(pos) = t.find('：').or_else(|| t.find(':')) {
        let sep_len = if t[pos..].starts_with('：') {
            '：'.len_utf8()
        } else {
            1
        };
        t[pos + sep_len..].trim().to_string()
    } else {
        t.to_string()
    };
    if note.chars().count() < 4 {
        return None;
    }
    Some(EvidenceEvent {
        evidence_type: default_type.into(),
        admitted: infer_admitted(&note),
        reason_tag: String::new(),
        note: note.chars().take(200).collect(),
    })
}

fn field_val(line: &str, labels: &[&str]) -> Option<String> {
    for label in labels {
        for sep in ["：", ":"] {
            let pat = format!("{label}{sep}");
            if let Some(pos) = line.find(&pat) {
                let rest = &line[pos + pat.len()..];
                let mut end = rest.len();
                // Only split on next field name + colon (avoid cutting value 「采信」)
                for next in [
                    "类型",
                    "证据类型",
                    "结果",
                    "采信结果",
                    "标签",
                    "理由标签",
                    "理由",
                    "说明",
                    "教训",
                    "备注",
                ] {
                    if next == *label {
                        continue;
                    }
                    for nsep in ["：", ":"] {
                        let marker = format!("{next}{nsep}");
                        if let Some(i) = rest.find(&marker) {
                            end = end.min(i);
                        }
                    }
                }
                let v = rest[..end]
                    .trim()
                    .trim_end_matches(['；', ';', '，', ',', '|', '｜'])
                    .trim();
                if !v.is_empty() {
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

fn infer_admitted(s: &str) -> String {
    if s.contains("未采信") || s.contains("驳回") || s.contains("不予") || s.contains("rejected") {
        "rejected".into()
    } else if s.contains("部分") || s.contains("partial") {
        "partial".into()
    } else if s.contains("采信") || s.contains("确认") || s.contains("admitted") {
        "admitted".into()
    } else {
        "unknown".into()
    }
}

fn collapse_paragraph(s: &str) -> String {
    s.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn extract_case_number_in(md: &str) -> Option<String> {
    let chars: Vec<char> = md.chars().collect();
    let n = chars.len();
    let mut i = 0;
    while i < n {
        if (chars[i] == '（' || chars[i] == '(') && i + 5 < n {
            let year: String = chars[i + 1..].iter().take(4).collect();
            if year.chars().all(|c| c.is_ascii_digit()) {
                if let Some(rel_end) = chars[i..].iter().position(|&c| c == '号') {
                    let end = i + rel_end;
                    let candidate: String = chars[i..=end].iter().collect();
                    if candidate.contains('民')
                        || candidate.contains('刑')
                        || candidate.contains('终')
                        || candidate.contains('初')
                    {
                        return Some(candidate);
                    }
                }
            }
        }
        i += 1;
    }
    None
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn sample_report_with_ammo() -> String {
        format!(
            r#"## 一、案件基本信息
案号：（2024）京01民终1234号
案由：民间借贷纠纷
法院：北京市第一中级人民法院
审判程序：二审
判决结果类型：维持原判

## 二、争议焦点
核心争议：案涉款项系借款还是投资款
事实摘要：甲乙签订协议后发生转账，乙方未还款，一审支持原告，二审维持。

## 四、证据链分析
原告证据：
· 转账记录（fully_admitted）—— 证明出借款项
被告证据：
· 聊天记录（partially_admitted）—— 抗辩投资关系

## 五、法律路径
路径A
· 引用法条：中华人民共和国民法典第六百六十七条
· 适用推理：具备借款合意与交付即成立借贷
· 结论：应认定为民间借贷
{}

## 【经验弹药】experience-ammo-v1

- 案号：（2024）京01民终1234号
- 案由：民间借贷纠纷
- 案型：民间借贷·转账交付
- 模式标签：转账出借；投资抗辩；二审维持
- 法院：北京市第一中级人民法院
- 审级：二审
- 结果：维持原判

### 裁判要旨
出借人证明借款合意与款项交付，相对人主张投资关系但举证不足的，应认定民间借贷法律关系成立并支持还款请求。

### 关键事实
1. 双方存在协议及转账交付。
2. 一审支持出借人，二审维持。
3. 相对人提出投资抗辩。

### 可引用规则
1. 【要件】有借款合意与交付 【法条】中华人民共和国民法典第六百六十七条 【结论】民间借贷成立。
2. 【要件】相对人主张投资但无收益分配举证 【法条】中华人民共和国民事诉讼法第六十七条 【结论】投资抗辩不能成立。

### 应对路径
1. 先固定合意与交付两条证据链，再回应投资抗辩。
2. 二审围绕一审认定薄弱点补强，避免情绪化上诉。

### 举证路线
#### 目标1：证明借款交付
- 建议证据：转账记录、收据
- 常见缺口：无合意表述
- 教训：本案转账被采信，需同步固定「借」的表述

#### 目标2：排除投资关系
- 建议证据：协议条款、无收益分配约定
- 常见缺口：仅有转账
- 教训：投资抗辩须举证收益安排

### 对方攻防
- 主张投资 → 要求出示收益分配与共担风险证据

### 程序要点
- 二审新证据期限

### 策略动作
- 收案先做资金时间线

### 采信教训
1. 类型：转账记录 结果：采信 标签：交付 说明：本案转账被采信，需同步固定借款合意表述
2. 类型：聊天记录 结果：部分采信 标签：合意 说明：仅证明联系往来

### 尺度线索
- 二审维持一审支持还款；金额以诉请本金为限（样本级，非统计）
"#,
            "补充说明与法院说理细节。".repeat(40)
        )
    }

    #[test]
    fn parses_valid_ammo() {
        let a = parse_report(&sample_report_with_ammo()).expect("parse");
        assert_eq!(a.case_no, "（2024）京01民终1234号");
        assert!(a.pathway.len() >= 2);
        assert!(a.proof_plan.len() >= 2);
        assert!(!a.holding.contains("就「"));
        assert!(a.rules[0].contains("第六百六十七条"));
        assert!(a.evidence_events.len() >= 2);
        assert_eq!(a.evidence_events[0].admitted, "admitted");
        assert!(a.scale_notes.contains("维持") || a.scale_notes.contains("本金"));
    }

    #[test]
    fn rejects_without_ammo_block() {
        let md = format!(
            "争议焦点：是否违约\n证据链分析：原告举证\n法律路径：适用民法典\n{}",
            "详".repeat(900)
        );
        let err = parse_report(&md).unwrap_err().to_string();
        assert!(
            err.contains("经验弹药") || err.contains("弹药"),
            "{err}"
        );
    }

    #[test]
    fn rejects_template_holding() {
        let mut md = sample_report_with_ammo();
        md = md.replace(
            "出借人证明借款合意与款项交付，相对人主张投资关系但举证不足的，应认定民间借贷法律关系成立并支持还款请求。",
            "就「是否借款」之争，裁判结果为维持原判。同类案应对照原审事实与举证是否充分。",
        );
        let err = parse_report(&md).unwrap_err().to_string();
        assert!(err.contains("空模板") || err.contains("要旨"), "{err}");
    }
}
