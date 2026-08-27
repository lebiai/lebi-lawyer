//! Whether converted attachment text is enough for the model to "have read" it.

/// Lawyer-visible marker. Must not live inside dump blocks (those are stripped).
pub const UNREAD_MARKER: &str = "未能识别正文";

const MIN_USEFUL_CHARS: usize = 80;

pub fn unread_hint(file_name: &str) -> String {
    format!(
        "⚠ 「{file_name}」{UNREAD_MARKER}。请另存为 Word（.docx）或可检索的清晰 PDF，也可把可复制的文字粘贴到提问里。在此之前请勿当作已经读过该文件。"
    )
}

pub fn is_unread_extracted(text: &str) -> bool {
    useful_char_count(text) < MIN_USEFUL_CHARS
}

fn useful_char_count(text: &str) -> usize {
    text.chars()
        .filter(|c| c.is_alphanumeric() || is_cjk(*c))
        .count()
}

fn is_cjk(c: char) -> bool {
    let u = c as u32;
    (0x4E00..=0x9FFF).contains(&u)
        || (0x3400..=0x4DBF).contains(&u)
        || (0x3000..=0x303F).contains(&u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_whitespace_are_unread() {
        assert!(is_unread_extracted(""));
        assert!(is_unread_extracted("   \n\n  "));
        assert!(is_unread_extracted("1\n2\n3"));
    }

    #[test]
    fn real_paragraph_is_read() {
        let t = "甲方应在合同签订后十五日内支付首期款，逾期构成违约。".repeat(5);
        assert!(!is_unread_extracted(&t));
    }

    #[test]
    fn hint_is_visible_marker() {
        let h = unread_hint("判决书.doc");
        assert!(h.contains(UNREAD_MARKER));
        assert!(h.contains("判决书.doc"));
        assert!(!h.contains("--- 文件内容"));
    }
}
