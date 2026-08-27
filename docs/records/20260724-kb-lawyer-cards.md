# 变更记录：知识库 = 办案可复用卡片（非流水账）

| 字段 | 内容 |
|------|------|
| **编号** | `20260724-kb-lawyer-cards` |
| **日期** | 2026-07-24 |
| **状态** | 已验收 |
| **关联** | 用户确认：入库核心是未来办案能参考、用得上 |

---

## 0. 用户价值

律师半年后仍能用要旨/规则句/攻防要点写备忘录或检索类案，而不是打开一堆分析流水账。

---

## 0b. 产品经理

- **路径：** 分析完成 → 预览「判例卡片 / 规则 / 策略」→ 改要旨与正文 → 勾选保存  
- **成功标准：** 卡片结构含【裁判要旨】【可引用规则】；预览可改正文；检索回传正文片段  
- **不做：** 不上云；不自动写；不存完整 11 维原文  

---

## 0c. 架构师

- **根因：** 原沉淀 = 字段拼接 +「见会话」，检索只回一行 summary  
- **默认路径：** `build_persist_drafts` 蒸馏 holding/facts/rules/strategy；search 返回 800 字正文  
- **契约：** P0 入库核心价值表  

---

## 2. 实施

- `PRODUCT_PRINCIPLES` / `DEVELOPMENT_RULES`  
- `knowledge.rs` GUI 沉淀蒸馏  
- `MessageBubble` 预览可改 summary + content  
- `hermes-tools` knowledge_search 回传加厚  

---

## 3–4. 测试

| # | 结果 |
|---|------|
| `lawyer_cards_have_holding_not_session_pointer` | 通过 |
| hermes-gui 全单测 9 | 通过 |
| npm run build | 通过 |

**验收：** 卡片含【裁判要旨】/【可引用规则】；禁止「完整分析见会话」。  
