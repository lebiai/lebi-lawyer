//! PDF 文本提取器。

use std::path::Path;

pub async fn extract(path: &Path) -> anyhow::Result<String> {
    let data = tokio::fs::read(path).await?;
    let text = pdf_extract::extract_text_from_mem(&data)
        .map_err(|e| anyhow::anyhow!("PDF 提取失败: {e}"))?;
    Ok(clean_text(&text))
}

/// 清理文本：段落间保留两个换行，其余空白合并
fn clean_text(text: &str) -> String {
    let mut result = String::new();
    let mut need_para_break = false;
    let mut first = true;

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            need_para_break = true;
        } else {
            if !first {
                if need_para_break {
                    result.push_str("\n\n");
                } else {
                    result.push('\n');
                }
            }
            result.push_str(trimmed);
            first = false;
            need_para_break = false;
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_text_compresses_newlines() {
        let raw = "First line\n\n\n\n\nSecond line";
        assert_eq!(clean_text(raw), "First line\n\nSecond line");
    }

    #[test]
    fn test_single_line() {
        assert_eq!(clean_text("Only one"), "Only one");
    }

    #[test]
    fn test_no_trailing() {
        assert_eq!(clean_text("Content\n\n\n"), "Content");
    }

    #[test]
    fn test_multi_paragraph() {
        let raw = "Para 1\n\nPara 2\n\n\nPara 3";
        assert_eq!(clean_text(raw), "Para 1\n\nPara 2\n\nPara 3");
    }

    #[test]
    fn test_consecutive_lines() {
        let raw = "Line1\nLine2\nLine3";
        assert_eq!(clean_text(raw), "Line1\nLine2\nLine3");
    }
}
