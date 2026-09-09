# 变更记录：案件页只读写域表

| 字段 | 内容 |
|------|------|
| **编号** | `20260907-case-workspace-tables` |
| **日期** | 2026-09-07 |
| **状态** | 待验收 |
| **负责人** | |
| **关联** | L1 钉死目标：打开案件，律师写的案件状态只活在域表 |

---

## 0. 用户价值（必填 · 站在律师角度）

- **谁用：** 执业律师
- **解决什么痛点：** 打开案件写的阶段、当事人、事实、时间线、依据、策略、待办、决策、沟通、材料连哪条事实，关掉再开会丢，或看起来还在其实只在一块 JSON 里。
- **用完后律师多得到什么：** 写进案件页的内容保存后再打开还在；删掉一行再保存，这条就没了。当天案件状态可交差、可接着办。
- **好用性自检：**
  - [x] 不需要终端/技术概念
  - [x] 步骤可感知、可预期（保存案件 → 再打开仍在）
  - [x] 不增加无意义确认或噪音
  - [x] 高频路径比改前更省心（不用靠聊天纪要或 JSON 运气）

---

## 0b. 产品经理视角（必填 · 禁止跳过）

- **场景：** 律师打开一个案件，填写/改案件状态，保存；关掉案件或切到别的工作再回来。
- **路径变化：**
  - 改前：案件页从 `state_json` 填表，保存走 `update_case` + `update_case_state`（只覆盖阶段/事实/焦点/决策/待办）；时间线/依据/策略/沟通/证据连事实没有页上的写路径。
  - 改后：案件页 `get_case_workspace` 只从表读；`save_case_workspace` 整页写入对应域表；`state_json` 与 JSON 列只由重建派生。
- **成功标准：**
  1. 保存再打开，下列每项仍在：阶段、当事人、事实（含确认/未确认）、时间线、争议焦点、法律依据、策略、待办（含种类）、决策（正文+原因+决策人）、沟通、材料支持/矛盾哪条事实。
  2. 删掉一行再保存，表里对应行消失。
  3. 案件页不从 `state_json` 编辑；JSON 只是从表重建。
  4. 关掉再开或切工作再回来，读的是表，不是旧 JSON。
- **明确不做什么：** L4 案件仪表盘布局；Agent 自动填/联想案件（L3）；按任务组装上下文（L2）；Person 习惯录入；AgentRun 轨迹填全；材料 Role 按钮。

---

## 0c. 架构师视角（必填 · 禁止修修补补）

- **根因层级：** 状态机 / 事实源。案件页把 `cases.state_json` 当编辑模型；`replace_case_workspace` 只覆盖 4 块；时间线等表没有 GUI 写路径。
- **正确的长期默认路径：** 案件页 → `save_case_workspace` → 域表（`cases.stage` / `case_parties` / `case_facts` / `case_timeline` / `case_issues` / `case_legal_basis` / `case_strategy` / `tasks` / `decisions` / `case_communications` / `case_evidence`）→ `rebuild_derived_case` 派生 JSON。读：`load_case_workspace` 只查表。
- **与引擎/行业包边界：** 只动 `hermes-work` 案件域 + `hermes-gui` 案件页；不改 hermes-turn、不改技能层。
- **如何防复发：** 案件页禁止 `parseCaseState(stateJson)`；单测：改坏 `state_json` 后 `load_case_workspace` 仍返回表数据；删行后表空。Agent 回写仍走 `replace_case_workspace`（只动事实/焦点/决策/待办/阶段），不得清空时间线等。
- **为何这不是补丁：** 换的是事实源，不是在 JSON 上再 INSERT OR IGNORE。

---

## 0d. 代码面清单（必填 · 写代码完成闸）

| 面 | 必须动（文件/符号） | 证据（路径或「未做：原因」） |
|----|---------------------|------------------------------|
| 行为 / 默认路径 | `hermes-work` `load_case_workspace` / `save_case_workspace`；`replace_case_workspace` 保持局部以免 Agent 回写清空时间线 | `crates/hermes-work/src/case_model.rs` |
| 对端契约（command ↔ invoke / 类型） | `get_case_workspace` / `save_case_workspace`；UI 停用 `update_case_state` + `parseCaseState` | `commands/case.rs`、`main.rs`、`CaseWorkspace.tsx`、`types/index.ts` |
| 旧实现 / 死代码 / 注释 / 旧入口 | 案件页不再 `update_case`+`update_case_state`；去掉 `parseCaseState` | 做成。`update_case` 命令仍保留给建案后改名称/案由（页内保存不再走它） |
| 空 / 错 / 进行中（若改 UI） | 无案件、无材料、保存失败 toast | `CaseWorkspace.tsx` EmptyState / toast.error |
| UI 零件（若改到界面） | `CaseWorkspace` 用现有 Field/Button/PageHeader/EmptyState | 做成；未新写按钮色 |
| 核对（测试 / build / `rg` 旧名） | `cargo test -p hermes-work`；`cargo check -p hermes-gui`；`npm run build`；`rg parseCaseState` | 20+27 通过；`parseCaseState`/`update_case_state` 已无引用 |

收工句式：清单 6 项，做成 6 项，未做：无（本钉范围）。旧仅有 `state_json` 的案件打开为空——记录在遗留项，不从 JSON 回填。

---

## 1. 方案（Plan）

- **目标：** 打开案件，律师写的案件状态只活在域表。
- **范围：** 做上表读写。不做 L2/L3/L4、Person 习惯、AgentRun 填全、材料 Role。
- **用户路径变化：** 见 0b。
- **技术要点：** 新 DTO + 整页 replace；证据按 `fact_body` 在写入事实后解析 `fact_id`；JSON 只派生。
- **风险与回滚：** 旧案件若只有 `state_json`、表为空，打开会空。本钉接受（不再从 JSON 编辑）。可用后续迁移，不在本钉。
- **方案确认：** [x] 已对照 P0/P1 · 用户钉死并说「按这个开工」

---

## 2. 实施（Implement）

- **实际改动摘要：** 案件页读写改为 `get_case_workspace` / `save_case_workspace`，整页覆盖域表后 `rebuild_derived_case`。页面不再解析 `stateJson`。Agent 回写仍走局部 `replace_case_workspace`，不清空时间线等。
- **关键路径/文件：** `case_model.rs`、`commands/case.rs`、`CaseWorkspace.tsx`、`i18n.ts`、`types/index.ts`
- **代码面清单对照：** 6 项全做成。`update_case` 命令保留但页内保存不走它。
- **偏离方案处：** 无。证据按 `fact_body` 在写入事实后解析 `fact_id`（避免 DELETE+INSERT 后 ID 失效）。

---

## 3. 测试（Test）

| # | 用例（用户语言） | 步骤 | 期望 | 结果 | 备注 |
|---|------------------|------|------|------|------|
| 1 | 写满再打开还在 | 保存各块 → load | 表与视图一致 | 通过 | `save_then_load_roundtrip` |
| 2 | 删一行再保存 | 去掉一行 → save | 表行消失 | 通过 | `delete_line_removes_table_row` |
| 3 | JSON 不是编辑源 | 改坏 state_json → load | 仍读表 | 通过 | `load_ignores_state_json` |
| 4 | Agent 回写不清空时间线 | 先写时间线再 write_state_json | 时间线仍在 | 通过 | `agent_writeback_does_not_wipe_timeline` |

- **自动化：** `cargo test -p hermes-work` 20 通过；`cargo test -p hermes-gui` 27 通过；`crates/hermes-gui/ui` `npm run build` 通过
- **手工：** 案件页保存再打开（待用户）
- **测试结论：** [x] 自动化全部通过 · 用户可见路径待验收

---

## 4. 验收（Accept）

对照 **质量门槛**（见仓库根 `DEVELOPMENT_RULES.md` §变更流程）：

| 门槛 | 是否达标 | 说明 |
|------|----------|------|
| 用户价值成立 | ☐ | 待用户：保存再打开还在 |
| 开箱即用未破坏 | ☐ | 待用户 |
| 本地优先未破坏 | ☑ | 只写本机 work.db |
| 测试通过 | ☑ | 自动化通过；用户路径待验收 |
| 记录完整 | ☑ | 本文件 |
| 产品+架构两视角齐全 | ☑ | |
| 非修修补补（默认路径正确） | ☑ | 表是写路径，JSON 只派生 |
| 代码卫生：高效无冗余、旧代码/注释/入口已清理（P0 第九条） | ☑ | `parseCaseState` / `update_case_state` 已清 |
| 代码面清单清空（未做已列出，无口头完成） | ☑ | 6/6 |
| UI 零件（本次改到的面；未改到的标明债务） | ☑ | Field/Button/PageHeader/EmptyState |

- **验收人：** （用户可见改动：**仅人**可标已验收；Agent 最多「待验收」）
- **验收日期：**
- **结论：** ☐ 通过 · ☐ 驳回（原因：） · ☑ 待验收
- **遗留项：** 旧仅有 `state_json` 的案件打开为空（不从 JSON 回填）。L2/L3/L4、Person 习惯、AgentRun、材料 Role 不在本钉。

---

## 5. 附注

钉死目标原文：打开案件，律师写的案件状态只活在域表，不活在四块 JSON。
