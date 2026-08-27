//! Append-only JSONL session writer + reader.

use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use hermes_core::{Session, SessionEvent};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("io error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("json error at {path} line {line}: {source}")]
    Json {
        path: PathBuf,
        line: usize,
        #[source]
        source: serde_json::Error,
    },
    #[error("json serialize: {0}")]
    JsonSerialize(#[from] serde_json::Error),
    #[error("session at {path} has no meta record on the first valid line")]
    MissingMeta { path: PathBuf },
}

pub type Result<T> = std::result::Result<T, SessionError>;

/// Owns an open file handle, appends one JSONL event per call, fsyncs on
/// every write so a crash leaves a valid transcript up to the last event.
#[derive(Debug)]
pub struct SessionWriter {
    path: PathBuf,
    file: File,
}

impl SessionWriter {
    /// Create a new session file. Errors if it already exists.
    pub fn create(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| SessionError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        let file = OpenOptions::new()
            .create_new(true)
            .append(true)
            .open(&path)
            .map_err(|source| SessionError::Io {
                path: path.clone(),
                source,
            })?;
        Ok(Self { path, file })
    }

    /// Open an existing session for appending. Use this when resuming a
    /// previous session: subsequent events land at the end of the file
    /// alongside the original transcript.
    pub fn open_append(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        let file = OpenOptions::new()
            .append(true)
            .open(&path)
            .map_err(|source| SessionError::Io {
                path: path.clone(),
                source,
            })?;
        Ok(Self { path, file })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn append(&mut self, event: &SessionEvent) -> Result<()> {
        let line = serde_json::to_string(event)?;
        writeln!(self.file, "{line}").map_err(|source| SessionError::Io {
            path: self.path.clone(),
            source,
        })?;
        self.file.sync_data().map_err(|source| SessionError::Io {
            path: self.path.clone(),
            source,
        })?;
        Ok(())
    }
}

/// Replay a JSONL session file into an in-memory [`Session`].
///
/// The first valid line MUST be a `Meta` event (otherwise we don't know
/// the session id / model / provider). All `Message` events build the
/// transcript; `Usage` events accumulate into running totals. Unknown
/// or malformed lines are skipped with a warning.
pub fn read_session(path: impl AsRef<Path>) -> Result<Session> {
    let path = path.as_ref();
    let file = File::open(path).map_err(|source| SessionError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let reader = BufReader::new(file);

    let mut session: Option<Session> = None;
    let mut pending_user_sent_at = None;
    for (idx, line) in reader.lines().enumerate() {
        let line = line.map_err(|source| SessionError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        if line.trim().is_empty() {
            continue;
        }
        let event: SessionEvent = match serde_json::from_str(&line) {
            Ok(e) => e,
            Err(source) => {
                tracing::warn!(line = idx + 1, %source, "skipping malformed session line");
                continue;
            }
        };
        match event {
            SessionEvent::Meta(meta) => {
                if session.is_none() {
                    session = Some(Session::new(meta));
                } else {
                    // Some sessions resumed multiple times might have
                    // additional Meta records; ignore them after the first.
                    tracing::debug!(line = idx + 1, "extra meta event ignored");
                }
            }
            SessionEvent::Message(mut msg) => {
                let s = session
                    .as_mut()
                    .ok_or_else(|| SessionError::MissingMeta { path: path.to_path_buf() })?;
                if msg.role == hermes_core::Role::User {
                    if let Some(at) = pending_user_sent_at.take() {
                        msg.sent_at = Some(at);
                    }
                }
                s.messages.push(msg);
            }
            SessionEvent::UserSentAt(at) => {
                pending_user_sent_at = Some(at);
            }
            SessionEvent::Usage(u) => {
                let s = session
                    .as_mut()
                    .ok_or_else(|| SessionError::MissingMeta { path: path.to_path_buf() })?;
                s.record_usage(u);
            }
            SessionEvent::Title(t) => {
                let s = session
                    .as_mut()
                    .ok_or_else(|| SessionError::MissingMeta { path: path.to_path_buf() })?;
                s.title = t;
            }
        }
    }

    session.ok_or_else(|| SessionError::MissingMeta {
        path: path.to_path_buf(),
    })
}

/// Lightweight listing fields without loading the full transcript into memory.
#[derive(Debug, Clone)]
pub struct SessionListEntry {
    pub id: String,
    pub created_at: String,
    /// Empty string means "new / untitled" — UI should localize.
    pub title: String,
}

/// Lightweight listing fields. Reads meta + first visible user question,
/// then keeps scanning for later `Title` events (last wins) without
/// re-parsing dump-sized message lines.
pub fn peek_session_list_entry(path: impl AsRef<Path>) -> Result<SessionListEntry> {
    let path = path.as_ref();
    let file = File::open(path).map_err(|source| SessionError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let reader = BufReader::new(file);

    let mut id: Option<String> = None;
    let mut created_at: Option<String> = None;
    let mut named: Option<String> = None;
    let mut first_question: Option<String> = None;

    // Bound pathological files. Title is append-only at the tail, so we still
    // scan later lines — but only parse cheap `{"title":…}` prefixes after
    // meta + first question are known (avoid re-parsing 80k dump messages).
    const MAX_LINES: usize = 20_000;

    for (idx, line) in reader.lines().enumerate() {
        if idx >= MAX_LINES {
            break;
        }
        let line = line.map_err(|source| SessionError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        if line.trim().is_empty() {
            continue;
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with("{\"user_sent_at\"") {
            continue;
        }
        if trimmed.starts_with("{\"title\"") {
            if let Ok(SessionEvent::Title(t)) = serde_json::from_str(&line) {
                let t = t.trim();
                if !t.is_empty() {
                    named = Some(t.to_string());
                }
            }
            continue;
        }
        if id.is_some() && first_question.is_some() {
            continue;
        }
        let event: SessionEvent = match serde_json::from_str(&line) {
            Ok(e) => e,
            Err(_) => continue,
        };
        match event {
            SessionEvent::Meta(meta) if id.is_none() => {
                id = Some(meta.id);
                created_at = Some(meta.created_at.to_rfc3339());
            }
            SessionEvent::Message(msg)
                if first_question.is_none() && msg.role == hermes_core::Role::User =>
            {
                let q = hermes_core::visible_user_question(&msg.content);
                if !q.is_empty() {
                    first_question = Some(hermes_core::title_from_question(&q, 40));
                }
            }
            _ => {}
        }
    }

    let id = id.ok_or_else(|| SessionError::MissingMeta {
        path: path.to_path_buf(),
    })?;
    let created_at = created_at.unwrap_or_default();
    let title = named.or(first_question).unwrap_or_default();

    Ok(SessionListEntry {
        id,
        created_at,
        title,
    })
}

/// List session JSONL files under `dir`, newest first by modified time.
pub fn list_sessions(dir: impl AsRef<Path>) -> Result<Vec<PathBuf>> {
    let dir = dir.as_ref();
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut entries: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(dir)
        .map_err(|source| SessionError::Io {
            path: dir.to_path_buf(),
            source,
        })?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) != Some("jsonl") {
                return None;
            }
            let m = e.metadata().ok()?;
            let t = m.modified().ok()?;
            Some((t, p))
        })
        .collect();
    entries.sort_by_key(|b| std::cmp::Reverse(b.0));
    Ok(entries.into_iter().map(|(_, p)| p).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use hermes_core::{Message, SessionMeta, Usage};

    #[test]
    fn peek_list_entry_stops_at_first_user_text() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.jsonl");
        let meta = SessionMeta::new("model-x", "openai");
        let mut writer = SessionWriter::create(&path).unwrap();
        writer.append(&SessionEvent::Meta(meta.clone())).unwrap();
        writer
            .append(&SessionEvent::Message(Message::user_text("合同审查请帮忙")))
            .unwrap();
        writer
            .append(&SessionEvent::Message(Message::user_text("第二条消息不应进标题")))
            .unwrap();

        let peek = peek_session_list_entry(&path).unwrap();
        assert_eq!(peek.id, meta.id);
        assert_eq!(peek.title, "合同审查请帮忙");
        assert!(!peek.created_at.is_empty());
    }

    #[test]
    fn read_session_pairs_user_sent_at_with_next_user_message() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stamped.jsonl");
        let meta = SessionMeta::new("m", "openai");
        let at = meta.created_at;
        let mut writer = SessionWriter::create(&path).unwrap();
        writer.append(&SessionEvent::Meta(meta)).unwrap();
        writer
            .append(&SessionEvent::Message(Message::user_text("旧消息无戳")))
            .unwrap();
        writer.append(&SessionEvent::UserSentAt(at)).unwrap();
        writer
            .append(&SessionEvent::Message(Message::user_text("新消息")))
            .unwrap();
        let session = read_session(&path).unwrap();
        assert!(session.messages[0].sent_at.is_none());
        assert_eq!(session.messages[1].sent_at, Some(at));
    }

    #[test]
    fn peek_prefers_title_event_over_first_message() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("named.jsonl");
        let meta = SessionMeta::new("m", "openai");
        let mut writer = SessionWriter::create(&path).unwrap();
        writer.append(&SessionEvent::Meta(meta.clone())).unwrap();
        writer
            .append(&SessionEvent::Message(Message::user_text("分析案例")))
            .unwrap();
        writer
            .append(&SessionEvent::Title("白某继承纠纷".into()))
            .unwrap();
        let peek = peek_session_list_entry(&path).unwrap();
        assert_eq!(peek.title, "白某继承纠纷");
    }

    #[test]
    fn peek_strips_embedded_file_dump_from_default_title() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dump.jsonl");
        let meta = SessionMeta::new("m", "openai");
        let mut writer = SessionWriter::create(&path).unwrap();
        writer.append(&SessionEvent::Meta(meta)).unwrap();
        writer
            .append(&SessionEvent::Message(Message::new(
                hermes_core::Role::User,
                vec![
                    hermes_core::ContentBlock::Text {
                        text: "请审查合同".into(),
                    },
                    hermes_core::ContentBlock::Text {
                        text: "\n--- 文件内容: 合同.docx (9 字符) ---\n很长\n--- 文件内容结束 ---\n"
                            .into(),
                    },
                ],
            )))
            .unwrap();
        let peek = peek_session_list_entry(&path).unwrap();
        assert_eq!(peek.title, "请审查合同");
    }

    #[test]
    fn peek_finds_title_appended_after_many_lines() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("late-title.jsonl");
        let meta = SessionMeta::new("m", "openai");
        let mut writer = SessionWriter::create(&path).unwrap();
        writer.append(&SessionEvent::Meta(meta)).unwrap();
        writer
            .append(&SessionEvent::Message(Message::user_text("分析案例")))
            .unwrap();
        for _ in 0..250 {
            writer
                .append(&SessionEvent::Usage(Usage {
                    input_tokens: 1,
                    output_tokens: 1,
                    ..Default::default()
                }))
                .unwrap();
        }
        writer
            .append(&SessionEvent::Title("白某继承纠纷".into()))
            .unwrap();
        let peek = peek_session_list_entry(&path).unwrap();
        assert_eq!(peek.title, "白某继承纠纷");
    }

    #[test]
    fn append_meta_then_message() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.jsonl");

        let meta = SessionMeta::new("deepseek-v4-pro", "anthropic");
        let mut writer = SessionWriter::create(&path).unwrap();
        writer.append(&SessionEvent::Meta(meta.clone())).unwrap();
        writer
            .append(&SessionEvent::Message(Message::user_text("hello")))
            .unwrap();

        let raw = std::fs::read_to_string(&path).unwrap();
        let mut lines = raw.lines();
        let l1 = lines.next().unwrap();
        let l2 = lines.next().unwrap();
        assert!(l1.contains("\"meta\""));
        assert!(l1.contains(&meta.id));
        assert!(l2.contains("\"message\""));
        assert!(l2.contains("hello"));
        assert!(lines.next().is_none());
    }

    #[test]
    fn create_refuses_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.jsonl");
        std::fs::write(&path, b"").unwrap();
        let err = SessionWriter::create(&path).unwrap_err();
        assert!(matches!(err, SessionError::Io { .. }));
    }

    #[test]
    fn read_back_meta_messages_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.jsonl");

        let meta = SessionMeta::new("deepseek-v4-pro", "anthropic");
        let id = meta.id.clone();
        let mut writer = SessionWriter::create(&path).unwrap();
        writer.append(&SessionEvent::Meta(meta)).unwrap();
        writer
            .append(&SessionEvent::Message(Message::user_text("hi")))
            .unwrap();
        writer
            .append(&SessionEvent::Message(Message::assistant_text("hey")))
            .unwrap();
        writer
            .append(&SessionEvent::Usage(Usage {
                input_tokens: 12,
                output_tokens: 30,
                ..Default::default()
            }))
            .unwrap();

        let session = read_session(&path).unwrap();
        assert_eq!(session.meta.id, id);
        assert_eq!(session.messages.len(), 2);
        assert_eq!(session.total_input_tokens, 12);
        assert_eq!(session.total_output_tokens, 30);
    }

    #[test]
    fn open_append_continues_writing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.jsonl");

        let meta = SessionMeta::new("m", "p");
        {
            let mut w = SessionWriter::create(&path).unwrap();
            w.append(&SessionEvent::Meta(meta.clone())).unwrap();
            w.append(&SessionEvent::Message(Message::user_text("first")))
                .unwrap();
        }
        {
            let mut w = SessionWriter::open_append(&path).unwrap();
            w.append(&SessionEvent::Message(Message::user_text("resumed")))
                .unwrap();
        }
        let session = read_session(&path).unwrap();
        assert_eq!(session.messages.len(), 2);
    }

    #[test]
    fn missing_meta_errors() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.jsonl");
        std::fs::write(&path, br#"{"message":{"role":"user","content":[{"type":"text","text":"x"}]}}"#).unwrap();
        let err = read_session(&path).unwrap_err();
        assert!(matches!(err, SessionError::MissingMeta { .. }));
    }

    #[test]
    fn malformed_lines_are_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.jsonl");
        let raw = format!(
            "{}\nthis-is-not-json\n{}\n",
            r#"{"meta":{"id":"abc","created_at":"2025-01-01T00:00:00Z","model":"m","provider":"p"}}"#,
            r#"{"message":{"role":"user","content":[{"type":"text","text":"x"}]}}"#
        );
        std::fs::write(&path, raw).unwrap();
        let session = read_session(&path).unwrap();
        assert_eq!(session.meta.id, "abc");
        assert_eq!(session.messages.len(), 1);
    }

    #[test]
    fn list_sessions_orders_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.jsonl");
        let b = dir.path().join("b.jsonl");
        std::fs::write(&a, b"").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(50));
        std::fs::write(&b, b"").unwrap();
        let listed = list_sessions(dir.path()).unwrap();
        assert_eq!(listed[0], b);
        assert_eq!(listed[1], a);
    }
}
