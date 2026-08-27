//! Legacy .doc (Word 97-2003) conversion.
//!
//! Only uses Python `olefile` — the only reliably working approach on this
//! system. Handles two types of old .doc files:
//! 1. Word HTML docs: HTML content with GBK/GB2312 encoding
//! 2. Standard binary docs: UTF-16LE text in WordDocument stream
//!
//! Other approaches (textutil, antiword, LibreOffice) are intentionally NOT
//! included because they are unreliable or unavailable on this system.

use std::path::Path;

/// Extract plain text from a legacy .doc file via Python `olefile`.
pub async fn extract(input: &Path) -> Result<String, String> {
    let input = input.to_path_buf();
    tracing::info!(input = %input.display(), "doc::extract via python olefile");

    let script = r#"
import sys, re

try:
    import olefile
    ole = olefile.OleFileIO(sys.argv[1])

    if ole.exists('WordDocument'):
        data = ole.openstream('WordDocument').read()
        text = None

        # Strategy A: GBK/GB2312 (most common for Chinese Word HTML .doc)
        for enc in ('gbk', 'gb2312', 'gb18030'):
            try:
                decoded = data.decode(enc, errors='replace')
                has_html = '<html' in decoded.lower() or '<body' in decoded.lower()
                has_cjk = any('\u4e00' <= c <= '\u9fff' for c in decoded)
                if has_html or has_cjk:
                    cleaned = re.sub(r'<style[^>]*>.*?</style>', '', decoded, flags=re.DOTALL|re.IGNORECASE)
                    cleaned = re.sub(r'<script[^>]*>.*?</script>', '', cleaned, flags=re.DOTALL|re.IGNORECASE)
                    cleaned = re.sub(r'<[^>]+>', '\n', cleaned)
                    cleaned = cleaned.replace('&nbsp;', ' ').replace('&amp;', '&')
                    cleaned = re.sub(r'\n{3,}', '\n\n', cleaned)
                    cleaned = cleaned.strip()
                    if len(cleaned) > 20:
                        text = cleaned
                        break
            except Exception:
                pass

        # Strategy B: UTF-16LE (standard Unicode Word documents)
        if text is None:
            try:
                decoded = data.decode('utf-16-le', errors='replace')
                cleaned = ''.join(c for c in decoded if c.isprintable() or c in '\n\r\t\x0c')
                cleaned = cleaned.strip().strip('\x00')
                cjk = sum(1 for c in cleaned if '\u4e00' <= c <= '\u9fff')
                if cjk > 5 or len(cleaned) > 50:
                    text = cleaned
            except Exception:
                pass

        # Strategy C: Raw ASCII extraction (last resort)
        if text is None:
            chars = []
            for b in data:
                if 0x20 <= b < 0x7F or b in (0x0A, 0x0D, 0x09):
                    chars.append(chr(b))
                elif len(chars) > 0 and chars[-1] not in ('\n', ' '):
                    chars.append(' ')
            text = ''.join(chars).strip()

        if text and len(text) > 10:
            print(text)
            ole.close()
            sys.exit(0)

    ole.close()
except Exception:
    pass
sys.exit(1)
"#;

    let output = tokio::process::Command::new("python3")
        .arg("-c")
        .arg(script)
        .arg(&input)
        .output()
        .await
        .map_err(|e| format!("python3 not available: {e}"))?;

    if output.status.success() {
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !text.is_empty() {
            return Ok(text);
        }
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    Err(format!(
        "无法读取 .doc 文件。Python olefile 提取失败 (exit={}): {}",
        output.status.code().unwrap_or(-1),
        if stderr.is_empty() {
            "无输出"
        } else {
            stderr.as_ref()
        }
    ))
}
