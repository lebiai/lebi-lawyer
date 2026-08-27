# 变更记录：知识库进出 Phase B 加固（去重 / 拦自动写 / 关联）

| 字段 | 内容 |
|------|------|
| **编号** | `20260725-kb-phase-b-hardening` |
| **日期** | 2026-07-25 |
| **状态** | **已验收**（用户 2026-07-25 一并验收） |
| **关联** | [20260724-case-analysis-kb-plan](./20260724-case-analysis-kb-plan.md) Phase B 残留 |

---

## 0. 用户价值

- 分析过程中不会偷偷污染知识库  
- 同案再次沉淀会**更新**而非双份垃圾  
- 预览可见「库中已有 · 将更新」  
- 规则卡与判例卡自动关联  

---

## 0b. 产品经理

- **场景：** 深度分析完成 → 保存到知识库 → 同案再分析再存  
- **路径：** 工具层拦截长报告自动 save；界面预览确认；案号去重  
- **成功标准：**  
  1. 默认 allow 列表无 knowledge_save/relate  
  2. 长分析 knowledge_save 被 soft-block  
  3. 同 type+source_ref 第二次写入为更新  
  4. 预览标注 already_exists；toast 提示新增/更新条数  
- **不做：** Phase D review_status、云同步  

---

## 0c. 架构师

- **根因：** save 仍 auto-allow + 工具路径无 upsert；任务态无硬拦  
- **默认路径：** 文书分析 → UI 沉淀；工具 save 仅短卡片且需确认；source_ref 去重  
- **非补丁：** 权限默认 + soft-block + 共享 upsert 语义  

---

## 2. 实施

| 项 | 内容 |
|----|------|
| chat 默认 allow | 去掉 knowledge_save / knowledge_relate |
| knowledge_save | soft-block 长分析；source_ref upsert；requires_confirmation |
| knowledge_relate | requires_confirmation |
| preview_case_persist | already_exists 标注 |
| commit | 新增/更新计数；strategy↔case 关联 |
| MessageBubble | toast + 将更新徽章 |
| context 纪律 | 强化 UI 沉淀路径 |

---

## 3. 测试

| # | 结果 |
|---|------|
| lawyer_cards 单测 | 通过 |
| analysis_dump soft-block 单测 | 通过 |
| cargo check + npm build | 通过 |
| 手工：同案二次沉淀显示更新 | 待用户 |

---

## 4. 验收

待用户：分析中不自动入库；点保存预览；二次保存显示更新。
