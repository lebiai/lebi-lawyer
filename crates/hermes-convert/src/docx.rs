//! DOCX 解析器。
//!
//! DOCX 本质是 ZIP 包，核心内容在 `word/document.xml`。

use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;

/// 从 DOCX 文件中提取 Markdown 文本
pub async fn extract(path: &Path) -> anyhow::Result<String> {
    let data = tokio::fs::read(path).await?;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(data))?;

    // 找到 word/document.xml
    let mut doc_xml = None;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        if name == "word/document.xml" || name.ends_with("/document.xml") {
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut entry, &mut buf)?;
            doc_xml = Some(buf);
            break;
        }
    }

    let xml = doc_xml.ok_or_else(|| anyhow::anyhow!("no document.xml found in DOCX"))?;
    extract_text_from_xml(&xml)
}

/// 从 DOCX 的 XML 中提取文本
fn extract_text_from_xml(xml: &[u8]) -> anyhow::Result<String> {
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let mut paragraphs: Vec<String> = Vec::new();
    let mut current_text = String::new();
    let mut in_text = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                // w:t = text element
                if tag.ends_with(":t") || tag == "w:t" {
                    in_text = true;
                }
            }
            Ok(Event::Text(ref e)) => {
                if in_text {
                    if let Ok(t) = e.unescape() {
                        current_text.push_str(&t);
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if tag.ends_with(":t") || tag == "w:t" {
                    in_text = false;
                }
                // w:p = end of paragraph
                if tag.ends_with(":p") || tag == "w:p" {
                    let trimmed = current_text.trim().to_string();
                    if !trimmed.is_empty() {
                        paragraphs.push(trimmed);
                    }
                    current_text.clear();
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(anyhow::anyhow!("XML parse error: {e}")),
            _ => {}
        }
        buf.clear();
    }

    Ok(paragraphs.join("\n\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_simple_paragraph() {
        let xml = b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>
<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">
  <w:body>
    <w:p>
      <w:r><w:t>Hello World</w:t></w:r>
    </w:p>
    <w:p>
      <w:r><w:t>Second paragraph</w:t></w:r>
    </w:p>
  </w:body>
</w:document>";
        let result = extract_text_from_xml(xml).unwrap();
        assert_eq!(result, "Hello World\n\nSecond paragraph");
    }

    #[test]
    fn test_extract_empty_document() {
        let xml = b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>
<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">
  <w:body/>
</w:document>";
        let result = extract_text_from_xml(xml).unwrap();
        assert_eq!(result, "");
    }
}
