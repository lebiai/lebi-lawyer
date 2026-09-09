# 变更记录：案件对象 + 材料归属

| 字段 | 内容 |
|------|------|
| **编号** | `20260905-work-spine-case-material` |
| **日期** | 2026-09-05 |
| **状态** | **已验收** |
| **负责人** | Agent |
| **关联** | [`20260905-work-spine`](./20260905-work-spine.md)；规格 [`../spec/work-spine.md`](../spec/work-spine.md) 第 2 刀 |

---

## 0. 用户价值

- **谁用：** 执业律师
- **痛点：** 材料是全局网盘；没有案件对象，只能把聊天当案子
- **用完后：** 可以新建案件；材料默认跟着当前工作/案件；旧上传进「未归类」
- **好用性：** 不需要终端；新建案件一步；不强迫每件工作都建案件

---

## 0b. 产品经理

- **场景：** 张某劳动争议要连续几天干活；合同不能出现在李某的案子里
- **路径：**
  - 改前：uploads 平铺；工作记录=聊天
  - 改后：新建案件=Case+第一件 Work；上传进 Material 挂当前 Work（有案则双挂）；材料面板默认当前工作/案件/未归类
- **成功标准：**
  1. 能新建案件并在里面提问
  2. 工作可挂到已有案件 / 转为案件
  3. 案件 A 的材料默认不出现在案件 B
  4. 旧 `uploads/` 在未归类里找得到
- **不做：** OCR、知识图谱、回写状态（第 3 刀）、法规上云、十种 Role 全做

---

## 0c. 架构师

- **根因：** File ≠ Material；Case 不存在
- **默认路径：** `work.db` 增加 cases/materials；新文件写入 `materials/{id}/`；同 hash 引用不复制
- **边界：** 仍不改 `hermes-turn`；Session 仍是转录
- **防复发：** 新上传不再写入 `uploads/`；context 不再把 uploads 当唯一材料根
- **非补丁：** 一级对象落地，不是给文件夹改名

---

## 0d. 代码面清单

| 面 | 必须动 | 证据 |
|----|--------|------|
| 领域 | `hermes-work` schema v2：cases/materials/links | 做成 |
| 命令 | `commands/case.rs` `commands/material.rs`；chat 上传走 ingest | 做成 |
| 导出 | 导出 Word 登记 agent_output 材料 | 做成 |
| 对端 | invoke + 类型 + caseStore | 做成 |
| UI | 新建案件、挂案、CaseStrip、CaseWorkspace、FilePanel 分栏 | 做成 |
| 旧路径 | 新代码不写 `uploads/`；迁旧文件到未归类 | 做成 |
| 提示 | `context.rs` 材料路径 | 做成 |
| UI 零件 | PageHeader / Button / Field / EmptyState | 做成 |
| 核对 | cargo test hermes-work 6 通过；npm run build | 做成 |

---

## 1. 方案

- **目标：** Case 与 Material 成为一级对象并接到律师路径
- **范围：** 第 2 刀。回写 state_json 本刀只建空对象
- **方案确认：** 对照 work-spine · 2026-09-05

---

## 2. 实施

- **实际改动摘要：** Case/Material 入 `work.db`；新上传写入 `materials/{id}/` 并按 hash 去重；材料面板默认当前工作/案件/未归类；首页可新建案件；对话顶栏可转为/挂到案件。
- **代码面清单对照：** 做成 9 / 未做 0（第 2 刀范围内）
- **偏离方案处：** 导出 Word 仍先落到 `documents/generated/`，同时登记 Material（无 session 时进未归类）。

---

## 3. 测试

| # | 用例 | 期望 | 结果 |
|---|------|------|------|
| 1 | hash 去重 | 同一文件两次上传仍一条 Material、两条链接 | 通过 | crate 单测 |
| 2 | 案件隔离 | 案 A 材料不出现在案 B 列表 | 通过 | crate 单测 |
| 3 | 未归类迁移 | uploads 文件可列出 | 通过 | crate 单测 |
| 4 | 新建案件 | 打开即有案件条 | 通过 | 用户验收 |

---

## 4. 验收

- **验收人：** 用户
- **验收日期：** 2026-09-05
- **结论：** ☑ 通过
- **遗留：** 无（第 3 刀另见 writeback 台账，同日验收）
