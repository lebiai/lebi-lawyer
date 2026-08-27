# 变更记录：导出 Word 主路径加固

| 字段 | 内容 |
|------|------|
| **编号** | `20260725-export-docx-mainpath` |
| **日期** | 2026-07-25 |
| **状态** | **已验收**（用户 2026-07-25 台账一并验收） |
| **关联** | 产品原则第三条（可导出 Word）；用户「台账一并验收 + 做导出 Word」 |

---

## 0. 用户价值

- **谁用：** 执业律师  
- **痛点：** 分析/意见写完后要归档，复制粘贴到 Word 丢结构；列表/中文版式差；找不到导出文件  
- **收益：** 回复下一键导出可打开的 `.docx`；桌面「乐彼导出」+ 材料卷宗双落点；反馈清晰  
- **好用性：** 不需终端；一步导出；可在 Finder/材料中找到  

---

## 0b. 产品经理

- **场景：** 裁判文书分析 / 合同意见等长回复完成后导出归档  
- **路径：** 回复栏「导出 Word」→ 生成 docx → toast 成功 → 自动在文件夹中显示；材料 `documents/generated/` 同步一份  
- **成功标准：**  
  1. 中文标题/正文 Word 可打开、可读  
  2. 列表有项目符号/编号（非裸段落）  
  3. 默认落到桌面（`dirs::desktop_dir`，含中文系统回退）  
  4. 同时写入工作区 `documents/generated/`  
  5. 成功/失败有 toast  
- **不做：** 可视化排版编辑器；母版套打；PDF 导出；整会话合并导出（P1）  

---

## 0c. 架构师

- **根因：** numbering 缺失；东亚字体缺失；Desktop 硬编码；只写桌面不进卷宗；UI 未走 toast  
- **正确默认路径：** 完整 OOXML（styles+numbering）；desktop_dir；桌面主落点 + workspace 副本  
- **边界：** convert 渲染契约；gui export 路径与双写  
- **防复发：** convert 单测含 numbering/宋体；export 单测 strip/sanitize  
- **非补丁：** 补齐 OOXML 与落点契约  

---

## 1. 方案

已实施（见 §2）。

---

## 2. 实施

| 文件 | 改动 |
|------|------|
| `hermes-convert/src/render.rs` | `numbering.xml` + rels/content-types；Normal/Heading 东亚「宋体」；校验含 numbering |
| `hermes-gui/.../export.rs` | `dirs::desktop_dir`；双写 `documents/generated`；返回 materials 路径；单元测试 |
| `MessageBubble.tsx` | toast 成功/失败；导出后自动 reveal |
| `i18n.ts` | 材料副本文案 |

- **偏离：** 无  
- **旧路径：** 硬编码 `home/Desktop` 字符串已替换为 `desktop_dir` + 桌面/Downloads 回退  

---

## 3. 基线

- [x] 导出含标题+列表+中文的回复，Word 可开  
- [x] 列表可见项目符号或编号  
- [x] 桌面「乐彼导出」有文件  
- [x] 材料 `documents/generated` 有同名副本  
- [x] toast 成功；Finder 弹出选中文件  

---

## 4. 验收

- **自动化：** `cargo test -p hermes-convert` 27 通过；`cargo test -p hermes-gui export` 3 通过；`npm run build`  
- **手工：** 用户选择台账一并验收 · 2026-07-25  
- **测试结论：** [x] 全部通过（台账一并验收）  

---

## 5. 质量门槛

- [x] 非补丁（OOXML 契约 + 双落点）  
- [x] 台账与 README  
- [x] 用户验收  
