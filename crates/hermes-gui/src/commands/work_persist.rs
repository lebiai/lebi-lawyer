//! Persist drafts for non-judgment work (contract / memo / compliance / strategy).
//!
//! Case analysis with【经验弹药】stays on `experience_ammo`. These cards are short
//! reusable notes, never a dump of the full report.

use super::knowledge::PersistDraft;
use crate::error::GuiError;

const MAX_CARD_CHARS: usize = 1200;
const MIN_REPORT_CHARS: usize = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkKind {
    Contract,
    Memo,
    Compliance,
    Litigation,
    Generic,
}

impl WorkKind {
    pub fn label(self) -> &'static str {
        match self {
            WorkKind::Contract => "合同审查",
            WorkKind::Memo => "法律备忘录",
            WorkKind::Compliance => "合规检查",
            WorkKind::Litigation => "诉讼策略",
            WorkKind::Generic => "工作要点",
        }
    }

    pub fn default_entry_type(self) -> &'static str {
        match self {
            WorkKind::Contract | WorkKind::Compliance => "risk",
            WorkKind::Litigation => "strategy",
            WorkKind::Memo | WorkKind::Generic => "rule",
        }
    }
}

pub fn classify_work_product(md: &str) -> Option<WorkKind> {
    if md.chars().count() < MIN_REPORT_CHARS {
        return None;
    }
    let t = md;
    if t.contains("合同审查")
        || t.contains("风险条款")
        || t.contains("可替换条款")
        || t.contains("审查意见")
    {
        return Some(WorkKind::Contract);
    }
    if t.contains("法律备忘录") || t.contains("法律意见") || t.contains("备忘录")
    {
        return Some(WorkKind::Memo);
    }
    if t.contains("合规") && (t.contains("整改") || t.contains("P0") || t.contains("P1"))
    {
        return Some(WorkKind::Compliance);
    }
    if t.contains("诉讼策略") || (t.contains("管辖") && t.contains("执行")) {
        return Some(WorkKind::Litigation);
    }
    if t.contains("建议") || t.contains("结论") || t.contains("风险") || t.contains("要点")
    {
        return Some(WorkKind::Generic);
    }
    None
}

/// True when this is a judgment deep-analysis that must go through ammo.
pub fn should_use_ammo_path(md: &str) -> bool {
    md.contains("【经验弹药】")
        || md.contains("experience-ammo-v1")
        || (md.contains("证据链")
            && md.contains("法律路径")
            && (md.contains("争议焦点") || md.contains("核心争议")))
}

pub fn drafts_from_work(md: &str) -> Result<(String, Vec<PersistDraft>), GuiError> {
    let kind = classify_work_product(md).ok_or_else(|| {
        GuiError::Internal(
            "这段回复不像可沉淀的工作成果。请先完成合同审查、备忘录、合规或策略等正式意见。"
                .into(),
        )
    })?;
    if md.contains("完整分析见会话") {
        return Err(GuiError::Internal(
            "含「完整分析见会话」，不能入库。请改成可复用要点后再保存。".into(),
        ));
    }

    let source = source_ref(md, kind);
    let sections = reusable_sections(md);
    let mut drafts: Vec<PersistDraft> = Vec::new();

    if sections.is_empty() {
        drafts.push(stub_card(kind, md, &source));
    } else {
        for (i, (title, body)) in sections.into_iter().take(5).enumerate() {
            let et = entry_type_for_heading(&title, kind);
            let body = clip_chars(&strip_heading_repeat(&body, &title), MAX_CARD_CHARS);
            if body.chars().count() < 20 {
                continue;
            }
            let n = i + 1;
            drafts.push(PersistDraft {
                entry_type: et.into(),
                title: format!("【{}】{} · {}", kind.label(), title, n),
                content: format!(
                    "工作类型：{}\n来源：{source}\n\n【可复用要点】\n{body}\n\n\
                     【纪律】\n- 标注【经验库·非本案原文】；\n- 不得当作本案未写明的事实。\n",
                    kind.label()
                ),
                summary: clip_chars(&body, 80),
                source_ref: format!("{source}#{et}-{n}"),
                tags: vec!["办案可复用".into(), "用户确认".into(), kind.label().into()],
                selected: true,
                already_exists: false,
            });
        }
        if drafts.is_empty() {
            drafts.push(stub_card(kind, md, &source));
        }
    }

    Ok((source, drafts))
}

fn stub_card(kind: WorkKind, md: &str, source: &str) -> PersistDraft {
    let heading = first_heading(md).unwrap_or_else(|| kind.label().to_string());
    let excerpt = clip_chars(&plain_excerpt(md), MAX_CARD_CHARS);
    PersistDraft {
        entry_type: kind.default_entry_type().into(),
        title: format!("【{}】{}", kind.label(), heading),
        content: format!(
            "工作类型：{}\n来源：{source}\n\n【可复用要点】\n{excerpt}\n\n\
             【纪律】\n- 请改成可复用要点后再确认保存，不要整篇流水账；\n\
             - 标注【经验库·非本案原文】。\n",
            kind.label()
        ),
        summary: clip_chars(&excerpt, 80),
        source_ref: format!("{source}#main"),
        tags: vec!["办案可复用".into(), "用户确认".into(), kind.label().into()],
        selected: true,
        already_exists: false,
    }
}

fn reusable_sections(md: &str) -> Vec<(String, String)> {
    split_sections(md)
        .into_iter()
        .filter(|(title, body)| {
            heading_is_reusable(title) && body.chars().count() >= 20
        })
        .collect()
}

fn heading_is_reusable(title: &str) -> bool {
    const HINTS: &[&str] = &[
        "风险", "条款", "建议", "结论", "要点", "意见", "整改", "策略", "应对",
        "审查", "修改", "请求", "抗辩", "管辖", "执行", "合规", "替换",
    ];
    HINTS.iter().any(|h| title.contains(h))
}

fn entry_type_for_heading(title: &str, kind: WorkKind) -> &'static str {
    if title.contains("风险") || title.contains("整改") || title.contains("P0") {
        return "risk";
    }
    if title.contains("策略") || title.contains("应对") || title.contains("路径") {
        return "strategy";
    }
    if title.contains("条款") || title.contains("规则") || title.contains("结论") {
        return "rule";
    }
    kind.default_entry_type()
}

fn split_sections(md: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut title = String::from("正文");
    let mut buf: Vec<&str> = Vec::new();
    let flush = |title: &str, buf: &mut Vec<&str>, out: &mut Vec<(String, String)>| {
        let body = buf.join("\n").trim().to_string();
        buf.clear();
        if body.is_empty() {
            return;
        }
        out.push((title.trim().to_string(), body));
    };
    for line in md.lines() {
        let t = line.trim();
        if let Some(h) = heading_line(t) {
            flush(&title, &mut buf, &mut out);
            title = h;
            continue;
        }
        buf.push(line);
    }
    flush(&title, &mut buf, &mut out);
    out
}

fn heading_line(t: &str) -> Option<String> {
    if let Some(rest) = t.strip_prefix('#') {
        let h = rest.trim_start_matches('#').trim();
        if !h.is_empty() {
            return Some(h.to_string());
        }
    }
    const MARKS: &[&str] = &[
        "一、", "二、", "三、", "四、", "五、", "六、", "七、", "八、", "九、", "十、",
    ];
    for m in MARKS {
        if t.starts_with(m) && t.chars().count() < 40 {
            return Some(t.to_string());
        }
    }
    None
}

fn first_heading(md: &str) -> Option<String> {
    md.lines().find_map(|l| heading_line(l.trim()))
}

fn source_ref(md: &str, kind: WorkKind) -> String {
    if let Some(no) = extract_case_no(md) {
        return no;
    }
    if let Some(name) = extract_book_title(md) {
        return name;
    }
    let h = first_heading(md).unwrap_or_else(|| kind.label().to_string());
    let slug: String = h
        .chars()
        .filter(|c| !c.is_whitespace())
        .take(24)
        .collect();
    format!("work-{}-{slug}", kind.label())
}

fn extract_case_no(md: &str) -> Option<String> {
    // （2024）京01民终1234号
    let start = md.find('（').or_else(|| md.find('('))?;
    let slice = &md[start..];
    let end = slice.find('号')?;
    let cand = &slice[..=end];
    if cand.chars().count() > 8 && cand.chars().count() < 40 {
        Some(cand.to_string())
    } else {
        None
    }
}

fn extract_book_title(md: &str) -> Option<String> {
    let start = md.find('《')?;
    let rest = &md[start + '《'.len_utf8()..];
    let end = rest.find('》')?;
    let name = rest[..end].trim();
    if name.chars().count() >= 2 && name.chars().count() <= 40 {
        Some(format!("《{name}》"))
    } else {
        None
    }
}

fn plain_excerpt(md: &str) -> String {
    let mut lines = Vec::new();
    for line in md.lines() {
        let t = line.trim();
        if t.is_empty() || heading_line(t).is_some() {
            continue;
        }
        if t.starts_with('|') || t.starts_with("```") {
            continue;
        }
        lines.push(t);
        if lines.join("\n").chars().count() > MAX_CARD_CHARS {
            break;
        }
    }
    lines.join("\n")
}

fn strip_heading_repeat(body: &str, title: &str) -> String {
    let t = body.trim();
    t.strip_prefix(title).unwrap_or(t).trim().to_string()
}

fn clip_chars(s: &str, max: usize) -> String {
    let t = s.trim();
    if t.chars().count() <= max {
        return t.to_string();
    }
    let head: String = t.chars().take(max.saturating_sub(1)).collect();
    format!("{head}…")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pad(s: &str) -> String {
        let mut t = s.to_string();
        while t.chars().count() < 420 {
            t.push_str("\n补充说明：本意见仅供修订条款时参考，不构成对相对方的承诺。");
        }
        t
    }

    const CONTRACT: &str = r#"# 合同审查意见书

《采购合同》审查如下。

## 风险条款

付款期限仅约定「合理时间」，卖方无限期拖延交货时我方难主张逾期违约金。货物毁损风险转移约定不清，验收默示通过对我方不利。

## 可替换条款建议

建议改为：买方付款后十五日内交货，逾期按日万分之五计违约金。验收期限五日，逾期未书面异议视为合格。

## 审查结论

核心风险在交货与验收条款，建议修订后再签。质保金比例与返还条件亦应写明。
"#;

    #[test]
    fn contract_review_yields_short_cards_not_full_dump() {
        let md = pad(CONTRACT);
        let (src, drafts) = drafts_from_work(&md).unwrap();
        assert!(src.contains("采购合同"), "{src}");
        assert!(drafts.len() >= 2);
        assert!(drafts.iter().any(|d| d.entry_type == "risk"));
        assert!(drafts.iter().all(|d| d.content.chars().count() < 2000));
        assert!(drafts.iter().all(|d| !d.content.contains("完整分析见会话")));
        let joined: String = drafts.iter().map(|d| d.content.clone()).collect();
        assert!(
            joined.chars().count() < md.chars().count() * 4,
            "cards should not dump the report"
        );
    }

    #[test]
    fn short_chat_is_not_work() {
        assert!(classify_work_product("好的，我知道了。").is_none());
    }

    #[test]
    fn ammo_path_for_case_template() {
        let md = "争议焦点：是否违约\n证据链：转账\n法律路径：民法典\n其余正文…";
        assert!(should_use_ammo_path(md));
        assert!(!should_use_ammo_path(&pad(CONTRACT)));
    }

    #[test]
    fn memo_classified() {
        let md = pad(
            "法律备忘录\n\n## 结论\n该约定有效，但应补充送达地址。\n\n## 建议\n书面确认管辖条款。\n",
        );
        assert_eq!(classify_work_product(&md), Some(WorkKind::Memo));
        let (_s, drafts) = drafts_from_work(&md).unwrap();
        assert!(!drafts.is_empty());
    }
}
