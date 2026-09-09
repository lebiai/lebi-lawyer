# 变更记录：圆角方环 + AI 正文左对齐铺开

| 字段 | 内容 |
|------|------|
| **编号** | `20260828-logo-square-ring-message-align` |
| **日期** | 2026-08-28 |
| **状态** | 待验收 |
| **负责人** | Agent |

---

## 0. 用户价值

Logo 进度贴合图标外形、更易看见；报告贴左铺开，不再缩在中间窄栏。

## 0b. 产品经理

- 环：圆 → 与 Logo 相同的圆角方框，描边加粗
- AI 消息：去掉 `mx-auto` 居中窄列，正文左对齐用满阅读区

## 0c. 架构师

环用圆角矩形 path + `pathLength`/`strokeDasharray`，与圆形 dash 同一套 `remainingRatio`。消息列与输入条同一左对齐阅读面。

## 0d. 代码面

| 面 | 必须动 |
|----|--------|
| UI | `BrandMark.tsx`；`ChatView.tsx` / `InputArea.tsx` 去居中 |
