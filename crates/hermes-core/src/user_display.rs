//! Split **what the lawyer sees** from **what the model is fed**.
//!
//! Chat turns embed converted PDF/Word into extra User text blocks so the
//! model can read them. Those dumps must not appear as the lawyer's own note
//! or as the work-record title.

use crate::{ContentBlock, Message, Role};

/// Filename + optional workspace path extracted from an upload dump.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadMention {
    pub name: String,
}

/// Lawyer-visible question: original prompt with upload dumps stripped.
pub fn visible_user_question(messages_or_blocks: &[ContentBlock]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for b in messages_or_blocks {
        if let ContentBlock::Text { text } = b {
            let vis = strip_embedded_uploads(text);
            if !vis.is_empty() {
                parts.push(vis);
            }
        }
    }
    parts.join("\n").trim().to_string()
}

pub fn upload_names_from_blocks(blocks: &[ContentBlock]) -> Vec<String> {
    let mut names = Vec::new();
    for b in blocks {
        if let ContentBlock::Text { text } = b {
            for n in extract_upload_names(text) {
                if !names.iter().any(|x| x == &n) {
                    names.push(n);
                }
            }
        }
    }
    names
}

pub fn visible_question_from_message(msg: &Message) -> String {
    if msg.role != Role::User {
        return String::new();
    }
    visible_user_question(&msg.content)
}

/// Truncate for sidebar titles (Unicode scalar count).
pub fn title_from_question(question: &str, max_chars: usize) -> String {
    let t = question.trim();
    if t.is_empty() {
        return String::new();
    }
    let first = t.lines().find(|l| !l.trim().is_empty()).unwrap_or(t).trim();
    if first.chars().count() <= max_chars {
        first.to_string()
    } else {
        let head: String = first.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{head}…")
    }
}

pub fn extract_upload_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in text.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("--- 文件内容:") {
            let name = rest
                .split('(')
                .next()
                .unwrap_or(rest)
                .trim()
                .trim_end_matches("---")
                .trim();
            if !name.is_empty() {
                names.push(name.to_string());
            }
            continue;
        }
        if let Some(rest) = l.strip_prefix("[用户上传了文件:") {
            let name = rest.trim_end_matches(']').trim();
            if !name.is_empty() {
                names.push(name.to_string());
            }
            continue;
        }
        if let Some(rest) = l.strip_prefix("[Attached file:") {
            let name = rest.trim_end_matches(']').trim();
            if !name.is_empty() {
                names.push(name.to_string());
            }
        }
    }
    names
}

pub fn strip_embedded_uploads(text: &str) -> String {
    let mut out = String::new();
    let mut skip_dump = false;
    let mut skip_path_block = false;

    for line in text.lines() {
        let t = line.trim();
        if skip_dump {
            if t.starts_with("--- 文件内容结束") {
                skip_dump = false;
            }
            continue;
        }
        if t.starts_with("--- 文件内容:") {
            skip_dump = true;
            continue;
        }
        if t.starts_with("[用户上传了文件:")
            || t.starts_with("[Attached file:")
            || t.starts_with("[文件保存失败:")
            || t.starts_with("[文件解码失败:")
            || t.starts_with("[图片:")
        {
            skip_path_block = true;
            continue;
        }
        if skip_path_block {
            if t.starts_with("文件路径:")
                || t.contains("自动转换失败")
                || t.contains("可用 read")
                || t.contains("原始文件已保存在工作区")
            {
                continue;
            }
            if t.is_empty() {
                skip_path_block = false;
                continue;
            }
            skip_path_block = false;
        }
        out.push_str(line);
        out.push('\n');
    }
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ContentBlock;

    #[test]
    fn strips_full_docx_dump_keeps_question() {
        let raw = "请审查这份合同的违约条款。\n\
                   \n--- 文件内容: 采购合同.docx (1200 字符) ---\n\
                   文件路径: /tmp/a.docx\n\
                   甲方……很长正文\n\
                   --- 文件内容结束 ---\n";
        assert_eq!(strip_embedded_uploads(raw), "请审查这份合同的违约条款。");
        assert_eq!(
            extract_upload_names(raw),
            vec!["采购合同.docx".to_string()]
        );
    }

    #[test]
    fn strips_doc_path_note() {
        let raw = "分析案例\n\
                   \n[用户上传了文件: 判决书.doc]\n\
                   文件路径: /Users/a/.lebi-superlawyer/workspace/uploads/判决书.doc（原始文件已保存在工作区，可用 read 或 convert 工具读取和分析）\n";
        assert_eq!(strip_embedded_uploads(raw), "分析案例");
        assert_eq!(extract_upload_names(raw), vec!["判决书.doc".to_string()]);
    }

    #[test]
    fn question_from_two_blocks() {
        let blocks = vec![
            ContentBlock::Text {
                text: "分析案例".into(),
            },
            ContentBlock::Text {
                text: "\n[用户上传了文件: 白某.doc]\n文件路径: /x/白某.doc（原始文件已保存在工作区）\n"
                    .into(),
            },
        ];
        assert_eq!(visible_user_question(&blocks), "分析案例");
        assert_eq!(upload_names_from_blocks(&blocks), vec!["白某.doc".to_string()]);
    }

    #[test]
    fn keeps_unread_warning() {
        let blocks = vec![
            ContentBlock::Text {
                text: "分析案例".into(),
            },
            ContentBlock::Text {
                text: "⚠ 「判决书.doc」未能识别正文。请另存为 Word（.docx）。".into(),
            },
            ContentBlock::Text {
                text: "\n[用户上传了文件: 判决书.doc]\n文件路径: /x/a.doc（禁止假装已读全文。）\n"
                    .into(),
            },
        ];
        let vis = visible_user_question(&blocks);
        assert!(vis.contains("分析案例"));
        assert!(vis.contains("未能识别正文"));
        assert!(!vis.contains("[用户上传了文件"));
    }

    #[test]
    fn title_truncates() {
        assert_eq!(title_from_question("短", 60), "短");
        let long: String = "甲".repeat(80);
        let t = title_from_question(&long, 8);
        assert!(t.ends_with('…'));
        assert_eq!(t.chars().count(), 8);
    }
}
