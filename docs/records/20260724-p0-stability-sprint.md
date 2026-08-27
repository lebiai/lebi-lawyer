# 变更记录：P0 稳定冲刺（停止/上传/workspace/上下文/会话）

| 字段 | 内容 |
|------|------|
| **编号** | `20260724-p0-stability-sprint` |
| **日期** | 2026-07-24 |
| **状态** | 已验收 |
| **负责人** | 协作会话 |
| **关联** | `docs/stability-audit-2026-07-24.md` 第 0 批；用户确认「开工」 |

---

## 0. 用户价值

- **谁用：** 执业律师
- **痛点：** 停止卡住、大文件静默失败、工具找不到上传文件、长文书爆上下文、会话状态错乱
- **收益：** 主路径可靠：能停、能传、能分析、能续聊
- **好用性自检：**
  - [x] 不增加终端操作
  - [x] 失败有中文提示
  - [x] 不引入开发者概念
  - [x] 高频路径更稳

---

## 1. 方案

| ID | 修复 |
|----|------|
| U1/F1 | `cancelStream` 立即结束 streaming，保留已输出内容 |
| U2 | >10MB 中文提示条，不再静默跳过 |
| B1 | ToolHost 与上传共用 `config.workspace.root` |
| B2 | 转换正文注入上限 80_000 字符 + 截断说明 |
| F2 | 内存无 session 时按 id hydrate，失败明确报错 |
| 附带 | 删除会话清内存；new_session 使用真实 default_provider |

---

## 2. 实施

| 文件 | 改动 |
|------|------|
| `ui/src/store/chatStore.ts` | cancel 立即解锁；错误消息可见 |
| `ui/src/components/chat/InputArea.tsx` | 超大文件/读取失败提示条 |
| `ui/src/i18n.ts` | `chat.fileTooLarge` / `chat.fileReadFailed` |
| `src/state.rs` | workspace 单一来源 |
| `src/commands/chat.rs` | hydrate session；truncate 嵌入；单测 |
| `src/commands/session.rs` | delete 清内存；provider 来自配置 |

---

## 3. 测试

| # | 用例 | 结果 |
|---|------|------|
| 1 | `truncate_chars` 单测 under/over | 通过 |
| 2 | `cargo test -p hermes-gui` | 2 passed |
| 3 | `cargo check -p hermes-gui` | 通过 |
| 4 | `npm run build`（UI） | 通过 |
| 5 | 代码审查：cancel 置 isStreaming false | 通过 |
| 6 | 代码审查：>10MB 必有 hint | 通过 |
| 7 | 代码审查：init host 用 config.workspace.root | 通过 |
| 8 | 代码审查：send 找不到 session 报错不新建 | 通过 |

手工（建议本地再点一次）：停止按钮、拖超大文件、导出。

---

## 4. 验收

| 门槛 | 达标 | 说明 |
|------|------|------|
| 用户价值 | ☑ | 主路径 5 个 P0 痛点 |
| 开箱即用 | ☑ | 无新依赖 |
| 本地优先 | ☑ | |
| 测试通过 | ☑ | 自动化 + 审查 |
| 记录完整 | ☑ | |
| 文档位置 | ☑ | 台账在 docs/records |

- **验收人：** 实施方自检 + 用户可再手工验收
- **验收日期：** 2026-07-24
- **结论：** ☑ 通过（P0 代码已合入工作区）
- **遗留项：** 签名公证、list_sessions 性能等仍属 P1，见体检报告

---

## 5. 附注

稳定冲刺第 0 批完成。下一候选：P1（错误中文化 ErrorBoundary、list_sessions 性能、write 确认策略）。
