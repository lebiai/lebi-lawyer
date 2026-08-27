# E4 验收清单 · 采信教训 + 尺度诚实

| 字段 | 内容 |
|------|------|
| **阶段** | E4 |
| **关联台账** | [`docs/records/20260728-kb-experience-pack-plan.md`](../records/20260728-kb-experience-pack-plan.md) |
| **状态** | **已验收** |
| **验收日期** | 2026-07-30 |
| **验收指令** | 用户「e4 验收」 |

---

## 出口标准（方案锁定）

| 出口 | 律师可感知 | 结果 |
|------|------------|------|
| 有证据事件结构 | 保存后可出现「采信教训」卡 | ☑ |
| 可计数 | 案型包草稿含教训 n= 与样本案号 | ☑ |
| 不替代举证路线 | strategy 仍有完整 proof_plan；evidence 纪律声明 | ☑ |
| 样本不足诚实 | n&lt;3 禁止「通常」文案 | ☑ |
| 尺度样本级 | case 可有【尺度线索】；无则不编统计 | ☑ |
| 用户确认入库 | 仍走预览勾选 | ☑ |
| 用户验收 | 「e4 验收」 | ☑ |

---

## 自动化（验收复跑）

- [x] `experience_ammo` 解析 evidence_events + scale_notes  
- [x] `drafts_from_ammo` 含 evidence 卡（5 卡样例）  
- [x] `hermes-knowledge::evidence` 聚合 + honesty  
- [x] playbook 草稿含【采信教训统计】【尺度线索】  
- [x] `cargo test -p hermes-knowledge` → **10 passed**（2026-07-30）  
- [x] `cargo test -p hermes-gui` → **14 passed**（2026-07-30）  

---

## 用户路径（手测对照）

1. 分析含弹药（含采信教训/尺度）→ 保存到知识库 → 见 evidence 卡  
2. 办案经验库 → 案型经验包预览 → 见教训统计与尺度诚实句  
3. 开「参考经验库」问采信/尺度 → 可命中 evidence；n 少时不说「通常」  

- [x] 用户验收确认  

---

## 明确不做（仍成立）

- 全国司法大数据 / 胜率预测  
- 自动写库  
- 用 evidence 替代 proof_plan 作为主交付  

---

*经验包 E0–E4 主线已收口。后续仅 Backlog（提问收窄、旧卡重存、多人共享等）。*
