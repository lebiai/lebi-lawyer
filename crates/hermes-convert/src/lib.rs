//! hermes-convert: file conversion engine.
//!
//! Converts PDF/DOCX to Markdown text, ready for AI processing.
//! Core of the "开箱即用" file handling capability.

pub mod detect;
pub mod doc;
pub mod docx;
pub mod pdf;
pub mod render;

pub use render::{render_to_docx, RenderDocxError};

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// 文件格式
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FileFormat {
    Pdf,
    Docx,
    Doc, // legacy binary .doc
    Unknown,
}

/// 转换完成的结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvertedDoc {
    /// 原始文件名
    pub original_name: String,
    /// 检测到的格式
    pub format: FileFormat,
    /// 提取的 Markdown 文本
    pub text: String,
    /// 文本长度（字符数）
    pub char_count: usize,
}

/// 格式不支持的错误
#[derive(Debug)]
pub struct UnsupportedFormat {
    pub path: PathBuf,
    pub format: FileFormat,
    pub message: String,
}

impl std::fmt::Display for UnsupportedFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.message)
    }
}

/// 转换入口：检测格式 → 提取文本 → 返回结果
pub async fn convert(input: &Path) -> Result<ConvertedDoc, UnsupportedFormat> {
    let format = detect::detect_format(input).await;
    let original_name = input
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "unknown".into());

    match format {
        FileFormat::Docx => {
            let text = docx::extract(input)
                .await
                .map_err(|e| UnsupportedFormat {
                    path: input.to_path_buf(),
                    format,
                    message: e.to_string(),
                })?;
            Ok(ConvertedDoc {
                original_name,
                format,
                char_count: text.chars().count(),
                text,
            })
        }
        FileFormat::Pdf => {
            let text = pdf::extract(input)
                .await
                .map_err(|e| UnsupportedFormat {
                    path: input.to_path_buf(),
                    format,
                    message: e.to_string(),
                })?;
            Ok(ConvertedDoc {
                original_name,
                format,
                char_count: text.chars().count(),
                text,
            })
        }
        FileFormat::Doc => {
            match doc::extract(input).await {
                Ok(text) => Ok(ConvertedDoc {
                    original_name,
                    format,
                    char_count: text.chars().count(),
                    text,
                }),
                Err(e) => Err(UnsupportedFormat {
                    path: input.to_path_buf(),
                    format,
                    message: format!("doc conversion via textutil failed: {e}"),
                }),
            }
        }
        FileFormat::Unknown => Err(UnsupportedFormat {
            path: input.to_path_buf(),
            format,
            message: "不支持的文件格式，仅支持 PDF 和 DOCX".into(),
        }),
    }
}
