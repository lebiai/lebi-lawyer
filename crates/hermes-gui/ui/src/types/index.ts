export type ChatStreamEvent =
  | { event: "textDelta"; data: { text: string } }
  | { event: "thinkingDelta"; data: { text: string } }
  | { event: "toolUseStart"; data: { id: string; name: string } }
  | { event: "toolUseResult"; data: { id: string; content: string; isError: boolean } }
  | { event: "confirmRequired"; data: { id: string; toolName: string; summary: string } }
  | { event: "usageUpdate"; data: { inputTokens: number; outputTokens: number } }
  | { event: "microReflection"; data: { summary: string; memoryCount: number; skillCount: number } }
  | { event: "skillCandidateProposed"; data: { name: string; description: string; body: string; triggers: string[] } }
  | { event: "fileUnread"; data: { name: string; hint: string } }
  | { event: "error"; data: { message: string } }
  | { event: "done" };

export interface PendingConfirm {
  id: string;
  toolName: string;
  summary: string;
}

export type ConfirmAction = "allow" | "alwaysAllow" | "deny";

export interface SessionSummary {
  id: string;
  title: string;
  createdAt: string;
  /** Last JSONL write (mtime). Missing on very old payloads → fall back to createdAt. */
  updatedAt?: string;
  path: string;
  workId?: string;
  caseId?: string | null;
  status?: string;
  kind?: string;
  workType?: string;
  outputTitle?: string;
}

export interface CaseSummary {
  id: string;
  title: string;
  status: string;
  partiesJson: string;
  cause: string;
  stateJson?: string;
  stage?: string;
  timelineJson?: string;
  strategyJson?: string;
  legalIssuesJson?: string;
  legalBasisJson?: string;
  communicationsJson?: string;
  createdAt: string;
  updatedAt: string;
}

/** Case page board. Loaded from domain tables. */
export interface CaseWorkspaceView {
  id: string;
  title: string;
  cause: string;
  stage: string;
  parties: { name: string; role: string; createdAt?: string }[];
  facts: { id: string; body: string; status: string; createdAt?: string }[];
  issues: { id: string; body: string; createdAt?: string }[];
  timeline: { id: string; occurredAt: string; body: string; createdAt?: string }[];
  legalBasis: { id: string; kind: string; citation: string; body: string; createdAt?: string }[];
  strategy: { id: string; kind: string; body: string; createdAt?: string }[];
  communications: {
    id: string;
    occurredAt: string;
    channel: string;
    body: string;
    createdAt?: string;
  }[];
  decisions: {
    id: string;
    text: string;
    at: string;
    reason: string;
    actor: string;
    createdAt?: string;
  }[];
  tasks: { id: string; title: string; status: string; kind: string; createdAt?: string }[];
  evidence: {
    id: string;
    materialId: string;
    factId?: string | null;
    factBody: string;
    stance: string;
    createdAt?: string;
  }[];
}

export interface MaterialItem {
  id: string;
  title: string;
  source: string;
  role: string;
  relPath: string;
  mime: string;
  sha256: string;
  createdAt: string;
  persist?: string;
  processing?: string;
  techType?: string;
  bizType?: string;
  version?: number;
  layer?: string;
}

export type ContentBlock =
  | { type: "text"; text: string }
  | { type: "thinking"; thinking: string }
  | { type: "toolUse"; id: string; name: string; input: unknown }
  | { type: "toolResult"; toolUseId: string; content: string; isError: boolean };

export interface FileAttachment {
  name: string;
  mediaType: string;
  data: string; // base64-encoded file content
  /** When set, file already lives under workspace (e.g. 用此材料提问). Used for 存为模板. */
  workspacePath?: string;
  /** Shown on the chip when the engine could not read body text. */
  readWarn?: string;
}

export interface MessageData {
  role: "user" | "assistant";
  content: ContentBlock[];
  files?: FileAttachment[];
  /** RFC3339; only present on messages sent after timestamps shipped. */
  sentAt?: string;
}

export interface LoadedSessionData {
  id: string;
  title?: string;
  messages: MessageData[];
  inputTokens: number;
  outputTokens: number;
}
