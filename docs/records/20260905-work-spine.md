# 变更记录：工作脊柱 · Work 成为第一公民

| 字段 | 内容 |
|------|------|
| **编号** | `20260905-work-spine` |
| **日期** | 2026-09-05 |
| **状态** | **已验收** |
| **负责人** | Agent |
| **关联** | 产品方向讨论：Chat-first → Work-first；规格 [`../spec/work-spine.md`](../spec/work-spine.md) |

---

## 0. 用户价值

- **谁用：** 执业律师
- **痛点：** 打开产品先面对对话/技能；「工作记录」只是聊天改名；干完没有案件状态可接着用
- **用完后：** 打开看见今天要办的工作；旧对话仍在，只是作为某件工作的记录
- **好用性：**
  - [x] 不需要终端/Skill/MCP 概念
  - [x] 开始工作一步
  - [x] 不增加无意义确认
  - [x] 高频「打开 → 接着干」比翻聊天列表更接近工作

---

## 0b. 产品经理

- **场景：** 律师早上打开应用，要接着办今天的事，或开一件新工作
- **路径变化：**
  - 改前：默认对话；侧栏 session；主导航含技能/经验
  - 改后：默认「今天的工作」；列表来自 Work；技能/经验进「更多」；点进工作仍用现有对话壳
- **成功标准：**
  1. 启动主表面是今天的工作，不是空白聊天当首页身份
  2. 旧 session 全部出现在工作列表（幂等迁移）
  3. 「开始工作」可发消息、流式回复（回归）
  4. 主导航不再把技能/MCP 当一级
- **不做什么：** Case 表、Material 表、回写工具、法规上云、改 P0 定位句、重写 Agent loop

---

## 0c. 架构师

- **根因：** 第一公民是 Session（聊天转录），产品组织与「工作搭子」错位
- **正确默认路径：** Work 是列表单位；Session 只是 Work 的 JSONL；启动迁 session→work（按路径去重）
- **边界：** 领域库 `hermes-work` 只给律师桌面用，不塞进 `hermes-core`
- **防复发：** UI 列表只读 `list_works`；禁止再把 `list_sessions` 当律师列表事实源
- **非补丁：** 换对象，不是给 session 再改一个显示名

---

## 0d. 代码面清单

| 面 | 必须动 | 证据 |
|----|--------|------|
| 规格 | `docs/spec/work-spine.md`；本台账；`docs/records/README.md`；`docs/project-map.md`；`docs/README.md` | 做成 |
| 领域库 | `crates/hermes-work`：schema / list / insert / migrate | 做成 |
| 状态 | `AppState.work_db`；启动迁移 | 做成 |
| 命令 | `commands/work.rs`；new/delete/rename session 同步 Work | 做成 |
| 对端 | `list_works` invoke；chatStore 列表源改 `list_works` | 做成 |
| 壳 | `navStore` 默认 `work`；`App.tsx` 首页；`Sidebar`；`TodayWork` | 做成 |
| 旧路径 | UI 不再调用 `list_sessions`；技能/经验/MCP 移出主导航 | 做成 |
| UI 零件 | TodayWork 用 PageHeader / Button / EmptyState | 做成 |
| 核对 | `cargo test -p hermes-work` 3 通过；`cargo check -p hermes-gui`；`npm run build` | 做成 |

---

## 1. 方案

- **目标：** 律师打开应用看到今天的工作；Work 成为第一公民
- **范围：** 第 0 刀文档 + 第 1 刀 Work/首页/导航。Case/Material/回写不做
- **方案确认：** 对照 P0 第七/九条 · 2026-09-05

---

## 2. 实施

- **实际改动摘要：** 新增 `hermes-work`（SQLite `work.db`）；启动与 `list_works` 把既有 session JSONL 包成 Work（路径去重）。GUI 默认面板改为「今天的工作」；侧栏列表改读 `list_works`；「+」为开始工作；技能/经验/MCP/反思进入「更多」。点进工作仍用现有 ChatView。Case/Material/回写未做。
- **代码面清单对照：** 做成 9 / 未做 0（第 1 刀范围内）
- **偏离方案处：** 无。第 2–3 刀按方案不做。

---

## 3. 测试

| # | 用例 | 步骤 | 期望 | 结果 |
|---|------|------|------|------|
| 1 | 迁移幂等 | 同一 session 目录迁两次 | 仍一条 Work | 通过 | `cargo test -p hermes-work` |
| 2 | 开始工作 | 点开始工作并发送 | 列表出现该工作；流式正常 | 通过 | 用户验收 |
| 3 | 导航 | 看主导航 | 无技能/MCP；有今天的工作/材料/法规/设置 | 通过 | 用户验收 |

---

## 4. 验收

- **验收人：** 用户
- **验收日期：** 2026-09-05
- **结论：** ☑ 通过
- **遗留：** 无（第 2、3 刀另见对应台账，同日验收）
