# 变更记录：P1 稳定冲刺（体验/安全/会话列表）

| 字段 | 内容 |
|------|------|
| **编号** | `20260724-p1-stability-sprint` |
| **日期** | 2026-07-24 |
| **状态** | 已验收 |
| **负责人** | 协作会话 |
| **关联** | 体检 P1；用户「继续 p1」 |

---

## 0. 用户价值

- **谁用：** 律师  
- **痛点：** 英文错误页、会话标题混乱、历史难找、Key 存储不透明、写文件无提示  
- **收益：** 中文错误、可搜索会话、写盘需确认、Key 说明清楚  
- **好用性：** ☑  

---

## 1. 方案（执行）

| 项 | 落地 |
|----|------|
| U4 | ErrorBoundary 中文 |
| U5 | 空标题哨兵 + `isNewSessionTitle` + 侧栏 i18n |
| U6/B4 | `peek_session_list_entry` 轻量列表；上限 200；侧栏搜索 |
| F6 | sessionsLoading / sessionsError / loadError 提示 |
| S1 | 设置页 API Key 本地存储说明 |
| S2 | 默认 allow 去掉 write/edit → 写盘需确认 |

---

## 2. 实施

- `hermes-store`: `peek_session_list_entry` + 单测  
- `session.rs` (gui): 轻量 list、中文错误、空标题  
- `chat.rs`: write/edit 不在默认 allow  
- `chatStore.ts`: 加载错误与标题哨兵  
- `Sidebar.tsx`: 搜索 + 错误条  
- `ErrorBoundary.tsx` / `SettingsPanel` / `i18n`  

---

## 3. 测试

| # | 结果 |
|---|------|
| `cargo test -p hermes-store` | 13 passed（含 peek） |
| `cargo test -p hermes-gui` | 2 passed |
| `npm run build` | 通过 |

---

## 4. 验收

| 门槛 | 达标 |
|------|------|
| 用户价值 | ☑ |
| 开箱即用 | ☑ |
| 本地优先 | ☑ |
| 测试通过 | ☑ |
| 记录完整 | ☑ |
| 文档位置 | ☑ docs/records |

- **结论：** ☑ 通过  
- **遗留：** 签名公证（D1）、OCR、base64 大文件流式、完整 E2E — 后续专项  

---

## 5. 附注

律师侧建议手测：崩溃页中文、搜索会话、触发 write 出现确认框、设置页 Key 说明可见。
