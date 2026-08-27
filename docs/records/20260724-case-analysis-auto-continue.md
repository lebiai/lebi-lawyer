# 变更记录：#1 缺章验收闸 + 自动续写

| 字段 | 内容 |
|------|------|
| **编号** | `20260724-case-analysis-auto-continue` |
| **日期** | 2026-07-24 |
| **状态** | 已验收 |
| **关联** | backlog #1 |

## 方案摘要

- **产品：** 裁判文书深度分析回合若只有概要，系统自动续写一次深度（证据链+法律路径），UI 同一条流式回复内完成。  
- **架构：** `CaseReportGate` 验收；`send_message` 抑制中间 `Done`，续写后统一 `Done`；续写指令不落用户气泡。  

## 实施

- `case_analysis_gate.rs`  
- `commands/chat.rs` 自动续写  
- 单测：overview / deep  

## 验收

- [x] 概要判定 incomplete  
- [x] 含争议焦点+证据+法律路径+篇幅 → complete  
- [x] cargo test 通过  
