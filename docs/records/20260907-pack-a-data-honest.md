# 变更记录：包 A 数据诚实

| 字段 | 内容 |
|------|------|
| **编号** | `20260907-pack-a-data-honest` |
| **日期** | 2026-09-07 |
| **状态** | **已验收** |
| **关联** | [`../full-project-scan-2026-09-07.md`](../full-project-scan-2026-09-07.md) 包 A |

---

## 0. 用户价值

律师说的事实会被真正确认；归入案件后材料还在本案；说「这是证据」失败时能看见；名单打开不再越来越慢。全量清空卷宗的接口不再暴露给界面。

## 0b. 产品经理

- **场景：** 干活、归案、点证据、打开今天的工作。
- **路径变化：** 改前：重复事实确认可能落空；挂案不带文件；证据失败无声；每次刷名单都扫会话目录；全量保存命令仍注册。改后：确认打到真行；挂案带材料；失败写进对话；名单只读表；全量保存不下发。
- **成功标准：** 同一句事实第二次仍能标确认；归案后材料栏有先前附件；未挂案却说证据时对话里有说明；`save_case_workspace` 不再是 Tauri 命令。
- **不做：** 经验入库按钮（包 C）；导航/文案（包 B）；Context Engine。

## 0c. 架构师

- **根因：** IGNORE 返回新 UUID；挂案只改 `case_id`；证据路径 `return` 当成功；列表路径重复迁移；wipe API 留在 handler。
- **正确默认：** upsert 返回真 id；`set_work_case` 同时 `link_case`；失败写入可见块；迁移只在启动；生产只留增量写。
- **防复发：** 测试覆盖重复事实 id；挂案带材料；handler 无 `save_case_workspace`。
- **为何不是补丁：** 改默认写路径，不是多一层 if。

## 0d. 代码面清单

| 面 | 必须动 | 证据 |
|----|--------|------|
| 行为 | 事实/争议 upsert 真 id | `insert_case_fact` / `insert_case_issue` |
| 挂案 | `set_work_case` 带材料 | `db.rs` + `materials.rs` |
| 证据 | 失败可见 | `record_attachment_as_case_evidence` + `chat.rs` |
| 命令 | 下线全量保存 | `main.rs` / `case.rs` |
| 列表 | 不 migrate | `list_works` |
| 核对 | hermes-work 测试 | §3 |

---

## 1. 方案

生产写路径只留增量。全量 `save_case_workspace` 仅留 crate 内测试。

---

## 2. 实施

- **实际改动摘要：** 事实/争议 upsert 返回真 id；挂案把该工作材料 `link_case` 并标持久；说是证据但未挂案/失败时把说明写进对话；`list_works` 不再扫会话目录；Tauri 不再注册 `save_case_workspace`（crate 内测试仍可全量保存）。
- **关键路径/文件：** `case_model.rs`、`db.rs`、`materials.rs`、`material.rs`、`chat.rs`、`work.rs`、`case.rs`、`main.rs`
- **代码面清单对照：** 做成 6 项，未做：无
- **偏离方案处：** 无

---

## 3. 测试

| # | 用例 | 步骤 | 期望 | 结果 |
|---|------|------|------|------|
| 1 | 同一句事实再写 | 先未确认再确认 | 同一 id，状态 confirmed | 通过 |
| 2 | 挂案带材料 | 临时材料挂在工作上再 set_work_case | 本案材料栏有该文件且 persistent | 通过 |
| 3 | 全量保存命令 | rg save_case_workspace in hermes-gui | 无 | 通过 |

- **自动化：** `cargo test -p hermes-work` 33 通过；`cargo check -p hermes-gui` 通过
- **测试结论：** [x] 自动化通过 · GUI 待人眼看证据说明

---

## 4. 验收

- **验收人：** 用户
- **验收日期：** 2026-09-07
- **结论：** ☑ 通过
- **遗留项：** 包 B/C/D
