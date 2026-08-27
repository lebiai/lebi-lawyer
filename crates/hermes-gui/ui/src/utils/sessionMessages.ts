/**
 * Project stored API-shaped messages into UI turns.
 *
 * On disk / in load_session:
 *   assistant: [thinking, tool_use, ...]
 *   user:      [tool_result, ...]   ← results are NOT on the assistant message
 *   assistant: [text]
 *
 * Live streaming flushes toolUse+result into one assistant message; history does not.
 * Without projection, ProcessTrail treats missing results as "still running".
 */

import type { ContentBlock, FileAttachment, MessageData } from "../types";
import { visibleUserNote } from "./userMessage";

function chipsFromNames(
  names: string[],
  existing: FileAttachment[] | undefined
): FileAttachment[] {
  const out: FileAttachment[] = [...(existing ?? [])];
  const seen = new Set(out.map((f) => f.name));
  for (const name of names) {
    if (seen.has(name)) continue;
    seen.add(name);
    out.push({ name, mediaType: "", data: "" });
  }
  return out;
}

function isToolResultOnlyUserMessage(m: MessageData): boolean {
  if (m.role !== "user") return false;
  if (m.content.length === 0) return false;
  let hasResult = false;
  for (const b of m.content) {
    if (b.type === "toolResult") {
      hasResult = true;
      continue;
    }
    if (b.type === "text" && b.text.trim()) {
      // Real user text — not a pure tool-result carrier
      return false;
    }
    if (b.type === "toolUse" || b.type === "thinking") {
      return false;
    }
  }
  return hasResult;
}

/**
 * Merge following user tool_result messages into the preceding assistant message,
 * and drop pure tool-result user rows from the timeline.
 */
export function projectMessagesForUi(messages: MessageData[]): MessageData[] {
  const out: MessageData[] = [];

  for (let i = 0; i < messages.length; i++) {
    const m = messages[i];

    if (m.role === "user" && !isToolResultOnlyUserMessage(m)) {
      const note = visibleUserNote(m);
      const files = chipsFromNames(note.fileNames, m.files);
      if (!note.text && files.length === 0) {
        continue;
      }
      const prev = out[out.length - 1];
      if (!note.text && prev && prev.role === "user") {
        out[out.length - 1] = {
          ...prev,
          files: chipsFromNames(
            files.map((f) => f.name),
            prev.files
          ),
        };
        continue;
      }
      out.push({
        role: "user",
        content: note.text ? [{ type: "text", text: note.text }] : [],
        files,
      });
      continue;
    }

    if (isToolResultOnlyUserMessage(m)) {
      const prev = out[out.length - 1];
      if (prev && prev.role === "assistant") {
        const results = m.content.filter(
          (b): b is Extract<ContentBlock, { type: "toolResult" }> =>
            b.type === "toolResult"
        );
        // Clone assistant so we never mutate store input unexpectedly
        const merged: MessageData = {
          role: "assistant",
          content: [...prev.content, ...results],
          files: prev.files,
        };
        out[out.length - 1] = merged;
        continue;
      }
      // Orphan tool results — skip (nothing useful to show as a user bubble)
      continue;
    }

    out.push({
      role: m.role,
      content: [...m.content],
      files: m.files,
    });
  }

  return out;
}
