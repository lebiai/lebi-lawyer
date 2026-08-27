//! Case-type playbooks (E3): aggregate user-confirmed ammo cards into a playbook draft.
//! Never auto-write: caller must confirm. n_samples < 3 → no 「通常」wording.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::models::{EntryType, KnowledgeEntry};
use crate::query::{self, Result};

/// Minimum unique cases before UI may say "常见/通常".
pub const USUAL_MIN_SAMPLES: usize = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybookSuggestion {
    pub matter_key: String,
    pub display_name: String,
    pub n_samples: usize,
    pub sample_case_nos: Vec<String>,
    pub pattern_tags: Vec<String>,
    /// Draft body ready for preview / confirm
    pub draft_title: String,
    pub draft_summary: String,
    pub draft_content: String,
    pub can_say_usual: bool,
    pub already_saved: bool,
}

/// List aggregation candidates from active case/rule/strategy ammo (excludes existing playbooks as sources).
pub fn suggest_playbooks(conn: &Connection) -> Result<Vec<PlaybookSuggestion>> {
    let entries = list_active_ammo(conn)?;
    let mut groups: BTreeMap<String, GroupBuf> = BTreeMap::new();

    for e in &entries {
        let key = matter_key_for(e);
        if key.is_empty() || key == "未列明案由" {
            continue;
        }
        let g = groups.entry(key.clone()).or_insert_with(|| GroupBuf {
            matter_key: key,
            cases: BTreeSet::new(),
            tags: BTreeSet::new(),
            pathways: Vec::new(),
            proofs: Vec::new(),
            rules: Vec::new(),
        });
        if let Some(cn) = base_case_no(&e.source_ref) {
            g.cases.insert(cn);
        }
        for t in &e.tags {
            if is_noise_tag(t) {
                continue;
            }
            g.tags.insert(t.clone());
        }
        match e.entry_type.as_str() {
            "strategy" => {
                extract_section_lines(&e.content, "【应对路径】", &mut g.pathways, 12);
                extract_proof_snippets(&e.content, &mut g.proofs, 8);
            }
            "rule" => {
                if !e.summary.is_empty() {
                    g.rules.push(e.summary.clone());
                } else {
                    let one: String = e.content.chars().take(160).collect();
                    if one.chars().count() >= 12 {
                        g.rules.push(one);
                    }
                }
            }
            _ => {}
        }
    }

    let mut out = Vec::new();
    for (_, g) in groups {
        if g.cases.is_empty() {
            continue;
        }
        // Need at least one path or rule to be useful
        if g.pathways.is_empty() && g.rules.is_empty() && g.proofs.is_empty() {
            continue;
        }
        let n = g.cases.len();
        let can_say_usual = n >= USUAL_MIN_SAMPLES;
        let sample_case_nos: Vec<String> = g.cases.iter().cloned().collect();
        let pattern_tags: Vec<String> = g.tags.iter().take(8).cloned().collect();
        let slug = slugify(&g.matter_key);
        let source_ref = format!("playbook:{slug}");
        let already_saved = query::query_by_source(conn, "playbook", &source_ref)?
            .is_some();

        let evid_stats =
            crate::evidence::list_evidence_stats(conn, Some(&g.matter_key)).unwrap_or_default();
        let scale_notes =
            crate::evidence::list_scale_notes(conn, Some(&g.matter_key), 5).unwrap_or_default();
        let (title, summary, content) =
            render_draft(&g, can_say_usual, &evid_stats, &scale_notes);

        out.push(PlaybookSuggestion {
            matter_key: g.matter_key.clone(),
            display_name: g.matter_key.clone(),
            n_samples: n,
            sample_case_nos,
            pattern_tags,
            draft_title: title,
            draft_summary: summary,
            draft_content: content,
            can_say_usual,
            already_saved,
        });
    }

    out.sort_by(|a, b| b.n_samples.cmp(&a.n_samples).then(a.matter_key.cmp(&b.matter_key)));
    Ok(out)
}

/// Persist a confirmed playbook (user-approved draft).
pub fn confirm_playbook(
    conn: &Connection,
    matter_key: &str,
    title: &str,
    summary: &str,
    content: &str,
    sample_case_nos: &[String],
    pattern_tags: &[String],
) -> Result<String> {
    let slug = slugify(matter_key);
    let source_ref = format!("playbook:{slug}");
    let n = sample_case_nos.len();
    let mut tags = vec![
        "案型经验包".into(),
        "用户确认".into(),
        "playbook".into(),
        matter_key.to_string(),
    ];
    for t in pattern_tags {
        if !tags.contains(t) {
            tags.push(t.clone());
        }
    }

    let meta = serde_json::json!({
        "kind": "playbook",
        "matter_key": matter_key,
        "n_samples": n,
        "sample_case_nos": sample_case_nos,
        "can_say_usual": n >= USUAL_MIN_SAMPLES,
    });

    let mut entry = KnowledgeEntry::new(EntryType::Playbook, title, content)
        .with_summary(summary)
        .with_source(&source_ref)
        .with_tags(tags)
        .with_metadata(meta);

    if let Ok(Some(existing)) = query::query_by_source(conn, "playbook", &source_ref) {
        entry.id = existing.id;
    }

    query::save_entry(conn, &entry)
}

/// List saved playbooks.
pub fn list_playbooks(conn: &Connection, limit: usize) -> Result<Vec<KnowledgeEntry>> {
    query::search_entries(conn, Some("playbook"), "", &[], limit.max(1).min(50))
}

// —— internals ——

struct GroupBuf {
    matter_key: String,
    cases: BTreeSet<String>,
    tags: BTreeSet<String>,
    pathways: Vec<String>,
    proofs: Vec<String>,
    rules: Vec<String>,
}

fn list_active_ammo(conn: &Connection) -> Result<Vec<KnowledgeEntry>> {
    let mut all = Vec::new();
    for et in ["case", "rule", "strategy"] {
        let batch = query::search_entries(conn, Some(et), "", &[], 200)?;
        all.extend(batch);
    }
    Ok(all)
}

fn matter_key_for(e: &KnowledgeEntry) -> String {
    // Prefer tag that looks like 案由 (not system tags)
    for t in &e.tags {
        if is_noise_tag(t) {
            continue;
        }
        if t.contains("纠纷") || t.contains("继承") || t.contains("借贷") || t.contains("合同") {
            return t.clone();
        }
    }
    // Title: 【案由】…
    if let Some(rest) = e.title.strip_prefix('【') {
        if let Some(end) = rest.find('】') {
            let inside = rest[..end].trim();
            if !inside.is_empty() && inside != "经验弹药" {
                return inside.to_string();
            }
        }
    }
    // Content line 案由：
    for line in e.content.lines() {
        let t = line.trim();
        for sep in ["案由：", "案由:"] {
            if let Some(v) = t.strip_prefix(sep) {
                let v = v.trim();
                if !v.is_empty() {
                    return v.to_string();
                }
            }
        }
    }
    e.tags
        .iter()
        .find(|t| !is_noise_tag(t))
        .cloned()
        .unwrap_or_default()
}

fn is_noise_tag(t: &str) -> bool {
    matches!(
        t,
        "判例"
            | "办案可复用"
            | "用户确认"
            | "经验弹药"
            | "策略"
            | "裁判规则"
            | "办案路径"
            | "案型经验包"
            | "playbook"
    ) || t.starts_with("rule-")
}

fn base_case_no(source_ref: &str) -> Option<String> {
    let s = source_ref.split('#').next()?.trim();
    if s.is_empty() || s.starts_with("playbook:") {
        return None;
    }
    if s.contains('号') || s.contains("民") || s.contains("刑") {
        Some(s.to_string())
    } else {
        None
    }
}

fn extract_section_lines(content: &str, heading: &str, out: &mut Vec<String>, max: usize) {
    let mut in_sec = false;
    for line in content.lines() {
        let t = line.trim();
        if t.contains(heading) {
            in_sec = true;
            continue;
        }
        if in_sec && t.starts_with('【') && !t.contains(heading) {
            break;
        }
        if in_sec {
            let cleaned = t
                .trim_start_matches(['*', '-', '·', '>', '#'])
                .trim()
                .trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | '、' | ')'));
            let cleaned = cleaned.trim();
            if cleaned.chars().count() >= 8
                && !cleaned.starts_with("（")
                && !out.iter().any(|x| x == cleaned)
            {
                out.push(cleaned.to_string());
                if out.len() >= max {
                    return;
                }
            }
        }
    }
}

fn extract_proof_snippets(content: &str, out: &mut Vec<String>, max: usize) {
    let mut in_sec = false;
    for line in content.lines() {
        let t = line.trim();
        if t.contains("【举证路线】") {
            in_sec = true;
            continue;
        }
        if in_sec && t.starts_with('【') && !t.contains("举证") {
            break;
        }
        if in_sec && (t.contains("目标") || t.starts_with("####")) {
            let g = t
                .trim_start_matches('#')
                .trim()
                .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ');
            if g.chars().count() >= 4 && !out.iter().any(|x| x == g) {
                out.push(g.to_string());
                if out.len() >= max {
                    return;
                }
            }
        }
    }
}

fn render_draft(
    g: &GroupBuf,
    can_say_usual: bool,
    evid_stats: &[crate::evidence::EvidenceLessonStat],
    scale_notes: &[(String, String)],
) -> (String, String, String) {
    let n = g.cases.len();
    let tone = if can_say_usual {
        format!("基于你库内 **{n}** 个样本案的归纳（可称「较常见」路径）。")
    } else {
        format!(
            "基于你库内 **{n}** 个样本案的归纳（样本偏少，**禁止**说「通常/一般法院」；仅列已知样本做法）。"
        )
    };
    let title = format!("【案型】{} · 经验包（{n}案）", g.matter_key);
    let summary = if can_say_usual {
        format!("{}：库内{n}案路径归纳", g.matter_key)
    } else {
        format!("{}：库内{n}案（样本不足，仅供参考）", g.matter_key)
    };

    let cases: String = g
        .cases
        .iter()
        .map(|c| format!("- {c}"))
        .collect::<Vec<_>>()
        .join("\n");
    let paths: String = g
        .pathways
        .iter()
        .take(10)
        .enumerate()
        .map(|(i, s)| format!("{}. {s}", i + 1))
        .collect::<Vec<_>>()
        .join("\n");
    let proofs: String = g
        .proofs
        .iter()
        .take(8)
        .map(|s| format!("- {s}"))
        .collect::<Vec<_>>()
        .join("\n");
    let rules: String = g
        .rules
        .iter()
        .take(6)
        .enumerate()
        .map(|(i, s)| format!("{}. {s}", i + 1))
        .collect::<Vec<_>>()
        .join("\n");
    let tags: String = g.tags.iter().take(8).cloned().collect::<Vec<_>>().join("；");
    let evid_sec = crate::evidence::format_stats_section(evid_stats, 8);
    let scale_sec = crate::evidence::format_scale_section(scale_notes);

    let content = format!(
        "【案型经验包】\n\
         案型：{matter}\n\
         样本数：{n}\n\
         模式标签：{tags}\n\n\
         {tone}\n\n\
         【样本案号】\n{cases}\n\n\
         【应对路径（从样本路径卡归纳）】\n{paths}\n\n\
         【举证目标线索】\n{proofs}\n\n\
         【可引用规则摘录】\n{rules}\n\n\
         【采信教训统计（E4·不替代举证路线）】\n{evid}\n\n\
         【尺度线索（样本级）】\n{scale}\n\n\
         【使用纪律】\n\
         - 标注【经验库·非本案原文】+ 样本案号；\n\
         - 禁止用本包填补新案未举证事实；\n\
         - 样本不足时禁止「法院通常」；\n\
         - 采信计数仅描述你的库，禁止当作全国统计。\n",
        matter = g.matter_key,
        n = n,
        tags = if tags.is_empty() { "（无）".into() } else { tags },
        tone = tone,
        cases = if cases.is_empty() {
            "（无）".into()
        } else {
            cases
        },
        paths = if paths.is_empty() {
            "（样本中暂无路径卡）".into()
        } else {
            paths
        },
        proofs = if proofs.is_empty() {
            "（样本中暂无举证目标）".into()
        } else {
            proofs
        },
        rules = if rules.is_empty() {
            "（样本中暂无规则卡）".into()
        } else {
            rules
        },
        evid = evid_sec,
        scale = scale_sec,
    );

    (title, summary, content)
}

fn slugify(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_alphanumeric() {
            out.push(c);
        } else if matches!(c, '-' | '_' | '·') {
            out.push('-');
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        format!("{:x}", md5_lite(s))
    } else {
        out.chars().take(48).collect()
    }
}

fn md5_lite(s: &str) -> u64 {
    // tiny non-crypto hash for empty slug fallback
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_db;
    use crate::query::save_entry;

    fn conn() -> Connection {
        init_db(std::path::Path::new(":memory:")).unwrap()
    }

    #[test]
    fn suggest_and_confirm_playbook() {
        let c = conn();
        let case = KnowledgeEntry::new(
            EntryType::Case,
            "【遗嘱继承纠纷】支持 · （2025）测1号",
            "要旨\n\n【尺度线索】（样本级·非全国统计）\n支持按遗嘱继承房产份额\n",
        )
        .with_source("（2025）测1号")
        .with_tags(vec!["遗嘱继承纠纷".into(), "办案可复用".into()]);
        let path = KnowledgeEntry::new(
            EntryType::Strategy,
            "【遗嘱继承纠纷】办案路径",
            "【应对路径】\n1. 先固定遗嘱原件与形式要件\n2. 处理失联继承人公告\n\n【举证路线】\n#### 目标1：证明遗嘱真实\n- 建议证据：原件\n",
        )
        .with_source("（2025）测1号#pathway")
        .with_tags(vec!["遗嘱继承纠纷".into(), "办案路径".into()]);
        let rule = KnowledgeEntry::new(
            EntryType::Rule,
            "规则",
            "【要件】遗嘱有效 【法条】民法典第一千一百二十三条 【结论】按遗嘱继承",
        )
        .with_summary("遗嘱有效则按遗嘱继承")
        .with_source("（2025）测1号#rule-1")
        .with_tags(vec!["遗嘱继承纠纷".into()]);
        let evid = KnowledgeEntry::new(
            EntryType::Evidence,
            "【遗嘱继承纠纷】采信教训",
            "【采信教训事件】\n1. 类型：自书遗嘱 结果：采信 标签：形式要件 说明：原件与笔迹一致被采信\n",
        )
        .with_summary("自书遗嘱·采信")
        .with_source("（2025）测1号#evidence")
        .with_tags(vec!["采信教训".into(), "遗嘱继承纠纷".into()]);
        save_entry(&c, &case).unwrap();
        save_entry(&c, &path).unwrap();
        save_entry(&c, &rule).unwrap();
        save_entry(&c, &evid).unwrap();

        let sug = suggest_playbooks(&c).unwrap();
        assert!(!sug.is_empty());
        let s = sug
            .iter()
            .find(|x| x.matter_key.contains("遗嘱"))
            .expect("group");
        assert_eq!(s.n_samples, 1);
        assert!(!s.can_say_usual);
        assert!(s.draft_content.contains("应对路径"));
        assert!(s.draft_content.contains("禁止"));
        assert!(s.draft_content.contains("采信教训"));
        assert!(s.draft_content.contains("尺度") || s.draft_content.contains("样本"));

        let id = confirm_playbook(
            &c,
            &s.matter_key,
            &s.draft_title,
            &s.draft_summary,
            &s.draft_content,
            &s.sample_case_nos,
            &s.pattern_tags,
        )
        .unwrap();
        assert!(!id.is_empty());
        let listed = list_playbooks(&c, 10).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].entry_type, "playbook");
    }
}
