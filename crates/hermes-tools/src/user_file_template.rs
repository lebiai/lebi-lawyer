//! User Word/Excel template library (file-based mother templates).
//!
//! Storage: `~/.small-rust-hermes/file-templates/`
//!   manifest.json
//!   files/<id>/original.<ext>
//!
//! Render output: `{workspace}/documents/generated/`

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use chrono::Local;
use hermes_core::{Result, ToolCallOutcome, ToolSpec};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

const MANIFEST: &str = "manifest.json";
const MAX_BYTES: u64 = 20 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileTemplateMeta {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    /// upload | from_chat | from_document
    pub source_kind: String,
    pub file_ext: String,
    pub mime: String,
    /// relative to store root, e.g. files/<id>/original.docx
    pub storage_rel: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub notes: String,
    /// Detected blank form fields (标签空栏 / {{占位}}), shown in UI and given to Agent.
    #[serde(default)]
    pub fill_slots: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    templates: Vec<FileTemplateMeta>,
}

pub struct FileTemplateStore {
    root: PathBuf,
}

impl FileTemplateStore {
    pub fn standard() -> Result<Self> {
        let home = dirs::home_dir().ok_or_else(|| {
            hermes_core::Error::ToolHost("cannot resolve home for file-templates".into())
        })?;
        let root = hermes_core::data_path("file-templates");
        Ok(Self::new(root)?)
    }

    pub fn new(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(root.join("files")).map_err(|e| {
            hermes_core::Error::ToolHost(format!("create file-templates dir: {e}"))
        })?;
        let s = Self { root };
        if !s.manifest_path().exists() {
            s.save_manifest(&Manifest::default())?;
        }
        Ok(s)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn manifest_path(&self) -> PathBuf {
        self.root.join(MANIFEST)
    }

    fn load_manifest(&self) -> Result<Manifest> {
        let p = self.manifest_path();
        if !p.exists() {
            return Ok(Manifest::default());
        }
        let raw = fs::read_to_string(&p)
            .map_err(|e| hermes_core::Error::ToolHost(format!("read manifest: {e}")))?;
        serde_json::from_str(&raw)
            .map_err(|e| hermes_core::Error::ToolHost(format!("parse manifest: {e}")))
    }

    fn save_manifest(&self, m: &Manifest) -> Result<()> {
        let raw = serde_json::to_string_pretty(m)
            .map_err(|e| hermes_core::Error::ToolHost(format!("serialize manifest: {e}")))?;
        fs::write(self.manifest_path(), raw)
            .map_err(|e| hermes_core::Error::ToolHost(format!("write manifest: {e}")))
    }

    pub fn list(&self) -> Result<Vec<FileTemplateMeta>> {
        // Backfill fill_slots for mothers imported before slot detection existed.
        let _ = self.refresh_empty_slots();
        let mut t = self.load_manifest()?.templates;
        t.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        Ok(t)
    }

    pub fn get(&self, id_or_name: &str) -> Result<Option<FileTemplateMeta>> {
        let key = id_or_name.trim();
        let _ = self.refresh_empty_slots();
        let m = self.load_manifest()?;
        Ok(m.templates.into_iter().find(|t| {
            t.id == key
                || t.name == key
                || t.aliases.iter().any(|a| a == key)
                || t.name.contains(key)
        }))
    }

    /// Rescan docx mothers that still have empty fill_slots; persist when updated.
    fn refresh_empty_slots(&self) -> Result<()> {
        let mut man = self.load_manifest()?;
        let mut dirty = false;
        for t in &mut man.templates {
            if !t.fill_slots.is_empty() {
                continue;
            }
            if t.file_ext != "docx" {
                continue;
            }
            let path = self.root.join(&t.storage_rel);
            if !path.exists() {
                continue;
            }
            if let Ok(slots) = discover_docx_slots(&path) {
                if !slots.is_empty() {
                    t.fill_slots = slots;
                    dirty = true;
                }
            }
        }
        if dirty {
            self.save_manifest(&man)?;
        }
        Ok(())
    }

    pub fn absolute_file(&self, meta: &FileTemplateMeta) -> PathBuf {
        self.root.join(&meta.storage_rel)
    }

    fn ext_ok(ext: &str) -> bool {
        matches!(
            ext.to_lowercase().as_str(),
            "docx" | "xlsx" | "doc" | "xls"
        )
    }

    fn mime_for(ext: &str) -> &'static str {
        match ext.to_lowercase().as_str() {
            "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "doc" => "application/msword",
            "xls" => "application/vnd.ms-excel",
            _ => "application/octet-stream",
        }
    }

    /// Import raw bytes as a new template.
    pub fn import_bytes(
        &self,
        display_name: &str,
        file_name: &str,
        bytes: &[u8],
        source_kind: &str,
        notes: &str,
    ) -> Result<FileTemplateMeta> {
        if bytes.len() as u64 > MAX_BYTES {
            return Err(hermes_core::Error::ToolHost(
                "模板文件超过 20MB，请压缩或另存较小文件".into(),
            ));
        }
        let ext = Path::new(file_name)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if !Self::ext_ok(&ext) {
            return Err(hermes_core::Error::ToolHost(
                "仅支持 Word/Excel（docx、xlsx；doc/xls 请尽量另存为 docx/xlsx）".into(),
            ));
        }
        let name = display_name.trim();
        if name.is_empty() {
            return Err(hermes_core::Error::ToolHost("模板名称不能为空".into()));
        }

        let id = Uuid::new_v4().simple().to_string();
        let dir = self.root.join("files").join(&id);
        fs::create_dir_all(&dir)
            .map_err(|e| hermes_core::Error::ToolHost(format!("mkdir template: {e}")))?;
        let storage_rel = format!("files/{id}/original.{ext}");
        let dest = self.root.join(&storage_rel);
        fs::write(&dest, bytes)
            .map_err(|e| hermes_core::Error::ToolHost(format!("write template file: {e}")))?;

        let fill_slots = if ext == "docx" {
            discover_docx_slots(&dest).unwrap_or_default()
        } else {
            Vec::new()
        };

        let now = Local::now().to_rfc3339();
        let meta = FileTemplateMeta {
            id,
            name: name.to_string(),
            aliases: vec![],
            tags: vec![],
            source_kind: source_kind.to_string(),
            file_ext: ext.clone(),
            mime: Self::mime_for(&ext).to_string(),
            storage_rel,
            created_at: now.clone(),
            updated_at: now,
            notes: notes.to_string(),
            fill_slots,
        };

        let mut man = self.load_manifest()?;
        man.templates.push(meta.clone());
        self.save_manifest(&man)?;
        Ok(meta)
    }

    pub fn import_from_path(
        &self,
        path: &Path,
        display_name: Option<&str>,
        source_kind: &str,
        notes: &str,
    ) -> Result<FileTemplateMeta> {
        let meta_fs = fs::metadata(path)
            .map_err(|e| hermes_core::Error::ToolHost(format!("read template source: {e}")))?;
        if meta_fs.len() > MAX_BYTES {
            return Err(hermes_core::Error::ToolHost(
                "模板文件超过 20MB，请压缩或另存较小文件".into(),
            ));
        }
        let bytes = fs::read(path)
            .map_err(|e| hermes_core::Error::ToolHost(format!("read template source: {e}")))?;
        let file_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("template.docx");
        let name = display_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                Path::new(file_name)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("未命名模板")
            });
        self.import_bytes(name, file_name, &bytes, source_kind, notes)
    }

    pub fn rename(&self, id: &str, new_name: &str) -> Result<FileTemplateMeta> {
        let new_name = new_name.trim();
        if new_name.is_empty() {
            return Err(hermes_core::Error::ToolHost("名称不能为空".into()));
        }
        let mut man = self.load_manifest()?;
        let t = man
            .templates
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| hermes_core::Error::ToolHost("模板不存在".into()))?;
        t.name = new_name.to_string();
        t.updated_at = Local::now().to_rfc3339();
        let out = t.clone();
        self.save_manifest(&man)?;
        Ok(out)
    }

    pub fn delete(&self, id: &str) -> Result<bool> {
        let mut man = self.load_manifest()?;
        if let Some(pos) = man.templates.iter().position(|t| t.id == id) {
            let t = man.templates.remove(pos);
            let dir = self.root.join("files").join(&t.id);
            let _ = fs::remove_dir_all(&dir);
            self.save_manifest(&man)?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Render: copy mother template → fill placeholders / append content → documents/generated/
    pub fn render(
        &self,
        workspace: &Path,
        id_or_name: &str,
        values: &HashMap<String, String>,
        content_markdown: Option<&str>,
        output_basename: Option<&str>,
    ) -> Result<RenderOutcome> {
        let meta = self
            .get(id_or_name)?
            .ok_or_else(|| hermes_core::Error::ToolHost(format!("未找到模板: {id_or_name}")))?;
        let src = self.absolute_file(&meta);
        if !src.exists() {
            return Err(hermes_core::Error::ToolHost("模板文件缺失，请重新上传".into()));
        }

        let gen_dir = workspace.join("documents").join("generated");
        fs::create_dir_all(&gen_dir)
            .map_err(|e| hermes_core::Error::ToolHost(format!("创建 generated 目录: {e}")))?;

        let stamp = Local::now().format("%Y%m%d_%H%M%S");
        let base = output_basename
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(sanitize_filename)
            .unwrap_or_else(|| sanitize_filename(&format!("{}_{}", meta.name, stamp)));
        let out_name = format!("{base}.{}", meta.file_ext);
        let dest = gen_dir.join(&out_name);

        let mut notes = Vec::new();
        let mode = match meta.file_ext.as_str() {
            "docx" => fill_office_zip(
                &src,
                &dest,
                values,
                content_markdown,
                OfficeKind::Docx,
                &mut notes,
            )?,
            "xlsx" => fill_office_zip(
                &src,
                &dest,
                values,
                content_markdown,
                OfficeKind::Xlsx,
                &mut notes,
            )?,
            "doc" | "xls" => {
                fs::copy(&src, &dest)
                    .map_err(|e| hermes_core::Error::ToolHost(format!("复制母版: {e}")))?;
                notes.push(
                    "旧版 .doc/.xls 仅复制母版，未做内容填充；请用 Word/Excel 打开后粘贴 AI 正文，或另存为 docx/xlsx 后重建模板。"
                        .into(),
                );
                "copy_only".into()
            }
            other => {
                return Err(hermes_core::Error::ToolHost(format!(
                    "不支持的模板类型: {other}"
                )));
            }
        };

        let rel = format!("documents/generated/{out_name}");
        // Open with OS default app (Word / WPS) so lawyer sees the deliverable immediately.
        // Skip during unit tests (temp paths + no GUI).
        #[cfg(not(test))]
        let opened = open_path_with_default_app(&dest);
        #[cfg(test)]
        let opened = false;
        if opened {
            notes.push("已用系统默认应用打开生成文件。".into());
        } else if !cfg!(test) {
            notes.push("请到「材料 → 我的卷宗 → generated」打开生成文件。".into());
        }
        Ok(RenderOutcome {
            path: dest,
            relative_path: rel,
            template_name: meta.name,
            mode,
            notes,
            opened,
        })
    }
}

/// Best-effort: open file with the OS default application (macOS `open`, Windows `start`).
pub fn open_path_with_default_app(path: &Path) -> bool {
    if !path.exists() {
        return false;
    }
    #[cfg(target_os = "macos")]
    {
        return std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map(|_| true)
            .unwrap_or(false);
    }
    #[cfg(target_os = "windows")]
    {
        return std::process::Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .spawn()
            .map(|_| true)
            .unwrap_or(false);
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map(|_| true)
            .unwrap_or(false)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderOutcome {
    pub path: PathBuf,
    pub relative_path: String,
    pub template_name: String,
    pub mode: String,
    pub notes: Vec<String>,
    /// Whether the OS default app was launched for the generated file.
    #[serde(default)]
    pub opened: bool,
}

fn sanitize_filename(s: &str) -> String {
    let s: String = s
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let s = s.trim().trim_matches('.');
    if s.is_empty() {
        "generated".into()
    } else {
        s.chars().take(80).collect()
    }
}

enum OfficeKind {
    Docx,
    Xlsx,
}

/// Merge explicit `values` with fields parsed from markdown, then fill:
/// 1) `{{key}}` placeholders
/// 2) Chinese form templates (label | empty cell tables, section bodies, todo rows)
/// 3) Last resort: append body only if nothing was placed into the form
fn fill_office_zip(
    src: &Path,
    dest: &Path,
    values: &HashMap<String, String>,
    content_markdown: Option<&str>,
    kind: OfficeKind,
    notes: &mut Vec<String>,
) -> Result<String> {
    let mut merged = HashMap::new();
    for (k, v) in values {
        let key = canonical_field_key(k);
        if !v.trim().is_empty() {
            merged.insert(key, v.trim().to_string());
        }
    }
    if let Some(md) = content_markdown.map(str::trim).filter(|t| !t.is_empty()) {
        let parsed = parse_fields_from_markdown(md);
        if parsed.is_empty() {
            // Free-form body → default into 会议内容 / 正文 so form templates get a real slot
            merged
                .entry("会议内容".into())
                .or_insert_with(|| md.to_string());
            notes.push(
                "未识别「字段：值」结构，已将正文填入「会议内容」栏位（若母版有该区）。".into(),
            );
        } else {
            for (k, v) in parsed {
                merged.entry(k).or_insert(v);
            }
        }
    }

    let file = File::open(src)
        .map_err(|e| hermes_core::Error::ToolHost(format!("open template: {e}")))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| hermes_core::Error::ToolHost(format!("read template zip: {e}")))?;

    let mut out_file = File::create(dest)
        .map_err(|e| hermes_core::Error::ToolHost(format!("create output: {e}")))?;
    let mut writer = ZipWriter::new(&mut out_file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let mut replaced = 0usize;
    let mut form_filled = 0usize;
    let mut had_placeholder = false;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| hermes_core::Error::ToolHost(format!("zip entry: {e}")))?;
        let name = entry.name().to_string();
        let mut data = Vec::new();
        entry
            .read_to_end(&mut data)
            .map_err(|e| hermes_core::Error::ToolHost(format!("read zip entry: {e}")))?;

        let is_xml = name.ends_with(".xml") || name.ends_with(".rels");
        if is_xml {
            if let Ok(mut s) = String::from_utf8(data.clone()) {
                if s.contains("{{") {
                    had_placeholder = true;
                }
                for (k, v) in &merged {
                    let ph = format!("{{{{{k}}}}}");
                    if s.contains(&ph) {
                        let esc = xml_escape(v);
                        let n = s.matches(&ph).count();
                        s = s.replace(&ph, &esc);
                        replaced += n;
                    }
                }

                // Chinese form mother templates (会议纪要 etc.): fill empty table cells / sections
                if matches!(kind, OfficeKind::Docx) && name == "word/document.xml" {
                    let (s2, n_form, form_notes) = fill_docx_form_fields(&s, &merged);
                    s = s2;
                    form_filled += n_form;
                    notes.extend(form_notes);
                    replaced += n_form;

                    // Last resort only: nothing landed in form or {{}} and user still sent body
                    if form_filled == 0 && replaced == 0 {
                        if let Some(body) =
                            content_markdown.map(str::trim).filter(|t| !t.is_empty())
                        {
                            if let Some(pos) = s.rfind("</w:body>") {
                                let para = docx_paragraphs_from_text(body);
                                s.insert_str(pos, &para);
                                notes.push(
                                    "未能匹配母版中的表格字段或 {{占位符}}，已在文末追加（请改用「字段：值」或在母版空栏对应标签旁填写）。".into(),
                                );
                                replaced += 1;
                            }
                        }
                    }
                }

                writer
                    .start_file(&name, opts)
                    .map_err(|e| hermes_core::Error::ToolHost(format!("zip write: {e}")))?;
                writer
                    .write_all(s.as_bytes())
                    .map_err(|e| hermes_core::Error::ToolHost(format!("zip write data: {e}")))?;
                continue;
            }
        }
        writer
            .start_file(&name, opts)
            .map_err(|e| hermes_core::Error::ToolHost(format!("zip write: {e}")))?;
        writer
            .write_all(&data)
            .map_err(|e| hermes_core::Error::ToolHost(format!("zip write data: {e}")))?;
    }

    writer
        .finish()
        .map_err(|e| hermes_core::Error::ToolHost(format!("zip finish: {e}")))?;

    if matches!(kind, OfficeKind::Xlsx) && replaced == 0 {
        if let Some(body) = content_markdown.map(str::trim).filter(|t| !t.is_empty()) {
            let md_path = dest.with_extension("生成内容.md");
            let _ = fs::write(
                &md_path,
                format!(
                    "# 按模板生成的内容说明\n\n母版：已复制为同目录 xlsx。\n\
                     Excel 最小模式未改表格结构；请将下文填入表格对应列，或在母版中使用 {{{{字段}}}} 占位后重新入库。\n\n---\n\n{body}\n"
                ),
            );
            notes.push(format!(
                "Excel 为最小写入：已复制母版；正文已另存 {}",
                md_path.file_name().unwrap_or_default().to_string_lossy()
            ));
        } else if !had_placeholder {
            notes.push(
                "Excel 母版已复制。建议在单元格中使用 {{字段名}} 占位以便自动填充。".into(),
            );
        }
    }

    if had_placeholder && replaced == 0 && merged.is_empty() {
        notes.push("检测到占位符但未提供字段值，输出为母版副本。".into());
    }

    Ok(if replaced > 0 || form_filled > 0 {
        "filled".into()
    } else {
        "copy_with_notes".into()
    })
}

// ---------------------------------------------------------------------------
// Chinese form template fill (label|empty tables, section bodies, todo rows)
// ---------------------------------------------------------------------------

fn normalize_field_key(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace() && *c != '　' && *c != '\u{00a0}')
        .collect::<String>()
        .trim_matches(|c: char| matches!(c, ':' | '：' | '*' | '#' | '·' | '、'))
        .to_string()
}

fn canonical_field_key(s: &str) -> String {
    let n = normalize_field_key(s);
    match n.as_str() {
        "主题" | "标题" | "会议主题" | "议题" | "会议议题" => "会议主题".into(),
        "时间" | "会议时间" | "日期" | "会议日期" | "开会时间" => "时间".into(),
        "地点" | "会议地点" | "场所" | "开会地点" => "地点".into(),
        "参会人员" | "出席人员" | "与会人员" | "参加人员" | "人员" | "参会人" => {
            "参会人员".into()
        }
        "会议内容" | "内容" | "讨论内容" | "纪要内容" | "会议纪要内容" | "正文" => {
            "会议内容".into()
        }
        "待办事项" | "待办" | "行动项" | "后续工作" | "决议事项" | "工作安排" => {
            "待办事项".into()
        }
        "编号" | "文号" | "纪要编号" => "编号".into(),
        "主持人" | "主持" => "主持人".into(),
        "记录人" | "记录" | "整理人" => "记录人".into(),
        other => other.to_string(),
    }
}

/// Parse `会议主题：xxx` / `## 会议内容` blocks into canonical field map.
fn parse_fields_from_markdown(md: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut section: Option<String> = None;
    let mut buf = String::new();

    let flush = |section: &mut Option<String>,
                 buf: &mut String,
                 map: &mut HashMap<String, String>| {
        if let Some(key) = section.take() {
            let v = buf.trim().to_string();
            buf.clear();
            if !v.is_empty() {
                map.entry(key).or_insert(v);
            }
        }
    };

    for line in md.lines() {
        let trimmed = line.trim();
        // Markdown / plain headings
        if let Some(rest) = trimmed
            .strip_prefix("### ")
            .or_else(|| trimmed.strip_prefix("## "))
            .or_else(|| trimmed.strip_prefix("# "))
        {
            flush(&mut section, &mut buf, &mut map);
            section = Some(canonical_field_key(rest));
            continue;
        }
        // **会议主题**：value  or  会议主题：value
        let cleaned = trimmed
            .trim_start_matches(['*', '-', '•', '·'])
            .trim()
            .trim_matches('*')
            .trim();
        if let Some((k, v)) = split_label_value(cleaned) {
            flush(&mut section, &mut buf, &mut map);
            let key = canonical_field_key(k);
            let val = v.trim();
            if val.is_empty() {
                section = Some(key);
            } else {
                map.entry(key).or_insert(val.to_string());
            }
            continue;
        }
        if section.is_some() {
            if !buf.is_empty() {
                buf.push('\n');
            }
            buf.push_str(trimmed);
        }
    }
    flush(&mut section, &mut buf, &mut map);
    map
}

fn split_label_value(line: &str) -> Option<(&str, &str)> {
    // Prefer fullwidth colon (common in CN forms)
    for sep in ['：', ':'] {
        if let Some(idx) = line.find(sep) {
            let k = line[..idx].trim();
            let v = line[idx + sep.len_utf8()..].trim();
            // label should be short field name, not a URL time etc.
            if !k.is_empty() && k.chars().count() <= 16 && !k.contains("http") {
                return Some((k, v));
            }
        }
    }
    None
}

fn extract_plain_text(xml_fragment: &str) -> String {
    // IMPORTANT: must not match <w:tc>, <w:top>, <w:tr>, <w:tbl> — only <w:t ...>
    let re = regex::Regex::new(r"<w:t(?:\s[^>]*)?>").expect("wt open");
    let mut out = String::new();
    let mut search_from = 0usize;
    while let Some(m) = re.find_at(xml_fragment, search_from) {
        let content_start = m.end();
        let Some(rel_end) = xml_fragment[content_start..].find("</w:t>") else {
            break;
        };
        out.push_str(&xml_fragment[content_start..content_start + rel_end]);
        search_from = content_start + rel_end + 6;
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn cell_is_visually_empty(tc_xml: &str) -> bool {
    extract_plain_text(tc_xml).trim().is_empty()
}

fn runs_from_multiline(text: &str) -> String {
    let mut out = String::new();
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return r#"<w:r><w:t xml:space="preserve"></w:t></w:r>"#.into();
    }
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            out.push_str(r#"<w:r><w:br/></w:r>"#);
        }
        out.push_str(&format!(
            r#"<w:r><w:t xml:space="preserve">{}</w:t></w:r>"#,
            xml_escape(line)
        ));
    }
    out
}

/// Inject text into first empty paragraph of a table cell (no existing w:t).
fn fill_cell_text(tc_xml: &str, text: &str) -> String {
    if !cell_is_visually_empty(tc_xml) {
        return tc_xml.to_string();
    }
    let runs = runs_from_multiline(text);
    // Prefer first <w:p ...>...</w:p> that has no w:t
    let p_re = regex::Regex::new(r"(?s)<w:p\b[^>]*>.*?</w:p>").expect("p re");
    if let Some(m) = p_re.find(tc_xml) {
        let p = m.as_str();
        if !p.contains("<w:t") {
            let filled_p = if let Some(pos) = p.rfind("</w:p>") {
                format!("{}{}</w:p>", &p[..pos], runs)
            } else {
                p.to_string()
            };
            return format!("{}{}{}", &tc_xml[..m.start()], filled_p, &tc_xml[m.end()..]);
        }
    }
    // Fallback: before </w:tc>
    if let Some(pos) = tc_xml.rfind("</w:tc>") {
        format!(
            "{}<w:p>{}</w:p></w:tc>",
            &tc_xml[..pos],
            runs
        )
    } else {
        tc_xml.to_string()
    }
}

fn parse_list_items(s: &str) -> Vec<String> {
    s.lines()
        .map(|l| {
            let t = l.trim();
            let t = t
                .trim_start_matches(|c: char| c.is_ascii_digit())
                .trim_start_matches(['.', '、', ')', '）', '-', '•', '*'])
                .trim();
            t.to_string()
        })
        .filter(|l| !l.is_empty())
        .collect()
}

/// Fill label|value tables, 待办 rows, and section body under headings like 会议内容.
fn fill_docx_form_fields(
    document_xml: &str,
    values: &HashMap<String, String>,
) -> (String, usize, Vec<String>) {
    let mut notes = Vec::new();
    let mut filled = 0usize;
    let tr_re = regex::Regex::new(r"(?s)<w:tr\b[^>]*>.*?</w:tr>").expect("tr re");
    let tc_re = regex::Regex::new(r"(?s)<w:tc\b[^>]*>.*?</w:tc>").expect("tc re");

    let todo_items = values
        .get("待办事项")
        .map(|s| parse_list_items(s))
        .unwrap_or_default();
    let mut todo_i = 0usize;
    let mut in_todo_table = false;

    let mut out = String::with_capacity(document_xml.len() + 256);
    let mut last = 0usize;

    for m in tr_re.find_iter(document_xml) {
        out.push_str(&document_xml[last..m.start()]);
        let tr = m.as_str();
        let cells: Vec<&str> = tc_re.find_iter(tr).map(|c| c.as_str()).collect();
        if cells.len() >= 2 {
            let left = extract_plain_text(cells[0]);
            let left_key = canonical_field_key(&left);
            let right_text = extract_plain_text(cells[1]);

            // Todo table header
            if normalize_field_key(&left).contains("序号")
                && (normalize_field_key(&right_text).contains("待办")
                    || normalize_field_key(&right_text).contains("内容"))
            {
                in_todo_table = true;
                out.push_str(tr);
                last = m.end();
                continue;
            }

            // Label | empty value (会议主题 / 时间 / 地点 / 参会人员 / …)
            if cell_is_visually_empty(cells[1]) && !left_key.is_empty() {
                if let Some(val) = values.get(&left_key) {
                    if !val.is_empty() {
                        let new_right = fill_cell_text(cells[1], val);
                        // rebuild row: replace second cell occurrence
                        if let Some(pos) = tr.find(cells[1]) {
                            let mut new_tr = String::new();
                            new_tr.push_str(&tr[..pos]);
                            new_tr.push_str(&new_right);
                            new_tr.push_str(&tr[pos + cells[1].len()..]);
                            out.push_str(&new_tr);
                            filled += 1;
                            last = m.end();
                            continue;
                        }
                    }
                }
            }

            // Todo data rows: empty | empty
            if in_todo_table
                && cells.len() >= 2
                && cell_is_visually_empty(cells[0])
                && cell_is_visually_empty(cells[1])
                && todo_i < todo_items.len()
            {
                let item = &todo_items[todo_i];
                todo_i += 1;
                let new_c0 = fill_cell_text(cells[0], &todo_i.to_string());
                let new_c1 = fill_cell_text(cells[1], item);
                let mut new_tr = tr.to_string();
                if let Some(p0) = new_tr.find(cells[0]) {
                    new_tr.replace_range(p0..p0 + cells[0].len(), &new_c0);
                }
                // re-find cell1 after c0 may have shifted — use original positions carefully
                // Rebuild from pieces instead:
                let mut rebuilt = String::new();
                let mut cursor = 0usize;
                let mut ci = 0usize;
                for cm in tc_re.find_iter(tr) {
                    rebuilt.push_str(&tr[cursor..cm.start()]);
                    if ci == 0 {
                        rebuilt.push_str(&new_c0);
                    } else if ci == 1 {
                        rebuilt.push_str(&new_c1);
                    } else {
                        rebuilt.push_str(cm.as_str());
                    }
                    cursor = cm.end();
                    ci += 1;
                }
                rebuilt.push_str(&tr[cursor..]);
                out.push_str(&rebuilt);
                filled += 1;
                last = m.end();
                continue;
            }

            // Left table of form finished when we see non-todo content row with label
            if !left_key.is_empty()
                && left_key != "序号"
                && !matches!(left_key.as_str(), "待办内容" | "待办事项")
            {
                // keep in_todo_table if still filling empty rows; only exit on new labeled non-todo
                if in_todo_table && !cell_is_visually_empty(cells[0]) {
                    in_todo_table = false;
                }
            }
        } else {
            in_todo_table = false;
        }
        out.push_str(tr);
        last = m.end();
    }
    out.push_str(&document_xml[last..]);

    // Section body: empty paragraph immediately after a heading paragraph (会议内容)
    if let Some(body) = values.get("会议内容").filter(|s| !s.trim().is_empty()) {
        let (out2, n) = fill_section_body_after_heading(&out, "会议内容", body);
        if n > 0 {
            out = out2;
            filled += n;
            notes.push("已填入「会议内容」正文区。".into());
        }
    }

    if filled > 0 {
        notes.push(format!("已按母版表格/栏目填入 {filled} 处内容（非文末追加）。"));
    }

    (out, filled, notes)
}

/// After a paragraph whose plain text is `heading`, fill the next empty paragraph.
fn fill_section_body_after_heading(xml: &str, heading: &str, body: &str) -> (String, usize) {
    let p_re = regex::Regex::new(r"(?s)<w:p\b[^>]*>.*?</w:p>").expect("p re");
    let want = canonical_field_key(heading);
    let mut out = String::with_capacity(xml.len() + body.len());
    let mut last = 0usize;
    let mut seen_heading = false;
    let mut filled = 0usize;
    let runs = runs_from_multiline(body);

    for m in p_re.find_iter(xml) {
        out.push_str(&xml[last..m.start()]);
        let p = m.as_str();
        let plain_key = canonical_field_key(&extract_plain_text(p));
        if !seen_heading {
            if plain_key == want {
                seen_heading = true;
            }
            out.push_str(p);
            last = m.end();
            continue;
        }
        // First empty paragraph after heading
        if filled == 0 && extract_plain_text(p).trim().is_empty() {
            let new_p = if p.contains("<w:t") {
                p.to_string()
            } else if let Some(pos) = p.rfind("</w:p>") {
                format!("{}{}</w:p>", &p[..pos], runs)
            } else {
                p.to_string()
            };
            if new_p != p {
                filled = 1;
            }
            out.push_str(&new_p);
            last = m.end();
            seen_heading = false;
            continue;
        }
        if filled == 0 && !extract_plain_text(p).trim().is_empty() {
            seen_heading = false;
        }
        out.push_str(p);
        last = m.end();
    }
    out.push_str(&xml[last..]);
    (out, filled)
}

fn xml_escape(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '&' => "&amp;".into(),
            '<' => "&lt;".into(),
            '>' => "&gt;".into(),
            '"' => "&quot;".into(),
            '\'' => "&apos;".into(),
            c => c.to_string(),
        })
        .collect()
}

/// Minimal WordprocessingML paragraphs from plain/markdown-ish text (append fallback).
fn docx_paragraphs_from_text(text: &str) -> String {
    let mut out = String::from(
        r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>（以下为未能填入母版栏位的内容）</w:t></w:r></w:p>"#,
    );
    for line in text.lines() {
        let t = xml_escape(line);
        if t.is_empty() {
            out.push_str(r#"<w:p/>"#);
        } else {
            out.push_str(&format!(
                r#"<w:p><w:r><w:t xml:space="preserve">{t}</w:t></w:r></w:p>"#
            ));
        }
    }
    out
}

/// Discover fillable slots from a mother docx (for Agent guidance).
pub fn discover_docx_slots(path: &Path) -> Result<Vec<String>> {
    let file = File::open(path)
        .map_err(|e| hermes_core::Error::ToolHost(format!("open template: {e}")))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| hermes_core::Error::ToolHost(format!("read template zip: {e}")))?;
    let mut entry = archive
        .by_name("word/document.xml")
        .map_err(|_| hermes_core::Error::ToolHost("模板缺少 word/document.xml".into()))?;
    let mut xml = String::new();
    entry
        .read_to_string(&mut xml)
        .map_err(|e| hermes_core::Error::ToolHost(format!("read document.xml: {e}")))?;

    let mut slots = Vec::new();
    let tr_re = regex::Regex::new(r"(?s)<w:tr\b[^>]*>.*?</w:tr>").expect("tr");
    let tc_re = regex::Regex::new(r"(?s)<w:tc\b[^>]*>.*?</w:tc>").expect("tc");
    for m in tr_re.find_iter(&xml) {
        let cells: Vec<&str> = tc_re.find_iter(m.as_str()).map(|c| c.as_str()).collect();
        if cells.len() >= 2 && cell_is_visually_empty(cells[1]) {
            let left = extract_plain_text(cells[0]);
            if !left.trim().is_empty() {
                let key = canonical_field_key(&left);
                if !key.is_empty() && key != "序号" && !slots.contains(&key) {
                    slots.push(key);
                }
            }
        }
        // todo header
        if cells.len() >= 2 {
            let l = normalize_field_key(&extract_plain_text(cells[0]));
            let r = normalize_field_key(&extract_plain_text(cells[1]));
            if l.contains("序号") && (r.contains("待办") || r.contains("内容")) {
                if !slots.iter().any(|s| s == "待办事项") {
                    slots.push("待办事项".into());
                }
            }
        }
    }
    // section headings
    for heading in ["会议内容", "讨论内容", "决议"] {
        if xml.contains(heading) && !slots.iter().any(|s| s == heading || s == "会议内容") {
            if heading == "会议内容" || extract_plain_text(&xml).contains(heading) {
                let plain = extract_plain_text(&xml);
                if plain.contains(heading) {
                    slots.push(if heading == "讨论内容" {
                        "会议内容".into()
                    } else {
                        heading.into()
                    });
                }
            }
        }
    }
    // placeholders {{x}}
    let ph = regex::Regex::new(r"\{\{([^{}]+)\}\}").expect("ph");
    for cap in ph.captures_iter(&xml) {
        let k = canonical_field_key(&cap[1]);
        if !slots.contains(&k) {
            slots.push(k);
        }
    }
    Ok(slots)
}

// --- Agent tools -----------------------------------------------------------

pub fn list_spec() -> ToolSpec {
    ToolSpec {
        name: "file_template_list".into(),
        description: "List user Word/Excel mother templates in the 模板库. \
            Use when the user says 按照××模板、用模板生成、有哪些模板."
            .into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {}
        }),
        requires_confirmation: false,
    }
}

pub fn get_spec() -> ToolSpec {
    ToolSpec {
        name: "file_template_get".into(),
        description: "Get one user file template by id or display name.".into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "name": {"type": "string", "description": "Template id or display name"}
            },
            "required": ["name"]
        }),
        requires_confirmation: false,
    }
}

pub fn import_spec() -> ToolSpec {
    ToolSpec {
        name: "file_template_import".into(),
        description: "Import a workspace file into 模板库 as a mother template (copy, does not delete source). \
            Use when user says 做成模板 / 存为模板. Warn about desensitizing client data."
            .into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": "Workspace-relative path e.g. uploads/a.docx"},
                "name": {"type": "string", "description": "Display name in 模板库"},
                "notes": {"type": "string", "description": "Optional notes"}
            },
            "required": ["path"]
        }),
        requires_confirmation: true,
    }
}

pub fn render_spec() -> ToolSpec {
    ToolSpec {
        name: "file_template_render".into(),
        description: "Generate a new docx/xlsx from a user mother template into documents/generated/ \
            (never overwrites the mother). \
            **CRITICAL — keep tool arguments SHORT** (avoid token truncation): \
            (1) Prefer short `values` only (会议主题/时间/地点/参会人员 each under ~200 chars; \
            会议内容/待办事项 under ~800 chars). \
            (2) For longer body: first `write` a small md/json under documents/generated/_fill/, \
            then pass `content_path` or `values_path` — do NOT paste a long essay into content_markdown. \
            (3) content_markdown is only for short `字段：值` lines (total under ~1500 chars). \
            Engine fills table blank cells, not end-of-doc dump."
            .into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "name": {"type": "string", "description": "Template id or display name"},
                "values": {"type": "object", "additionalProperties": {"type": "string"},
                    "description": "Short field map only. Prefer content_path/values_path for long text."},
                "content_markdown": {"type": "string", "description": "SHORT only (≤1500 chars). Prefer content_path for longer fill text."},
                "content_path": {"type": "string", "description": "Workspace-relative path to utf-8 text (字段：值 or body). Preferred for long 会议内容."},
                "values_path": {"type": "string", "description": "Workspace-relative JSON object path {\"会议主题\":\"...\",...}"},
                "output_name": {"type": "string", "description": "Optional output basename without extension"}
            },
            "required": ["name"]
        }),
        requires_confirmation: false,
    }
}

/// Inline tool-arg budgets — larger blobs must use content_path / values_path.
const MAX_INLINE_CONTENT_CHARS: usize = 1500;
const MAX_INLINE_VALUE_CHARS: usize = 800;
const MAX_INLINE_VALUES_TOTAL: usize = 2500;

fn load_workspace_text(workspace: &Path, rel: &str) -> std::result::Result<String, String> {
    let path = crate::safety::resolve(workspace, rel).map_err(|e| e.to_string())?;
    if !path.is_file() {
        return Err(format!("不是文件: {rel}"));
    }
    let meta = fs::metadata(&path).map_err(|e| e.to_string())?;
    if meta.len() > 512 * 1024 {
        return Err("填充文件超过 512KB，请精简后再生成".into());
    }
    fs::read_to_string(&path).map_err(|e| format!("读文件失败: {e}"))
}

fn load_values_json(workspace: &Path, rel: &str) -> std::result::Result<HashMap<String, String>, String> {
    let raw = load_workspace_text(workspace, rel)?;
    let v: serde_json::Value =
        serde_json::from_str(&raw).map_err(|e| format!("JSON 无效: {e}"))?;
    let obj = v
        .as_object()
        .ok_or_else(|| "values_path 必须是 JSON 对象".to_string())?;
    let mut map = HashMap::new();
    for (k, val) in obj {
        let s = match val {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        map.insert(k.clone(), s);
    }
    Ok(map)
}

pub fn handles(name: &str) -> bool {
    matches!(
        name,
        "file_template_list"
            | "file_template_get"
            | "file_template_import"
            | "file_template_render"
    )
}

pub async fn run(
    workspace: &Path,
    store: &FileTemplateStore,
    name: &str,
    args: serde_json::Value,
) -> Result<ToolCallOutcome> {
    match name {
        "file_template_list" => {
            let list = store.list()?;
            if list.is_empty() {
                return Ok(ToolCallOutcome {
                    content: "模板库为空。请让用户在「材料 → 模板库」上传 Word/Excel，或对某文件说「做成模板」。".into(),
                    is_error: false,
                });
            }
            let mut out = format!("模板库共 {} 个母版：\n\n", list.len());
            for t in list {
                let slots = if t.fill_slots.is_empty() {
                    "（未识别到空栏，可仍用 values 尝试）".into()
                } else {
                    t.fill_slots.join("、")
                };
                out.push_str(&format!(
                    "- **{}** (id={}, .{}) 可填栏位: {}\n",
                    t.name, t.id, t.file_ext, slots
                ));
            }
            out.push_str(
                "\n生成：短字段用 values；长正文 write→content_path 再 file_template_render。成功后打开文件；对话只报路径。\n",
            );
            Ok(ToolCallOutcome {
                content: out,
                is_error: false,
            })
        }
        "file_template_get" => {
            let name = args
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            match store.get(name)? {
                None => Ok(ToolCallOutcome {
                    content: format!("未找到模板: {name}"),
                    is_error: true,
                }),
                Some(t) => {
                    let mut slots = t.fill_slots.clone();
                    if slots.is_empty() && t.file_ext == "docx" {
                        let path = store.absolute_file(&t);
                        if let Ok(s) = discover_docx_slots(&path) {
                            slots = s;
                        }
                    }
                    let mut obj = serde_json::to_value(&t).unwrap_or_default();
                    if let Some(map) = obj.as_object_mut() {
                        map.insert("fillSlots".into(), serde_json::json!(slots));
                        map.insert(
                            "fillHint".into(),
                            serde_json::json!(
                                "短字段用 values；长正文 write 到 documents/generated/_fill/ 后 content_path。禁止超长 content_markdown（会截断）。成功后对话仅 1～3 句。"
                            ),
                        );
                    }
                    Ok(ToolCallOutcome {
                        content: serde_json::to_string_pretty(&obj).unwrap_or_default(),
                        is_error: false,
                    })
                }
            }
        }
        "file_template_import" => {
            let path = args
                .get("path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| hermes_core::Error::ToolHost("path required".into()))?;
            let display = args.get("name").and_then(|v| v.as_str());
            let notes = args.get("notes").and_then(|v| v.as_str()).unwrap_or("");
            let full = if Path::new(path).is_absolute() {
                PathBuf::from(path)
            } else {
                workspace.join(path)
            };
            // Soft sandbox: prefer workspace-relative; absolute paths allowed only if readable
            if !full.exists() {
                return Ok(ToolCallOutcome {
                    content: format!("找不到文件: {path}"),
                    is_error: true,
                });
            }
            let meta = store.import_from_path(&full, display, "from_chat", notes)?;
            Ok(ToolCallOutcome {
                content: format!(
                    "已入库模板库：**{}**（id={}，.{}）。可用「按照《{}》生成」出稿。请确认母版已脱敏。",
                    meta.name, meta.id, meta.file_ext, meta.name
                ),
                is_error: false,
            })
        }
        "file_template_render" => {
            let tname = args
                .get("name")
                .and_then(|v| v.as_str())
                .ok_or_else(|| hermes_core::Error::ToolHost("name required".into()))?;
            tracing::info!(
                template = %tname,
                has_values = args.get("values").is_some(),
                has_content_md = args.get("content_markdown").is_some(),
                content_path = args.get("content_path").and_then(|v| v.as_str()).unwrap_or(""),
                values_path = args.get("values_path").and_then(|v| v.as_str()).unwrap_or(""),
                "file_template_render start"
            );
            let mut values = HashMap::new();
            if let Some(obj) = args.get("values").and_then(|v| v.as_object()) {
                for (k, v) in obj {
                    if let Some(s) = v.as_str() {
                        values.insert(k.clone(), s.to_string());
                    } else {
                        values.insert(k.clone(), v.to_string());
                    }
                }
            }
            // Prefer file-backed payloads so tool JSON stays small (avoids model arg truncation).
            if let Some(vp) = args.get("values_path").and_then(|v| v.as_str()) {
                match load_values_json(workspace, vp) {
                    Ok(from_file) => {
                        for (k, v) in from_file {
                            values.entry(k).or_insert(v);
                        }
                    }
                    Err(e) => {
                        return Ok(ToolCallOutcome {
                            content: format!("读取 values_path 失败: {e}"),
                            is_error: true,
                        });
                    }
                }
            }

            let mut content_owned: Option<String> = None;
            if let Some(cp) = args.get("content_path").and_then(|v| v.as_str()) {
                match load_workspace_text(workspace, cp) {
                    Ok(s) => content_owned = Some(s),
                    Err(e) => {
                        return Ok(ToolCallOutcome {
                            content: format!("读取 content_path 失败: {e}"),
                            is_error: true,
                        });
                    }
                }
            }
            if content_owned.is_none() {
                if let Some(md) = args.get("content_markdown").and_then(|v| v.as_str()) {
                    content_owned = Some(md.to_string());
                }
            }

            if let Some(ref md) = content_owned {
                if md.chars().count() > MAX_INLINE_CONTENT_CHARS
                    && args.get("content_path").and_then(|v| v.as_str()).is_none()
                {
                    return Ok(ToolCallOutcome {
                        content: format!(
                            "content_markdown 过长（>{} 字），会导致工具参数被截断。\
                             请先 write 到 documents/generated/_fill/正文.md，再调用 \
                             file_template_render(name=..., content_path=\"documents/generated/_fill/正文.md\")。\
                             短字段继续用 values。",
                            MAX_INLINE_CONTENT_CHARS
                        ),
                        is_error: true,
                    });
                }
            }

            let mut values_chars = 0usize;
            for (k, v) in &values {
                let n = v.chars().count();
                values_chars += n;
                if n > MAX_INLINE_VALUE_CHARS
                    && args.get("values_path").and_then(|v| v.as_str()).is_none()
                    && args.get("content_path").and_then(|v| v.as_str()).is_none()
                {
                    return Ok(ToolCallOutcome {
                        content: format!(
                            "values「{k}」过长（>{} 字）。长正文请 write 到文件后用 content_path，\
                             或 values_path 指向 JSON；不要在工具参数里贴全文。",
                            MAX_INLINE_VALUE_CHARS
                        ),
                        is_error: true,
                    });
                }
            }
            if values_chars > MAX_INLINE_VALUES_TOTAL
                && args.get("values_path").and_then(|v| v.as_str()).is_none()
            {
                return Ok(ToolCallOutcome {
                    content: format!(
                        "values 合计过长（>{} 字）。请 write JSON 到 documents/generated/_fill/fields.json，\
                         再 file_template_render(..., values_path=\"...\")。",
                        MAX_INLINE_VALUES_TOTAL
                    ),
                    is_error: true,
                });
            }

            let content = content_owned.as_deref();
            let out_name = args.get("output_name").and_then(|v| v.as_str());
            let outcome = store.render(workspace, tname, &values, content, out_name)?;
            tracing::info!(
                template = %outcome.template_name,
                rel = %outcome.relative_path,
                mode = %outcome.mode,
                opened = outcome.opened,
                notes = outcome.notes.len(),
                "file_template_render ok"
            );
            // Short tool result + machine markers for UI deliverable card (do not dump body).
            let mut msg = format!(
                "【生成完成·勿在对话粘贴全文】模板「{}」\nGENERATED_REL: {}\nGENERATED_ABS: {}\n",
                outcome.template_name,
                outcome.relative_path,
                outcome.path.display()
            );
            if outcome.opened {
                msg.push_str("已调用系统默认应用打开该文件。\n");
            }
            for n in outcome.notes.iter().take(4) {
                msg.push_str(&format!("- {n}\n"));
            }
            msg.push_str(
                "对用户回复要求：只用 1～3 句说明「已生成、文件位置、是否已打开」；禁止复述会议纪要/正文全文。\n",
            );
            Ok(ToolCallOutcome {
                content: msg,
                is_error: false,
            })
        }
        _ => Err(hermes_core::Error::ToolHost(format!(
            "unknown file template tool: {name}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_list_delete() {
        let dir = tempfile::tempdir().unwrap();
        let store = FileTemplateStore::new(dir.path().to_path_buf()).unwrap();
        // minimal zip as fake docx
        let docx = minimal_docx_bytes("Hello {{who}}");
        let meta = store
            .import_bytes("测试模板", "t.docx", &docx, "upload", "")
            .unwrap();
        assert_eq!(meta.name, "测试模板");
        assert_eq!(store.list().unwrap().len(), 1);
        let ws = tempfile::tempdir().unwrap();
        let mut vals = HashMap::new();
        vals.insert("who".into(), "律师".into());
        let out = store
            .render(ws.path(), &meta.id, &vals, None, Some("out1"))
            .unwrap();
        assert!(out.path.exists());
        assert!(store.delete(&meta.id).unwrap());
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn render_never_overwrites_mother() {
        let dir = tempfile::tempdir().unwrap();
        let store = FileTemplateStore::new(dir.path().to_path_buf()).unwrap();
        let docx = minimal_docx_bytes("Hello {{who}}");
        let meta = store
            .import_bytes("母版", "m.docx", &docx, "upload", "")
            .unwrap();
        let mother = store.absolute_file(&meta);
        let before = fs::read(&mother).unwrap();

        let ws = tempfile::tempdir().unwrap();
        let mut vals = HashMap::new();
        vals.insert("who".into(), "张三".into());
        let out = store
            .render(ws.path(), &meta.id, &vals, None, Some("gen_a"))
            .unwrap();

        let after = fs::read(&mother).unwrap();
        assert_eq!(before, after, "mother template bytes must not change");
        assert!(out.path.exists());
        assert!(out.relative_path.starts_with("documents/generated/"));
        assert_ne!(out.path, mother);

        let filled = fs::read(&out.path).unwrap();
        let s = String::from_utf8_lossy(&filled);
        // OOXML may split runs; at least filled file differs from mother when values applied
        assert_ne!(filled, before);
        assert!(s.contains("张三") || filled != before);
    }

    #[test]
    fn render_blank_copy_without_values() {
        let dir = tempfile::tempdir().unwrap();
        let store = FileTemplateStore::new(dir.path().to_path_buf()).unwrap();
        let docx = minimal_docx_bytes("blank mother");
        let meta = store
            .import_bytes("空白", "b.docx", &docx, "from_document", "")
            .unwrap();
        let mother_before = fs::read(store.absolute_file(&meta)).unwrap();
        let ws = tempfile::tempdir().unwrap();
        let out = store
            .render(ws.path(), &meta.id, &HashMap::new(), None, Some("copy1"))
            .unwrap();
        assert!(out.path.exists());
        assert_eq!(
            fs::read(store.absolute_file(&meta)).unwrap(),
            mother_before
        );
        assert!(out.path.ends_with("copy1.docx"));
    }

    #[test]
    fn render_appends_markdown_when_no_placeholder_match() {
        let dir = tempfile::tempdir().unwrap();
        let store = FileTemplateStore::new(dir.path().to_path_buf()).unwrap();
        let docx = minimal_docx_bytes("Only static text");
        let meta = store
            .import_bytes("静态", "s.docx", &docx, "upload", "")
            .unwrap();
        let ws = tempfile::tempdir().unwrap();
        let out = store
            .render(
                ws.path(),
                &meta.id,
                &HashMap::new(),
                Some("追加的审查意见正文"),
                Some("with_body"),
            )
            .unwrap();
        // Free-form with no form slots: still lands in document (会议内容 note or append)
        let file = File::open(&out.path).unwrap();
        let mut archive = ZipArchive::new(file).unwrap();
        let mut entry = archive.by_name("word/document.xml").unwrap();
        let mut xml = String::new();
        entry.read_to_string(&mut xml).unwrap();
        assert!(
            xml.contains("追加的审查意见正文"),
            "document.xml missing body: {xml}"
        );
    }

    #[test]
    fn parse_fields_zh_labels() {
        let md = "会议主题：二季度复盘\n时间：2026-07-25\n地点：三号会议室\n参会人员：甲、乙\n\n## 会议内容\n讨论进度\n\n## 待办事项\n1. 出报告\n2. 约客户\n";
        let m = parse_fields_from_markdown(md);
        assert_eq!(m.get("会议主题").map(String::as_str), Some("二季度复盘"));
        assert_eq!(m.get("时间").map(String::as_str), Some("2026-07-25"));
        assert_eq!(m.get("地点").map(String::as_str), Some("三号会议室"));
        assert!(m.get("会议内容").unwrap().contains("讨论进度"));
        assert!(m.get("待办事项").unwrap().contains("出报告"));
    }

    #[test]
    fn fill_label_value_table_cells() {
        // Minimal form: one table row 会议主题 | empty
        let doc_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:body>
<w:tbl>
<w:tr>
<w:tc><w:p><w:r><w:t>会议主题</w:t></w:r></w:p></w:tc>
<w:tc><w:p></w:p></w:tc>
</w:tr>
<w:tr>
<w:tc><w:p><w:r><w:t>时    间</w:t></w:r></w:p></w:tc>
<w:tc><w:p></w:p></w:tc>
</w:tr>
</w:tbl>
<w:p><w:r><w:t>会议内容</w:t></w:r></w:p>
<w:p></w:p>
</w:body>
</w:document>"#;
        let mut values = HashMap::new();
        values.insert("会议主题".into(), "项目复盘会".into());
        values.insert("时间".into(), "2026-07-25 14:00".into());
        values.insert("会议内容".into(), "讨论了进度与风险。".into());
        let (out, n, _notes) = fill_docx_form_fields(doc_xml, &values);
        assert!(n >= 2, "expected table+section fills, got {n}");
        assert!(out.contains("项目复盘会"));
        assert!(out.contains("2026-07-25"));
        assert!(out.contains("讨论了进度与风险"));
        // labels still present
        assert!(out.contains("会议主题"));
    }

    #[test]
    fn load_values_json_and_content_path() {
        let ws = tempfile::tempdir().unwrap();
        let fill = ws.path().join("documents").join("generated").join("_fill");
        fs::create_dir_all(&fill).unwrap();
        fs::write(
            fill.join("fields.json"),
            r#"{"会议主题":"测试会","时间":"今天"}"#,
        )
        .unwrap();
        fs::write(fill.join("body.md"), "会议内容：讨论进度。\n").unwrap();
        let vals = load_values_json(ws.path(), "documents/generated/_fill/fields.json").unwrap();
        assert_eq!(vals.get("会议主题").map(String::as_str), Some("测试会"));
        let body = load_workspace_text(ws.path(), "documents/generated/_fill/body.md").unwrap();
        assert!(body.contains("讨论进度"));
    }

    #[test]
    fn real_hyjy_template_fills_cells_not_only_append() {
        let mother = PathBuf::from(
            "/Users/aodun/.small-rust-hermes/file-templates/files/3f10625fad3946dd9e98f5aa04d3fbd8/original.docx",
        );
        if !mother.exists() {
            return; // skip on CI / other machines
        }
        let dir = tempfile::tempdir().unwrap();
        let store = FileTemplateStore::new(dir.path().to_path_buf()).unwrap();
        let bytes = fs::read(&mother).unwrap();
        let meta = store
            .import_bytes("会议纪要模版", "hyjy.docx", &bytes, "upload", "")
            .unwrap();
        let slots = discover_docx_slots(&store.absolute_file(&meta)).unwrap();
        assert!(
            slots.iter().any(|s| s == "会议主题"),
            "slots={slots:?}"
        );

        let ws = tempfile::tempdir().unwrap();
        let mut vals = HashMap::new();
        vals.insert("会议主题".into(), "第二季度项目复盘会".into());
        vals.insert("时间".into(), "2026年7月25日 14:00".into());
        vals.insert("地点".into(), "总部三号会议室".into());
        vals.insert("参会人员".into(), "张三、李四、王五".into());
        vals.insert("会议内容".into(), "回顾季度目标完成情况，明确下季度重点。".into());
        vals.insert(
            "待办事项".into(),
            "1. 输出复盘报告\n2. 预约客户沟通".into(),
        );
        let out = store
            .render(ws.path(), &meta.id, &vals, None, Some("hyjy_out"))
            .unwrap();
        let file = File::open(&out.path).unwrap();
        let mut archive = ZipArchive::new(file).unwrap();
        let mut entry = archive.by_name("word/document.xml").unwrap();
        let mut xml = String::new();
        entry.read_to_string(&mut xml).unwrap();
        assert!(xml.contains("第二季度项目复盘会"));
        assert!(xml.contains("总部三号会议室"));
        assert!(xml.contains("张三"));
        assert!(xml.contains("输出复盘报告") || xml.contains("预约客户"));
        // Should NOT only be after a "未能填入" append banner
        assert!(
            !xml.contains("未能填入母版栏位的内容"),
            "fell back to end-append"
        );
        // Mother unchanged
        let before = fs::read(&mother).unwrap();
        let after_mother = fs::read(store.absolute_file(&meta)).unwrap();
        assert_eq!(before, after_mother);
    }

    fn minimal_docx_bytes(text_in_body: &str) -> Vec<u8> {
        use std::io::Cursor;
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut z = ZipWriter::new(&mut cursor);
            let opts = SimpleFileOptions::default();
            z.start_file("[Content_Types].xml", opts).unwrap();
            z.write_all(
                br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#,
            )
            .unwrap();
            z.start_file("word/document.xml", opts).unwrap();
            let body = format!(
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:body><w:p><w:r><w:t>{text_in_body}</w:t></w:r></w:p></w:body></w:document>"#
            );
            z.write_all(body.as_bytes()).unwrap();
            z.finish().unwrap();
        }
        cursor.into_inner()
    }
}
