//! 文件格式检测。优先用魔数（magic bytes），兜底用扩展名。

use std::path::Path;

use crate::FileFormat;

/// 检测文件格式。先读魔数，再用扩展名兜底。
pub async fn detect_format(path: &Path) -> FileFormat {
    // 尝试读前 8 字节
    if let Ok(bytes) = tokio::fs::read(path).await {
        if !bytes.is_empty() {
            let magic = &bytes[..bytes.len().min(8)];
            if let Some(fmt) = by_magic(magic) {
                return fmt;
            }
        }
    }

    // 魔数没匹配到，用扩展名兜底
    by_extension(path)
}

/// 魔数检测
fn by_magic(bytes: &[u8]) -> Option<FileFormat> {
    // PDF: %PDF
    if bytes.len() >= 4 && bytes[0] == 0x25 && bytes[1] == 0x50 && bytes[2] == 0x44 && bytes[3] == 0x46
    {
        return Some(FileFormat::Pdf);
    }
    // DOCX/XLSX/PPTX: ZIP (PK\x03\x04)
    if bytes.len() >= 2 && bytes[0] == 0x50 && bytes[1] == 0x4B
    {
        return Some(FileFormat::Docx);
    }
    // DOC: \xD0\xCF\x11\xE0 (OLE2 / CFB)
    if bytes.len() >= 4
        && bytes[0] == 0xD0 && bytes[1] == 0xCF && bytes[2] == 0x11 && bytes[3] == 0xE0
    {
        return Some(FileFormat::Doc);
    }
    None
}

/// 扩展名兜底
fn by_extension(path: &Path) -> FileFormat {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .as_deref()
    {
        Some("pdf") => FileFormat::Pdf,
        Some("docx") => FileFormat::Docx,
        Some("doc") => FileFormat::Doc,
        _ => FileFormat::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_pdf_magic() {
        assert_eq!(by_magic(b"%PDF-1.4"), Some(FileFormat::Pdf));
    }

    #[test]
    fn test_zip_magic() {
        assert_eq!(by_magic(b"PK\x03\x04..."), Some(FileFormat::Docx));
    }

    #[test]
    fn test_doc_magic() {
        let magic = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
        assert_eq!(by_magic(magic), Some(FileFormat::Doc));
    }

    #[test]
    fn test_extension() {
        assert_eq!(by_extension(&PathBuf::from("合同.pdf")), FileFormat::Pdf);
        assert_eq!(by_extension(&PathBuf::from("合同.docx")), FileFormat::Docx);
        assert_eq!(by_extension(&PathBuf::from("合同.doc")), FileFormat::Doc);
        assert_eq!(by_extension(&PathBuf::from("图片.png")), FileFormat::Unknown);
    }
}
