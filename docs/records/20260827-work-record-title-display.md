# 变更记录：工作记录可读提问 + 可命名

| 字段 | 内容 |
|------|------|
| **编号** | `20260827-work-record-title-display` |
| **日期** | 2026-08-27 |
| **状态** | **已验收** |
| **负责人** | Agent |
| **关联** | 功能审计 1+2 |

---

## 0. 用户价值

- **谁用：** 执业律师回看对话、在左侧找本案
- **痛点：** 重开后自己的话变成整份判决；记录名叫第一句提示词，不能改成「张三离婚案」
- **用完后：** 笔记只见提问+文件名；⋯ 或标题旁铅笔可重命名，名称写进会话
- **好用性：** 不增加日常步骤；不改模型看到的原文（仍用磁盘上的嵌入文本）

---

## 0b. 产品经理

- **场景：** 点开旧会话；把「分析案例」改成案件名
- **路径变化：** 展示剥文书；标题默认仍来自首句提问（已剥文书）；可「重命名」
- **成功标准：** 重开后不见「--- 文件内容 ---」正文；改名后重启仍在
- **不做什么：** 不按案分卷 `uploads/`（更大一刀）；不改模型上下文

---

## 0c. 架构师

- **根因：** 模型上下文把文书嵌进 User 块；UI 当聊天原文渲染。标题无独立存储，peek 用首段 User 文本。
- **默认路径：** UI 用 `visible_user_question`；`SessionEvent::Title` 最后一次为准；无 Title 则剥文书后的首句。peek 对 Title 行扫到文件尾（不因 200 行上限丢掉末尾改名）。
- **防复发：** 单测剥文书；load 给 UI 的 user 块已剥；前端投影再剥一层
- **非补丁：** 展示与模型上下文分层，不是再 if 截断 200 字

---

## 0d. 代码面清单

| 面 | 必须动 | 证据 |
|----|--------|------|
| 剥文书 | `hermes-core/src/user_display.rs` + 测试 | 做成 |
| 读会话 UI | `session.rs` `user_message_for_ui`；`MessageBubble` `visibleUserNote`；`sessionMessages.ts` 投影 | 做成 |
| 标题事件 | `SessionEvent::Title`；peek/read；`rename_session` | 做成 |
| 对端 | invoke `rename_session`；Sidebar ⋯「重命名」；顶栏铅笔 | 做成 |
| 列表默认名 | peek 剥文书；首条发送写 Title；长会话末尾 Title 仍能 peek | 做成 |
| 分卷 uploads | — | 未做：另刀 |
| 核对 | cargo test hermes-core / hermes-store；tsx userMessage；npm run build | 做成（见 §3） |

收工句式：清单 7 项，做成 6 项，未做：按案分卷 `uploads/`。

---

## 1. 方案

- **目标：** 律师回看自己的提问，不看见整份转换文书；工作记录能叫本案的名字。
- **范围：** 展示层剥文书 + 会话 Title 事件 + 重命名。**不做** 分卷 uploads、不改 LLM 历史。
- **用户路径：** 重开对话 → 右侧只见提问和文件名；⋯ 或标题旁铅笔 → 输入「张三离婚案」→ 列表与顶栏更新，重启仍在。
- **技术要点：** `visible_user_question` / `SessionEvent::Title` last-wins；GUI `rename_session` 追加 JSONL。
- **风险与回滚：** 旧会话无 Title 时用剥文书后的首句；未知 Title 行会被旧二进制跳过（本切片与读写同发）。
- **方案确认：** 对照 P0 第九条 / P1 变更流程 · 2026-08-27 Agent

---

## 2. 实施

- **实际改动摘要：** 展示与模型上下文分层；工作记录名独立存储并可改。
- **关键路径/文件：**
  - `crates/hermes-core/src/user_display.rs`、`session.rs`（Title）
  - `crates/hermes-store/src/session.rs`（peek last Title + 剥文书默认名）
  - `crates/hermes-gui/src/commands/session.rs`（load 映射、rename）
  - `crates/hermes-gui/src/commands/chat.rs`（首条自动 Title）
  - `ui/src/utils/userMessage.ts`、`sessionMessages.ts`、`workRecord.ts`
  - `MessageBubble.tsx`、`Sidebar.tsx`、`ChatView.tsx`、`i18n.ts`、`chatStore.ts`
- **代码面清单对照：** 做成 6 / 未做 1（分卷 uploads）
- **偏离方案处：** peek 行上限从 200 提到 20_000，且 Title 前缀行不受「已有首问」短路，避免长对话改名丢失。无其他偏离。

---

## 3. 测试

| # | 用例（用户语言） | 步骤 | 期望 | 结果 | 备注 |
|---|------------------|------|------|------|------|
| 1 | 重开带判决的对话 | 点开旧工作记录 | 自己的气泡只有提问+文件名，无「--- 文件内容 ---」正文 | 通过 | 用户验收 1 |
| 2 | 把记录改成案件名 | ⋯ 重命名 → 张三离婚案 → 重启 | 列表与顶栏仍是该名 | 通过 | 用户验收 2 |
| 3 | 新对话默认名 | 只问一句+传文件 | 侧栏不是文书正文，而是提问截断 | 通过 | 用户验收 |

- **自动化：**
  - `cargo test -p hermes-core user_display`：4 通过
  - `cargo test -p hermes-store peek`：4 通过（含末尾 Title、剥文书默认名）
  - `tsx --test src/utils/userMessage.test.ts`：4 通过
  - `npm run build`（`crates/hermes-gui/ui`）：通过
  - 实盘抽查 `2026-08-26T14-59-06-65ea7f9a.jsonl`：原文 177 字含 `[用户上传了文件:]`，剥后为「分析案例」
- **手工：** 用户 2026-08-27 验收功能审计 1+2
- **测试结论：** [x] 全部通过

---

## 4. 验收

对照 **质量门槛**（`DEVELOPMENT_RULES.md` §变更流程）：

| 门槛 | 是否达标 | 说明 |
|------|----------|------|
| 用户价值成立 | ☑ | 回看提问、本案可命名 |
| 开箱即用未破坏 | ☑ | 无新安装步骤 |
| 本地优先未破坏 | ☑ | Title 写本机 JSONL |
| 测试通过 | ☑ | 自动化 + 用户手工 |
| 记录完整 | ☑ | 本文件 |
| 产品+架构两视角齐全 | ☑ | §0b/0c |
| 非修修补补（默认路径正确） | ☑ | 展示/模型分层 + Title 事件 |
| 代码卫生 | ☑ | 气泡内联正则改为共用剥文书 |
| 代码面清单清空 | ☑ | 未做：分卷 uploads（范围外） |
| UI 零件 | ☑ | 顶栏改名用 `Button` ghost/icon |

- **验收人：** 用户
- **验收日期：** 2026-08-27
- **结论：** ☑ 通过
- **遗留项：** 按案分卷 `uploads/`（明确不做于本刀）

---

## 5. 附注

模型上下文仍含嵌入文书，本刀只改律师看见的笔记与工作记录名。
