//! Markdown → DOCX renderer.
//!
//! Parses Markdown with `pulldown-cmark` and generates a valid `.docx`
//! (OOXML) package using `quick_xml` for XML and `zip` for packaging.
//! No external OOXML library required.

use std::io::Write;
use std::path::Path;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText};
use quick_xml::Writer as XmlWriter;
use thiserror::Error;
use zip::ZipWriter;

// ---------------------------------------------------------------------------
// Error type
// ---------------------------------------------------------------------------

#[derive(Debug, Error)]
pub enum RenderDocxError {
    #[error("xml generation error: {0}")]
    XmlGeneration(String),

    #[error("zip creation error: {0}")]
    ZipError(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("output file validation failed: {0}")]
    ValidationFailed(String),
}

impl From<zip::result::ZipError> for RenderDocxError {
    fn from(e: zip::result::ZipError) -> Self {
        RenderDocxError::ZipError(e.to_string())
    }
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Render Markdown text to a `.docx` file at `output_path`.
///
/// After writing the ZIP, the function re-opens it and validates that
/// `word/document.xml` exists and has a `<w:body>` element.
pub fn render_to_docx(markdown: &str, output_path: &Path) -> Result<(), RenderDocxError> {
    // 1. Parse markdown events
    let ooxml_events = parse_markdown(markdown);

    // 2. Build word/document.xml
    let doc_xml = build_document_xml(&ooxml_events)?;

    // 3. Build supporting XML files (styles + numbering so lists work in Word)
    let content_types = build_content_types_xml();
    let rels = build_rels_xml();
    let doc_rels = build_doc_rels_xml();
    let styles = build_styles_xml();
    let numbering = build_numbering_xml();

    // 4. Package into ZIP
    let file = std::fs::File::create(output_path)?;
    let mut zip = ZipWriter::new(file);
    let opts: zip::write::FileOptions<'_, ()> = zip::write::FileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    for (path, data) in &[
        ("[Content_Types].xml", &content_types),
        ("_rels/.rels", &rels),
        ("word/document.xml", &doc_xml),
        ("word/_rels/document.xml.rels", &doc_rels),
        ("word/styles.xml", &styles),
        ("word/numbering.xml", &numbering),
    ] {
        zip.start_file(*path, opts)?;
        zip.write_all(data.as_bytes())?;
    }

    zip.finish()?;

    // 5. Self-validate
    validate_docx(output_path)?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Intermediate representation
// ---------------------------------------------------------------------------

#[derive(Debug)]
enum OoxmlEvent {
    Text {
        content: String,
        bold: bool,
        italic: bool,
        code: bool,
    },
    ParagraphBreak,
    Heading {
        level: u32,
    },
    HeadingEnd,
    ListItemStart {
        ordered: bool,
    },
    ListItemEnd,
    CodeBlock {
        content: String,
    },
    ThematicBreak,
}

// ---------------------------------------------------------------------------
// Markdown parsing
// ---------------------------------------------------------------------------

fn parse_markdown(md: &str) -> Vec<OoxmlEvent> {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TABLES);
    let parser = Parser::new_ext(md, opts);

    let mut events: Vec<OoxmlEvent> = Vec::new();
    let mut in_list_item = false;
    let mut list_depth: Vec<bool> = Vec::new(); // true = ordered
    let mut in_code_block = false;
    let mut code_block_text = String::new();
    let mut pending_bold = false;
    let mut pending_italic = false;
    // Tables → pipe-separated paragraphs (simple OOXML, good enough for lawyer exports)
    let mut in_table = false;
    let mut in_table_head = false;
    let mut table_row_cells: Vec<String> = Vec::new();
    let mut table_cell_text = String::new();

    for event in parser {
        match event {
            Event::Start(tag) => match tag {
                Tag::Paragraph => {}
                Tag::Heading { level, .. } => {
                    events.push(OoxmlEvent::Heading {
                        level: match level {
                            HeadingLevel::H1 => 1,
                            HeadingLevel::H2 => 2,
                            HeadingLevel::H3 => 3,
                            HeadingLevel::H4 => 4,
                            HeadingLevel::H5 => 5,
                            HeadingLevel::H6 => 6,
                        },
                    });
                }
                Tag::List(start) => {
                    list_depth.push(start.is_some());
                }
                Tag::Item => {
                    in_list_item = true;
                    let is_ordered = list_depth.last().copied().unwrap_or(false);
                    events.push(OoxmlEvent::ListItemStart {
                        ordered: is_ordered,
                    });
                }
                Tag::CodeBlock(_kind) => {
                    in_code_block = true;
                    code_block_text.clear();
                }
                Tag::Emphasis => pending_italic = true,
                Tag::Strong => pending_bold = true,
                Tag::Strikethrough => {}
                Tag::Link { .. } | Tag::Image { .. } => {}
                Tag::Table(..) => {
                    in_table = true;
                }
                Tag::TableHead => {
                    in_table_head = true;
                }
                Tag::TableRow => {
                    table_row_cells.clear();
                }
                Tag::TableCell => {
                    table_cell_text.clear();
                }
                Tag::BlockQuote(_) => {}
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Paragraph => {
                    if !in_list_item && !in_table {
                        events.push(OoxmlEvent::ParagraphBreak);
                    }
                }
                TagEnd::Heading(_) => {
                    events.push(OoxmlEvent::HeadingEnd);
                }
                TagEnd::List(_) => {
                    list_depth.pop();
                }
                TagEnd::Item => {
                    in_list_item = false;
                    events.push(OoxmlEvent::ListItemEnd);
                }
                TagEnd::CodeBlock => {
                    in_code_block = false;
                    if !code_block_text.is_empty() {
                        events.push(OoxmlEvent::CodeBlock {
                            content: std::mem::take(&mut code_block_text),
                        });
                    }
                }
                TagEnd::Emphasis => pending_italic = false,
                TagEnd::Strong => pending_bold = false,
                TagEnd::Strikethrough => {}
                TagEnd::Link | TagEnd::Image => {}
                TagEnd::TableCell => {
                    table_row_cells.push(std::mem::take(&mut table_cell_text));
                }
                TagEnd::TableRow => {
                    let line = table_row_cells.join("  |  ");
                    if !line.trim().is_empty() {
                        events.push(OoxmlEvent::Text {
                            content: line,
                            bold: in_table_head,
                            italic: false,
                            code: false,
                        });
                        events.push(OoxmlEvent::ParagraphBreak);
                    }
                    table_row_cells.clear();
                }
                TagEnd::TableHead => {
                    in_table_head = false;
                }
                TagEnd::Table => {
                    in_table = false;
                    events.push(OoxmlEvent::ParagraphBreak);
                }
                TagEnd::BlockQuote(_) => {}
                _ => {}
            },
            Event::Text(text) => {
                let content = text.to_string();
                if in_code_block {
                    code_block_text.push_str(&content);
                } else if in_table {
                    table_cell_text.push_str(&content);
                } else {
                    events.push(OoxmlEvent::Text {
                        content,
                        bold: pending_bold,
                        italic: pending_italic,
                        code: false,
                    });
                    pending_bold = false;
                    pending_italic = false;
                }
            }
            Event::Code(text) => {
                if in_table {
                    table_cell_text.push_str(&text);
                } else {
                    events.push(OoxmlEvent::Text {
                        content: text.to_string(),
                        bold: false,
                        italic: false,
                        code: true,
                    });
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if in_table {
                    table_cell_text.push(' ');
                }
            }
            Event::Rule => events.push(OoxmlEvent::ThematicBreak),
            Event::Html(_) | Event::InlineHtml(_) => {}
            _ => {}
        }
    }

    // Debug: log unbalanced list items
    let mut li_count = 0i32;
    for e in &events {
        match e {
            OoxmlEvent::ListItemStart { .. } => li_count += 1,
            OoxmlEvent::ListItemEnd => li_count -= 1,
            _ => {}
        }
    }
    if li_count != 0 {
        tracing::warn!("unmatched list items: {li_count}");
    }

    events
}

// ---------------------------------------------------------------------------
// OOXML document.xml builder
// ---------------------------------------------------------------------------

fn build_document_xml(events: &[OoxmlEvent]) -> Result<String, RenderDocxError> {
    let mut w = XmlWriter::new_with_indent(Vec::new(), b' ', 2);

    // XML declaration
    let decl = BytesDecl::new("1.0", Some("UTF-8"), Some("yes"));
    w.write_event(quick_xml::events::Event::Decl(decl))
        .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;

    // <w:document> with namespaces
    let mut doc = BytesStart::new("w:document");
    doc.push_attribute(("xmlns:w", "http://schemas.openxmlformats.org/wordprocessingml/2006/main"));
    doc.push_attribute(("xmlns:r", "http://schemas.openxmlformats.org/officeDocument/2006/relationships"));
    w.write_event(quick_xml::events::Event::Start(doc))
        .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;

    // <w:body>
    w.write_event(quick_xml::events::Event::Start(BytesStart::new("w:body")))
        .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;

    let mut open_paragraph = false;

    for ev in events {
        match ev {
            OoxmlEvent::Heading { level } => {
                if open_paragraph {
                    close_tag(&mut w, "w:p")?;
                }
                start_tag(&mut w, "w:p")?;
                // <w:pPr><w:pStyle w:val="HeadingN"/></w:pPr>
                start_tag(&mut w, "w:pPr")?;
                let mut ps = BytesStart::new("w:pStyle");
                ps.push_attribute(("w:val", format!("Heading{}", level).as_str()));
                w.write_event(quick_xml::events::Event::Empty(ps))
                    .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                close_tag(&mut w, "w:pPr")?;
                open_paragraph = true;
            }
            OoxmlEvent::HeadingEnd => {
                if open_paragraph {
                    close_tag(&mut w, "w:p")?;
                    open_paragraph = false;
                }
            }
            OoxmlEvent::ParagraphBreak => {
                if open_paragraph {
                    close_tag(&mut w, "w:p")?;
                    open_paragraph = false;
                }
                // Empty paragraph for blank lines
                start_tag(&mut w, "w:p")?;
                close_tag(&mut w, "w:p")?;
            }
            OoxmlEvent::Text {
                content,
                bold,
                italic,
                code,
            } => {
                if !open_paragraph {
                    start_tag(&mut w, "w:p")?;
                    open_paragraph = true;
                }
                // <w:r>
                start_tag(&mut w, "w:r")?;

                if *bold || *italic || *code {
                    start_tag(&mut w, "w:rPr")?;
                    if *bold {
                        w.write_event(quick_xml::events::Event::Empty(BytesStart::new("w:b")))
                            .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                    }
                    if *italic {
                        w.write_event(quick_xml::events::Event::Empty(BytesStart::new("w:i")))
                            .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                    }
                    if *code {
                        let mut rf = BytesStart::new("w:rFonts");
                        rf.push_attribute(("w:ascii", "Consolas"));
                        rf.push_attribute(("w:hAnsi", "Consolas"));
                        w.write_event(quick_xml::events::Event::Empty(rf))
                            .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                        let mut sz = BytesStart::new("w:sz");
                        sz.push_attribute(("w:val", "20"));
                        w.write_event(quick_xml::events::Event::Empty(sz))
                            .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                        let mut sz2 = BytesStart::new("w:szCs");
                        sz2.push_attribute(("w:val", "20"));
                        w.write_event(quick_xml::events::Event::Empty(sz2))
                            .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                    }
                    close_tag(&mut w, "w:rPr")?;
                }

                // <w:t xml:space="preserve">text</w:t>
                let mut t = BytesStart::new("w:t");
                t.push_attribute(("xml:space", "preserve"));
                w.write_event(quick_xml::events::Event::Start(t))
                    .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                w.write_event(quick_xml::events::Event::Text(BytesText::new(content)))
                    .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                close_tag(&mut w, "w:t")?;

                close_tag(&mut w, "w:r")?;
            }
            OoxmlEvent::ListItemStart { ordered } => {
                if open_paragraph {
                    close_tag(&mut w, "w:p")?;
                }
                start_tag(&mut w, "w:p")?;
                start_tag(&mut w, "w:pPr")?;
                start_tag(&mut w, "w:numPr")?;
                let mut ilvl = BytesStart::new("w:ilvl");
                ilvl.push_attribute(("w:val", "0"));
                w.write_event(quick_xml::events::Event::Empty(ilvl))
                    .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                let mut num_id = BytesStart::new("w:numId");
                num_id.push_attribute(("w:val", if *ordered { "2" } else { "1" }));
                w.write_event(quick_xml::events::Event::Empty(num_id))
                    .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                close_tag(&mut w, "w:numPr")?;
                close_tag(&mut w, "w:pPr")?;
                open_paragraph = true;
            }
            OoxmlEvent::ListItemEnd => {
                if open_paragraph {
                    close_tag(&mut w, "w:p")?;
                    open_paragraph = false;
                }
            }
            OoxmlEvent::CodeBlock { content } => {
                if open_paragraph {
                    close_tag(&mut w, "w:p")?;
                }
                for line in content.lines() {
                    start_tag(&mut w, "w:p")?;
                    // Indent
                    start_tag(&mut w, "w:pPr")?;
                    let mut ind = BytesStart::new("w:ind");
                    ind.push_attribute(("w:leftChars", "200"));
                    w.write_event(quick_xml::events::Event::Empty(ind))
                        .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                    close_tag(&mut w, "w:pPr")?;

                    // Code run with Consolas
                    start_tag(&mut w, "w:r")?;
                    start_tag(&mut w, "w:rPr")?;
                    let mut rf = BytesStart::new("w:rFonts");
                    rf.push_attribute(("w:ascii", "Consolas"));
                    rf.push_attribute(("w:hAnsi", "Consolas"));
                    w.write_event(quick_xml::events::Event::Empty(rf))
                        .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                    let mut sz = BytesStart::new("w:sz");
                    sz.push_attribute(("w:val", "20"));
                    w.write_event(quick_xml::events::Event::Empty(sz))
                        .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                    close_tag(&mut w, "w:rPr")?;
                    let mut t = BytesStart::new("w:t");
                    t.push_attribute(("xml:space", "preserve"));
                    w.write_event(quick_xml::events::Event::Start(t))
                        .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                    w.write_event(quick_xml::events::Event::Text(BytesText::new(line)))
                        .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                    close_tag(&mut w, "w:t")?;
                    close_tag(&mut w, "w:r")?;
                    close_tag(&mut w, "w:p")?;
                }
            }
            OoxmlEvent::ThematicBreak => {
                if open_paragraph {
                    close_tag(&mut w, "w:p")?;
                }
                start_tag(&mut w, "w:p")?;
                start_tag(&mut w, "w:pPr")?;
                start_tag(&mut w, "w:pBdr")?;
                let mut bottom = BytesStart::new("w:bottom");
                bottom.push_attribute(("w:val", "single"));
                bottom.push_attribute(("w:sz", "6"));
                bottom.push_attribute(("w:space", "1"));
                bottom.push_attribute(("w:color", "auto"));
                w.write_event(quick_xml::events::Event::Empty(bottom))
                    .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))?;
                close_tag(&mut w, "w:pBdr")?;
                close_tag(&mut w, "w:pPr")?;
                close_tag(&mut w, "w:p")?;
            }
        }
    }

    // Close any remaining open paragraph
    if open_paragraph {
        close_tag(&mut w, "w:p")?;
    }

    close_tag(&mut w, "w:body")?;
    close_tag(&mut w, "w:document")?;

    let result = w.into_inner();
    String::from_utf8(result).map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))
}

// ---------------------------------------------------------------------------
// XML helpers
// ---------------------------------------------------------------------------

fn start_tag(w: &mut XmlWriter<Vec<u8>>, name: &str) -> Result<(), RenderDocxError> {
    w.write_event(quick_xml::events::Event::Start(BytesStart::new(name)))
        .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))
}

fn close_tag(w: &mut XmlWriter<Vec<u8>>, name: &str) -> Result<(), RenderDocxError> {
    w.write_event(quick_xml::events::Event::End(BytesEnd::new(name)))
        .map_err(|e| RenderDocxError::XmlGeneration(e.to_string()))
}

// ---------------------------------------------------------------------------
// Supporting XML files
// ---------------------------------------------------------------------------

fn build_content_types_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
  <Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/>
</Types>"#.to_string()
}

fn build_rels_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#.to_string()
}

fn build_doc_rels_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering" Target="numbering.xml"/>
</Relationships>"#.to_string()
}

/// Bullet (numId=1) + decimal (numId=2) — must match document.xml numPr.
fn build_numbering_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:numbering xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:abstractNum w:abstractNumId="0">
    <w:multiLevelType w:val="hybridMultilevel"/>
    <w:lvl w:ilvl="0">
      <w:start w:val="1"/>
      <w:numFmt w:val="bullet"/>
      <w:lvlText w:val="•"/>
      <w:lvlJc w:val="left"/>
      <w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr>
      <w:rPr>
        <w:rFonts w:ascii="宋体" w:hAnsi="宋体" w:eastAsia="宋体" w:hint="eastAsia"/>
      </w:rPr>
    </w:lvl>
  </w:abstractNum>
  <w:abstractNum w:abstractNumId="1">
    <w:multiLevelType w:val="hybridMultilevel"/>
    <w:lvl w:ilvl="0">
      <w:start w:val="1"/>
      <w:numFmt w:val="decimal"/>
      <w:lvlText w:val="%1."/>
      <w:lvlJc w:val="left"/>
      <w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr>
    </w:lvl>
  </w:abstractNum>
  <w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num>
  <w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>
</w:numbering>"#
    .to_string()
}

/// Lawyer-facing Chinese defaults: eastAsia 宋体 so macOS/Windows Word render CJK.
fn build_styles_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:style w:type="paragraph" w:styleId="Normal" w:default="true">
    <w:name w:val="Normal"/>
    <w:rPr>
      <w:rFonts w:ascii="Times New Roman" w:hAnsi="Times New Roman" w:eastAsia="宋体" w:cs="Times New Roman"/>
      <w:sz w:val="24"/><w:szCs w:val="24"/>
    </w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading1">
    <w:name w:val="heading 1"/>
    <w:pPr><w:spacing w:before="240" w:after="120"/><w:keepNext/></w:pPr>
    <w:rPr>
      <w:rFonts w:ascii="Times New Roman" w:hAnsi="Times New Roman" w:eastAsia="宋体" w:cs="Times New Roman"/>
      <w:b/><w:sz w:val="36"/><w:szCs w:val="36"/>
    </w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading2">
    <w:name w:val="heading 2"/>
    <w:pPr><w:spacing w:before="200" w:after="100"/><w:keepNext/></w:pPr>
    <w:rPr>
      <w:rFonts w:ascii="Times New Roman" w:hAnsi="Times New Roman" w:eastAsia="宋体" w:cs="Times New Roman"/>
      <w:b/><w:sz w:val="30"/><w:szCs w:val="30"/>
    </w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading3">
    <w:name w:val="heading 3"/>
    <w:pPr><w:spacing w:before="160" w:after="80"/><w:keepNext/></w:pPr>
    <w:rPr>
      <w:rFonts w:ascii="Times New Roman" w:hAnsi="Times New Roman" w:eastAsia="宋体" w:cs="Times New Roman"/>
      <w:b/><w:sz w:val="26"/><w:szCs w:val="26"/>
    </w:rPr>
  </w:style>
</w:styles>"#
    .to_string()
}

// ---------------------------------------------------------------------------
// Validation
// ---------------------------------------------------------------------------

fn validate_docx(path: &Path) -> Result<(), RenderDocxError> {
    let data = std::fs::read(path)
        .map_err(|e| RenderDocxError::ValidationFailed(format!("cannot read: {e}")))?;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(data))
        .map_err(|e| RenderDocxError::ValidationFailed(format!("bad zip: {e}")))?;

    for name in &[
        "[Content_Types].xml",
        "word/document.xml",
        "word/styles.xml",
        "word/numbering.xml",
    ] {
        if archive.by_name(name).is_err() {
            return Err(RenderDocxError::ValidationFailed(format!("missing {name}")));
        }
    }

    let mut doc_bytes = Vec::new();
    if let Ok(mut entry) = archive.by_name("word/document.xml") {
        use std::io::Read;
        entry.read_to_end(&mut doc_bytes)
            .map_err(|e| RenderDocxError::ValidationFailed(format!("read error: {e}")))?;
    }
    let doc_str = String::from_utf8_lossy(&doc_bytes);
    if !doc_str.contains("<w:body>") || !doc_str.contains("</w:body>") {
        return Err(RenderDocxError::ValidationFailed("document.xml missing w:body".into()));
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn check(md: &str) -> PathBuf {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("out.docx");
        render_to_docx(md, &p).unwrap();
        assert!(p.exists());
        assert!(fs::metadata(&p).unwrap().len() > 80);
        p
    }

    #[test]
    fn test_empty() { check(""); }

    #[test]
    fn test_paragraph() { check("Hello world"); }

    #[test]
    fn test_multi_para() { check("A\n\nB\n\nC"); }

    #[test]
    fn test_headings() { check("# H1\n\n## H2\n\n### H3"); }

    #[test]
    fn test_bold_italic() { check("**bold** and *italic*"); }

    #[test]
    fn test_inline_code() { check("Use `code` here"); }

    #[test]
    fn test_code_block() { check("```\ncode block\n```"); }

    #[test]
    fn test_bullet_list() { check("- a\n- b\n- c"); }

    #[test]
    fn test_ordered_list() { check("1. x\n2. y"); }

    #[test]
    fn test_thematic_break() { check("a\n\n---\n\nb"); }

    #[test]
    fn test_chinese() { check("# 报告\n\n中文内容。"); }

    #[test]
    fn test_mixed() {
        check("# Doc\n\n**bold**\n\n- item 1\n- item 2\n\n## Section 2\n\nNormal.");
    }

        #[test]
    fn test_roundtrip_contains_text() {
        let md = "# Hi\n\nHello world.";
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("rt.docx");
        render_to_docx(md, &p).unwrap();
        // Verify DOCX structure: document.xml contains expected text
        let data = std::fs::read(&p).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(data)).unwrap();
        let mut doc_bytes = Vec::new();
        let mut entry = archive.by_name("word/document.xml").unwrap();
        use std::io::Read;
        entry.read_to_end(&mut doc_bytes).unwrap();
        let doc_str = String::from_utf8_lossy(&doc_bytes);
        assert!(doc_str.contains("Hi"), "document.xml: {doc_str}");
        assert!(doc_str.contains("Hello world"), "document.xml: {doc_str}");
    }

    #[test]
    fn test_validate_ok() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("v.docx");
        render_to_docx("test", &p).unwrap();
        validate_docx(&p).unwrap();
    }

    #[test]
    fn test_package_has_numbering_and_cjk_style() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("n.docx");
        render_to_docx("# 报告\n\n- 要点一\n- 要点二\n\n1. 甲\n2. 乙", &p).unwrap();
        let data = fs::read(&p).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(data)).unwrap();
        assert!(archive.by_name("word/numbering.xml").is_ok());
        let mut styles = String::new();
        {
            use std::io::Read;
            archive
                .by_name("word/styles.xml")
                .unwrap()
                .read_to_string(&mut styles)
                .unwrap();
        }
        assert!(styles.contains("eastAsia"), "styles should set eastAsia font");
        assert!(styles.contains("宋体"), "styles should prefer 宋体 for CJK");
        let mut doc = String::new();
        {
            use std::io::Read;
            archive
                .by_name("word/document.xml")
                .unwrap()
                .read_to_string(&mut doc)
                .unwrap();
        }
        assert!(doc.contains("要点一"));
        assert!(doc.contains("numId"));
    }

    #[test]
    fn test_validate_fails() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("bad.docx");
        fs::write(&p, b"garbage").unwrap();
        assert!(validate_docx(&p).is_err());
    }
}
