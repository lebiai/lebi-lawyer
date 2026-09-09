# 变更记录：L1 对象与存储（领域事实源）

| 字段 | 内容 |
|------|------|
| **编号** | `20260906-l1-domain-storage` |
| **日期** | 2026-09-06 |
| **状态** | 待验收 |
| **关联** | [`../spec/lebi-2.0-full-backlog.md`](../spec/lebi-2.0-full-backlog.md) L1：2,3,4(schema),5,6,7,8,9,10,19,21,24 |

---

## 0. 用户价值

- **谁用：** 执业律师（间接：L2/L3 都读这些表）
- **痛点：** 对象被 Session JSONL / 四块 JSON / 文件笔记冒充
- **用完后：** 工作库是事实源；Chat 材料默认临时；记忆亲口才进模型；原件在 `materials/original/`

## 0b. 产品经理

- **成功标准：** schema v5 可迁移；建案写入当事人表；Chat 上传不进案卷除非确认；「记住这个」写个人记忆且默认不灌笔记进模型；快照从结构化表重建
- **本层不做：** 办案台完整 UI（L4）、Context Engine 七层（L3/23）、OCR 全自动流水线、向量数值计算、每回合 AgentRun（回合循环属 L3）

## 0c. 架构师

- **事实源：** `work.db` 表 + `materials/original/` 文件
- **派生：** `case_snapshots`、JSON 列、`material_text`
- **索引：** `memories_fts` / `material_text_fts` / `memory_index` / `material_index`
- **缓存目录：** `cache/context|case|legal`（可丢）
- **知识/法规：** `knowledge.db` / `law-corpus` 物理分离
- **Person：** 表是根；启动时从 `identity.yaml` 迁入，prompt 读 Person
- **笔记：** 文件笔记默认不进模型

## 0d. 代码面清单

| 面 | 必须动 | 证据 |
|----|--------|------|
| schema v5 | Case 证据/依据/策略/沟通、Material version/text/chunk/index、object_rel、org、FTS、FS 目录 | 做成 `db.rs` migrate_v5 |
| 事实源切换 | 建案写 parties 表；state 双写后 rebuild snapshot；快照读表 | 做成 |
| 材料目录 | original/extracted；ingest 写数据根+工作区镜像 | 做成 |
| 记忆 | FTS；亲口/决策进上下文；笔记不灌模型；记住这个 | 做成 |
| 核对 | cargo test -p hermes-work | 15 通过 |

---

## 2. 实施

schema v5 补齐第 196/209 页缺表；存储目录按第 192 页；Person/Memory 切到表；Chat 材料临时 + 记住这个。

## 3. 测试

- `cargo test -p hermes-work` 15 通过（含 `l1_full_contract_no_omissions`）
- `cargo check -p hermes-gui`
- GUI 桌面路径请用户点：上传临时 → 归入本案 / 记住这个

## 4. 本轮补齐（主路径）

- 案件保存 `replace_case_workspace`：表为准，删除会从表里删；JSON 派生
- 阶段可写；决定 `正文 | 原因`；任务可带 kind
- 写入 Decision 同时写 `case_decision` 记忆
- 归入本案写 `case_evidence`
- 主回合结束后写 AgentRun（材料/工具/结果）
- 解析文本切 `material_chunks`；同名新 hash 接版本链
- 「确认为可复用知识」才进 knowledge.db 并 `knowledge_links`
- 不再自动创建 `identity.yaml`

## 5. 仍属后续层（不是本层缩小）

- 办案台打开先看状态的完整工作台（条目 4 UI / L4）
- Context Engine L0–L6 按任务装配（23 / L2）
- 向量 embedding 数值计算
- 判决 structured_json 解析器
- Agent 自动提示「这份材料像是某案」（偏 L3）

Agent 不得自标已验收。
