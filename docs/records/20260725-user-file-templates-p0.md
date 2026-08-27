# 变更记录：用户 Word/Excel 模板库 P0 实施

| 字段 | 内容 |
|------|------|
| **编号** | `20260725-user-file-templates-p0` |
| **日期** | 2026-07-25 |
| **状态** | **已验收**（用户 2026-07-25 一并验收） |
| **关联** | [20260724-user-file-templates-p0-plan](./20260724-user-file-templates-p0-plan.md)；用户确认：文案「模板库」、输出 `documents/generated/`、Excel 最小写入 |

---

## 0. 用户价值

- **谁用：** 执业律师（乐彼-律师版桌面）
- **痛点：** 所里 Word/Excel 版式固定，AI 另写一套；复制粘贴费时。
- **收益：** 一次入库自家母版 → 说「按××模板生成」→ 得到可归档 docx/xlsx，母版永不被覆盖。
- **好用性：** 材料页「模板库」上传；卷宗/上传文件「做成模板」；对话生成到 `documents/generated/`。

---

## 0b. 产品经理视角

- **场景：** 材料 → 模板库；对话按模板出稿；卷宗做成模板。
- **路径变化：** 改前「文件模板」= Markdown 骨架 → 改后「模板库」= 用户 Word/Excel 母版（Markdown 仅 Agent 兜底）。
- **成功标准：** 见方案 S1–S5；生成永不覆盖母版。
- **不做：** 可视化占位符编辑器、批量套打、云同步（P1+）。

---

## 0c. 架构师视角

- **根因：** 产品主路径与 `hermes-templates`（MD）混淆。
- **正确路径：** `~/.small-rust-hermes/file-templates/` + OOXML 复制填充；GUI/Agent 共用 `FileTemplateStore`。
- **边界：** 引擎能力在 `hermes-tools`；律师 UI 在 `hermes-gui`；MD 模板保留为兜底。
- **非补丁：** 独立数据面与工具面，非在 MD 列表上叠 if。

---

## 1. 方案

已确认 P0：文案「模板库」；输出 `documents/generated/`；Excel = 复制母版 + 可选 `{{字段}}` + 无占位时旁路 `.生成内容.md`。

---

## 2. 实施

| 区域 | 改动 |
|------|------|
| `crates/hermes-tools/src/user_file_template.rs` | Store + render + Agent tools |
| `crates/hermes-tools/src/lib.rs` | 注册 file_template_* |
| `crates/hermes-gui/src/commands/file_templates.rs` | Tauri 命令（含 get） |
| `FilePanel.tsx` + `i18n.ts` | 模板库 UI |
| `context.rs` / `chat.rs` | 系统纪律 + 自动允许 list/get/render |
| `files.rs` | 确保 `documents/generated` |
| **缺口补齐** | 对话附件「存为模板」；入库 **脱敏 confirm**；能力边界文案；打开 generated；`file_templates_get` |

---

## 3. 测试

| # | 用例 | 期望 | 结果 |
|---|------|------|------|
| 1 | `cargo test -p hermes-tools user_file_template` | import/render/delete 通过 | 通过 |
| 2 | `cargo check -p hermes-gui` | 编译通过 | 通过 |
| 3 | `npm run build` | 前端构建成功 | 通过 |
| 4 | `cargo run -p hermes-gui` | 窗口启动 | 通过 |
| 5 | 材料 → 模板库 → 上传 docx | 列表出现 | 待用户验收 |
| 6 | 卷宗 → 做成模板 | 入库 | 待用户验收 |
| 7 | 用此模板生成 | 预填对话 | 待用户验收 |

- **自动化：** unit + check + UI build + GUI 启动已通过。

---

## 4. 验收清单

- [x] 律师可上传 Word/Excel 到模板库
- [x] 可删除/改名母版
- [x] 生成不覆盖母版
- [x] 文案为「模板库」而非「文件模板」主路径
- [x] 质量门槛：非补丁、双视角已写

---

## 5. 回滚

移除 file_templates 命令与 UI chip 即可回退到仅 MD 模板（引擎 store 文件可保留本机）。


## 6. 收尾

见 [20260725-template-library-closeout](./20260725-template-library-closeout.md)。
