//! E4: path-internal evidence admission lessons — countable, never replace proof_plan.
//! n < USUAL_MIN_SAMPLES → honest wording only (no 「通常/一般法院」).

use std::collections::BTreeMap;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::models::KnowledgeEntry;
use crate::playbook::USUAL_MIN_SAMPLES;
use crate::query::{self, Result};

/// One countable admission lesson (from a single case).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceEvent {
    pub evidence_type: String,
    /// admitted | rejected | partial | unknown
    pub admitted: String,
    pub reason_tag: String,
    pub note: String,
    pub case_no: String,
    pub cause: String,
}

/// Aggregated row for UI / playbook / search honesty.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceLessonStat {
    pub evidence_type: String,
    pub admitted: String,
    pub reason_tag: String,
    pub n: usize,
    pub sample_case_nos: Vec<String>,
    pub notes: Vec<String>,
    pub can_say_usual: bool,
    /// Ready-to-show honesty line
    pub honesty_line: String,
}

/// Parse structured events from an evidence card body.
pub fn parse_events_from_content(content: &str, case_no: &str, cause: &str) -> Vec<EvidenceEvent> {
    let mut out = Vec::new();
    for line in content.lines() {
        let t = line.trim().trim_start_matches(|c: char| {
            c.is_ascii_digit() || c == '.' || c == ')' || c == '、' || c == '•' || c == '-' || c == '·'
        }).trim();
        if t.is_empty() || !t.contains("类型") {
            continue;
        }
        let evidence_type = field_after(t, &["类型", "证据类型"]).unwrap_or_default();
        if evidence_type.chars().count() < 2 {
            continue;
        }
        let admitted_raw = field_after(t, &["结果", "采信结果", "采信"]).unwrap_or_default();
        let admitted = normalize_admitted(&admitted_raw);
        let reason_tag = field_after(t, &["标签", "理由标签", "理由"]).unwrap_or_default();
        let note = field_after(t, &["说明", "教训", "备注"]).unwrap_or_else(|| {
            // remainder after first pipe segments
            t.chars().take(200).collect()
        });
        out.push(EvidenceEvent {
            evidence_type: evidence_type.chars().take(40).collect(),
            admitted,
            reason_tag: reason_tag.chars().take(40).collect(),
            note: note.chars().take(200).collect(),
            case_no: case_no.to_string(),
            cause: cause.to_string(),
        });
    }
    out
}

/// Load all active evidence cards and aggregate by (type, admitted, reason_tag).
pub fn list_evidence_stats(
    conn: &Connection,
    matter_filter: Option<&str>,
) -> Result<Vec<EvidenceLessonStat>> {
    let entries = query::search_entries(conn, Some("evidence"), "", &[], 200)?;
    let mut events: Vec<EvidenceEvent> = Vec::new();
    for e in &entries {
        let cause = cause_from_entry(e);
        if let Some(f) = matter_filter {
            let f = f.trim();
            if !f.is_empty()
                && !cause.contains(f)
                && !e.tags.iter().any(|t| t.contains(f))
                && !e.title.contains(f)
            {
                continue;
            }
        }
        let case_no = e
            .source_ref
            .split('#')
            .next()
            .unwrap_or(&e.source_ref)
            .to_string();
        let mut parsed = parse_events_from_content(&e.content, &case_no, &cause);
        if parsed.is_empty() {
            // fallback: one synthetic event from summary
            if !e.summary.is_empty() {
                parsed.push(EvidenceEvent {
                    evidence_type: e.summary.chars().take(40).collect(),
                    admitted: "unknown".into(),
                    reason_tag: String::new(),
                    note: e.summary.clone(),
                    case_no,
                    cause,
                });
            }
        }
        events.extend(parsed);
    }
    Ok(aggregate_events(&events))
}

/// Markdown section for playbook drafts / search honesty.
pub fn format_stats_section(stats: &[EvidenceLessonStat], max_rows: usize) -> String {
    if stats.is_empty() {
        return "（库内暂无结构化采信教训卡；仍以各案举证路线为准）".into();
    }
    let mut lines = Vec::new();
    for s in stats.iter().take(max_rows) {
        let cases = if s.sample_case_nos.is_empty() {
            String::new()
        } else {
            format!(" · 样本 {}", s.sample_case_nos.join("、"))
        };
        let tag = if s.reason_tag.is_empty() {
            String::new()
        } else {
            format!(" / {}", s.reason_tag)
        };
        lines.push(format!(
            "- **{}** · {}{} · n={}{}\n  {}",
            s.evidence_type,
            admitted_zh(&s.admitted),
            tag,
            s.n,
            cases,
            s.honesty_line
        ));
        if let Some(note) = s.notes.first() {
            if !note.is_empty() {
                lines.push(format!("  摘录：{note}"));
            }
        }
    }
    lines.join("\n")
}

/// Scale notes from case cards (sample-level only).
pub fn list_scale_notes(conn: &Connection, matter_filter: Option<&str>, limit: usize) -> Result<Vec<(String, String)>> {
    let entries = query::search_entries(conn, Some("case"), "", &[], 100)?;
    let mut out = Vec::new();
    for e in entries {
        let cause = cause_from_entry(&e);
        if let Some(f) = matter_filter {
            let f = f.trim();
            if !f.is_empty() && !cause.contains(f) && !e.tags.iter().any(|t| t.contains(f)) {
                continue;
            }
        }
        if let Some(scale) = extract_scale_block(&e.content) {
            let cn = e
                .source_ref
                .split('#')
                .next()
                .unwrap_or(&e.source_ref)
                .to_string();
            out.push((cn, scale));
            if out.len() >= limit {
                break;
            }
        }
    }
    Ok(out)
}

pub fn format_scale_section(notes: &[(String, String)]) -> String {
    if notes.is_empty() {
        return "（库内暂无样本尺度线索；**禁止**编造金额/比例统计）".into();
    }
    let n = notes.len();
    let head = if n >= USUAL_MIN_SAMPLES {
        format!("基于库内 **{n}** 个样本的尺度摘录（非全国司法统计）：")
    } else {
        format!("基于库内 **{n}** 个样本（**样本偏少**，禁止说「通常判多少」）：")
    };
    let body: String = notes
        .iter()
        .map(|(cn, s)| format!("- {cn}：{s}"))
        .collect::<Vec<_>>()
        .join("\n");
    format!("{head}\n{body}")
}

// —— internals ——

fn aggregate_events(events: &[EvidenceEvent]) -> Vec<EvidenceLessonStat> {
    #[derive(Default)]
    struct Buf {
        cases: Vec<String>,
        notes: Vec<String>,
    }
    let mut map: BTreeMap<(String, String, String), Buf> = BTreeMap::new();
    for e in events {
        let key = (
            e.evidence_type.clone(),
            e.admitted.clone(),
            e.reason_tag.clone(),
        );
        let b = map.entry(key).or_default();
        if !e.case_no.is_empty() && !b.cases.contains(&e.case_no) {
            b.cases.push(e.case_no.clone());
        }
        if !e.note.is_empty() && !b.notes.contains(&e.note) {
            b.notes.push(e.note.clone());
        }
    }
    let mut out: Vec<EvidenceLessonStat> = map
        .into_iter()
        .map(|((evidence_type, admitted, reason_tag), b)| {
            let n = b.cases.len().max(1);
            let can_say_usual = n >= USUAL_MIN_SAMPLES;
            let honesty_line = if can_say_usual {
                format!("库内 {n} 案出现该模式（可称「较常见」于**你的库**，非全国）。")
            } else {
                format!("库内仅 {n} 案样本，**禁止**说「通常/一般法院」；仅列已知。")
            };
            EvidenceLessonStat {
                evidence_type,
                admitted,
                reason_tag,
                n,
                sample_case_nos: b.cases,
                notes: b.notes,
                can_say_usual,
                honesty_line,
            }
        })
        .collect();
    out.sort_by(|a, b| b.n.cmp(&a.n).then(a.evidence_type.cmp(&b.evidence_type)));
    out
}

fn cause_from_entry(e: &KnowledgeEntry) -> String {
    for t in &e.tags {
        if t == "办案可复用"
            || t == "用户确认"
            || t == "经验弹药"
            || t == "采信教训"
            || t == "证据"
            || t == "evidence"
            || t == "判例"
        {
            continue;
        }
        if t.chars().count() >= 2 {
            return t.clone();
        }
    }
    // title 【案由】…
    if let Some(rest) = e.title.strip_prefix('【') {
        if let Some(end) = rest.find('】') {
            return rest[..end].to_string();
        }
    }
    String::new()
}

fn extract_scale_block(content: &str) -> Option<String> {
    let markers = ["【尺度线索】", "### 尺度线索", "尺度线索："];
    for m in markers {
        if let Some(idx) = content.find(m) {
            let rest = &content[idx + m.len()..];
            let mut lines = Vec::new();
            for line in rest.lines().skip_while(|l| l.trim().is_empty()).take(6) {
                let t = line.trim();
                if t.starts_with('【') || t.starts_with("### ") {
                    break;
                }
                if !t.is_empty() {
                    lines.push(t.trim_start_matches(['-', '•', '·', '*', ' ']).trim().to_string());
                }
            }
            if !lines.is_empty() {
                let s = lines.join("；");
                if s.chars().count() >= 4 {
                    return Some(s.chars().take(180).collect());
                }
            }
        }
    }
    None
}

fn field_after(line: &str, labels: &[&str]) -> Option<String> {
    for label in labels {
        for sep in ["：", ":"] {
            let pat = format!("{label}{sep}");
            if let Some(pos) = line.find(&pat) {
                let rest = &line[pos + pat.len()..];
                // Stop only at the next *labeled field* (name + ：/:), not value words like 「采信」.
                let mut end = rest.len();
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
                for delim in [" | ", "｜", " · "] {
                    if let Some(i) = rest.find(delim) {
                        end = end.min(i);
                    }
                }
                let v = rest[..end].trim().trim_end_matches(['；', ';', '，', ',']).trim();
                if !v.is_empty() {
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

fn normalize_admitted(s: &str) -> String {
    let t = s.trim();
    if t.is_empty() {
        return "unknown".into();
    }
    if t.contains("未采信") || t.contains("驳回") || t.contains("不予") || t.contains("rejected") {
        return "rejected".into();
    }
    if t.contains("部分") || t.contains("partial") {
        return "partial".into();
    }
    if t.contains("采信") || t.contains("确认") || t.contains("admitted") || t.contains("支持") {
        return "admitted".into();
    }
    "unknown".into()
}

fn admitted_zh(s: &str) -> &'static str {
    match s {
        "admitted" => "采信",
        "rejected" => "未采信/驳回",
        "partial" => "部分采信",
        _ => "结果未明",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_db;
    use crate::models::{EntryType, KnowledgeEntry};
    use crate::query::save_entry;

    #[test]
    fn parse_and_aggregate_honesty() {
        let content = "【采信教训事件】\n\
1. 类型：转账记录 结果：采信 标签：交付 说明：本案同步固定借款合意\n\
2. 类型：聊天记录 结果：部分采信 标签：合意 说明：仅证明联系\n";
        let ev = parse_events_from_content(content, "（2024）测1号", "民间借贷纠纷");
        assert_eq!(ev.len(), 2);
        assert_eq!(ev[0].admitted, "admitted");
        assert_eq!(ev[1].admitted, "partial");

        let stats = aggregate_events(&ev);
        assert!(!stats.is_empty());
        assert!(!stats[0].can_say_usual);
        assert!(stats[0].honesty_line.contains("禁止"));
    }

    #[test]
    fn list_stats_from_db() {
        let c = init_db(std::path::Path::new(":memory:")).unwrap();
        let e = KnowledgeEntry::new(
            EntryType::Evidence,
            "【民间借贷纠纷】采信教训",
            "【采信教训事件】\n1. 类型：转账记录 结果：采信 标签：交付 说明：需合意\n",
        )
        .with_summary("转账记录·采信")
        .with_source("（2024）测1号#evidence")
        .with_tags(vec!["采信教训".into(), "民间借贷纠纷".into()]);
        save_entry(&c, &e).unwrap();
        let stats = list_evidence_stats(&c, Some("民间借贷")).unwrap();
        assert_eq!(stats.len(), 1);
        assert_eq!(stats[0].n, 1);
        assert!(!stats[0].can_say_usual);
    }
}
