# 变更与验收记录

本目录是**唯一**的变更过程台账（位于 `docs/records/`，不在仓库根目录）。

每做一次有用户可见影响（或架构/打包/共识）的修改，必须有一份记录走完：

```
方案 → 实施 → 测试 → 验收
```

未写记录、未验收通过 → **视为未完成，不得当作交付。**

模板：[`_TEMPLATE.md`](./_TEMPLATE.md)  
规则全文：[`../../DEVELOPMENT_RULES.md`](../../DEVELOPMENT_RULES.md)（§变更流程）  
Agent 约束：[`../../AGENTS.md`](../../AGENTS.md)  
文档目录约定：[`../README.md`](../README.md)

---

## 命名

```
docs/records/YYYYMMDD-短横线-英文或拼音-slug.md
```

示例：`20260724-export-docx.md`、`20260724-docs-folder-only.md`

---

## 索引（新记录加一行，最新在上）

| 编号 | 标题 | 状态 | 日期 |
|------|------|------|------|
| [20260907-pack-c-experience](./20260907-pack-c-experience.md) | 包 C 经验闭环 | **待验收** | 2026-09-07 |
| [20260907-pack-b-findable](./20260907-pack-b-findable.md) | 包 B 律师找得到 | **已验收** | 2026-09-07 |
| [20260907-pack-a-data-honest](./20260907-pack-a-data-honest.md) | 包 A 数据诚实 | **已验收** | 2026-09-07 |
| [20260907-full-project-scan](./20260907-full-project-scan.md) | 全盘扫描（不改代码） | **待确认** | 2026-09-07 |
| [20260907-case-entry-time](./20260907-case-entry-time.md) | 案件内容记录进入时间 | **待验收** | 2026-09-07 |
| [20260907-today-no-scenes](./20260907-today-no-scenes.md) | 今天的工作留侧栏、去掉场景卡 | **待验收** | 2026-09-07 |
| [20260907-lawyer-says-it-writes](./20260907-lawyer-says-it-writes.md) | 律师怎么定性就怎么写 | **待验收** | 2026-09-07 |
| [20260907-case-start-work](./20260907-case-start-work.md) | 案件页开始工作即归本案 | **待验收** | 2026-09-07 |
| [20260907-case-tab-visual](./20260907-case-tab-visual.md) | 案件各栏做成卷宗页面 | **待验收** | 2026-09-07 |
| [20260907-case-tabs](./20260907-case-tabs.md) | 案件页是 Tab，不是左右栏 | **待验收** | 2026-09-07 |
| [20260907-case-two-pane](./20260907-case-two-pane.md) | 打开案件 = 左边状态、右边干活 | **已否决（布局）** | 2026-09-07 |
| [20260907-case-board-not-form](./20260907-case-board-not-form.md) | 案件是看板，不是填表 | **待验收** | 2026-09-07 |
| [20260907-person-not-a-form](./20260907-person-not-a-form.md) | 这个律师不是律师来填的表 | **待验收** | 2026-09-07 |
| [20260907-l1-remaining-five](./20260907-l1-remaining-five.md) | L1 剩余五条一次做完 | **待验收** | 2026-09-07 |
| [20260907-output-on-done](./20260907-output-on-done.md) | 完成工作即写入成果对象 | **待验收** | 2026-09-07 |
| [20260907-person-table-sot](./20260907-person-table-sot.md) | 这个律师只活在 persons 表 | **待验收** | 2026-09-07 |
| [20260907-case-workspace-tables](./20260907-case-workspace-tables.md) | 案件页只读写域表 | **待验收** | 2026-09-07 |
| [20260906-l1-domain-storage](./20260906-l1-domain-storage.md) | L1 对象与存储（领域事实源） | **待验收** | 2026-09-06 |
| [20260906-full-backlog-no-shrink](./20260906-full-backlog-no-shrink.md) | 2.0 完整清单入库（禁止缩小） | **已验收** | 2026-09-06 |
| [20260906-close-loop](./20260906-close-loop.md) | 交差闭环：归档落到工作 · 完成回今天 | **待验收** | 2026-09-06 |
| [20260906-scene-as-work](./20260906-scene-as-work.md) | 点场景 = 开一件有类型的工作 | **待验收** | 2026-09-06 |
| [20260906-ia-skeleton](./20260906-ia-skeleton.md) | 操作骨架：名单不重复 · 案件进页 · 黑话收敛 | **已验收** | 2026-09-06 |
| [20260905-materials-follow-context](./20260905-materials-follow-context.md) | 材料跟着当前工作/案件走 | **已验收** | 2026-09-06 |
| [20260905-work-spine-writeback](./20260905-work-spine-writeback.md) | 脊柱第 3 刀：案件状态回写 | **已验收** | 2026-09-05 |
| [20260905-work-spine-case-material](./20260905-work-spine-case-material.md) | 脊柱第 2 刀：案件 + 材料归属 | **已验收** | 2026-09-05 |
| [20260905-work-spine](./20260905-work-spine.md) | 工作脊柱：Work 成为第一公民 | **已验收** | 2026-09-05 |
| [20260828-logo-square-ring-message-align](./20260828-logo-square-ring-message-align.md) | 圆角方环 + AI 正文左对齐铺开 | **待验收** | 2026-08-28 |
| [20260828-settings-logo-ring-shell](./20260828-settings-logo-ring-shell.md) | Logo 授权环 · 设置左对齐收起 · 去掉 AI 外框 | **待验收** | 2026-08-28 |
| [20260828-settings-deepseek-pack](./20260828-settings-deepseek-pack.md) | 安装包英文名 / 法规库必装 / DeepSeek / 设置重整 | **待验收** | 2026-08-28 |
| [20260827-license-key-release](./20260827-license-key-release.md) | API Key / 授权码 / 发布与升级 | **待验收** | 2026-08-27 |
| [20260827-process-display-name](./20260827-process-display-name.md) | 进程/程序坞显示名：乐彼AI-超级律师 | **已验收** | 2026-08-27 |
| [20260827-workbench-ia-polish](./20260827-workbench-ia-polish.md) | 今日/历史记录、消息时间、设置整页等 | **已验收** | 2026-08-27 |
| [20260827-refkb-and-confirm](./20260827-refkb-and-confirm.md) | 经验库开关可见 + 确认框律师话术 | **待验收** | 2026-08-27 |
| [20260827-unread-attachment](./20260827-unread-attachment.md) | 正文未读到时必须说清楚 | **已验收** | 2026-08-27 |
| [20260827-persist-all-work](./20260827-persist-all-work.md) | 五类日常工作都能入库 | **已验收** | 2026-08-27 |
| [20260827-scene-template-start](./20260827-scene-template-start.md) | 场景与模板真正开工 | **已验收** | 2026-08-27 |
| [20260827-workbench-split](./20260827-workbench-split.md) | 对话与辅面板同屏 + 用材料提问挂案 | **已验收** | 2026-08-27 |
| [20260827-work-record-title-display](./20260827-work-record-title-display.md) | 工作记录可读提问 + 可命名 | **已验收** | 2026-08-27 |
| [20260827-visual-drawer-panels](./20260827-visual-drawer-panels.md) | 视觉第三刀：辅面板 token/零件 | **待验收** | 2026-08-27 |
| [20260827-visual-reading-surface](./20260827-visual-reading-surface.md) | 视觉第二刀：阅读面（笔记+文书+办结） | **待验收** | 2026-08-27 |
| [20260827-visual-modern-firm](./20260827-visual-modern-firm.md) | 视觉第一刀：现代律所（token/壳/欢迎） | **待验收** | 2026-08-27 |
| [20260827-product-name](./20260827-product-name.md) | 产品名：乐彼AI-超级律师 / LEBI-superlawyer | **待验收** | 2026-08-27 |
| [20260827-product-positioning](./20260827-product-positioning.md) | 权威文档：工作搭子定位（P0 v0.9） | **待验收** | 2026-08-27 |
| [20260826-coding-complete-gates](./20260826-coding-complete-gates.md) | 写代码完成闸 + UI 零件 | **待验收** | 2026-08-26 |
| [20260826-source-quiet-history](./20260826-source-quiet-history.md) | 来源角标收敛 + 历史消息可读 | **待验收** | 2026-08-26 |
| [20260824-source-inline](./20260824-source-inline.md) | 来源按句高亮（S0 加深） | **待验收** | 2026-08-24 |
| [20260824-source-honesty](./20260824-source-honesty.md) | 来源诚实 S0 + 导出 Word 对齐 P0 + 文档卫生 | **待验收** | 2026-08-24 |
| [20260731-marketing-skills-plan](./20260731-marketing-skills-plan.md) | 营销向技能包（公众号/短视频/抓取/提示词/视频） | **M0 待验收** | 2026-07-31 |
| [20260731-project-reframe](./20260731-project-reframe.md) | 项目重新梳理 · 全景地图 | **已验收**（文档） | 2026-07-31 |
| [20260730-lawyer-ux-mainpath](./20260730-lawyer-ux-mainpath.md) | 律师主路径体验：完整报告·文末操作·入库/经验库·提问引导 | **U1–U5 已验收** | 2026-07-30 |
| [20260728-kb-experience-pack-plan](./20260728-kb-experience-pack-plan.md) | 办案经验包·E0–E4 证据/尺度 | **E0–E4 已验收** | 2026-07-30 |
| [20260725-law-corpus-kb-plan](./20260725-law-corpus-kb-plan.md) | 内嵌法规库：A–D 语料/引擎/打包/体验 | **A/B/C/D 已通过 · 待用户验收** | 2026-07-25 |
| [20260725-developer-logging](./20260725-developer-logging.md) | 开发者完整步骤日志 | **已验收** | 2026-07-25 |
| [20260725-tool-arg-truncation](./20260725-tool-arg-truncation.md) | 工具参数截断修复（模板生成） | **已验收** | 2026-07-25 |
| [20260725-permissions-and-history-process](./20260725-permissions-and-history-process.md) | 权限默认放行 + 历史过程假 loading | **已验收** | 2026-07-25 |
| [20260725-ai-output-shell](./20260725-ai-output-shell.md) | AI 输出壳 P0：阅读区·过程折叠·交付物 | **已验收** | 2026-07-25 |
| [20260725-template-slots-and-short-reply](./20260725-template-slots-and-short-reply.md) | 模板空栏展示 + 短回复 + 默认打开 | **已验收** | 2026-07-25 |
| [20260725-template-form-fill](./20260725-template-form-fill.md) | 模板库表单填入（会议纪要栏位） | **已验收** | 2026-07-25 |
| [20260725-template-library-closeout](./20260725-template-library-closeout.md) | 模板库 P0 收尾 | **已验收** | 2026-07-25 |
| [20260725-export-docx-mainpath](./20260725-export-docx-mainpath.md) | 导出 Word 主路径加固 | **已验收** | 2026-07-25 |
| [20260725-gui-p1b-panel-switch-plan](./20260725-gui-p1b-panel-switch-plan.md) | GUI P1b：辅面板右抽屉（B1） | **已验收** | 2026-07-25 |
| [20260725-gui-p1a-nav-session](./20260725-gui-p1a-nav-session.md) | GUI P1a：导航命名 + 会话 ⋯ 菜单 | **已验收** | 2026-07-25 |
| [20260725-gui-shell-ia](./20260725-gui-shell-ia.md) | GUI 壳层：会话可达·顶栏标题·空白态统一 | **已验收** | 2026-07-25 |
| [20260725-new-chat-draft-session](./20260725-new-chat-draft-session.md) | 新建对话：草稿态 + 首条才落盘 | **已验收** | 2026-07-25 |
| [20260725-floating-composer-toast](./20260725-floating-composer-toast.md) | 悬浮 Composer + 附件卡片 + 全局 Toast | **已验收** | 2026-07-25 |
| [20260725-kb-phase-b-hardening](./20260725-kb-phase-b-hardening.md) | 知识库 Phase B：去重/拦自动写/关联 | **已验收** | 2026-07-25 |
| [20260725-materials-dialog-fix](./20260725-materials-dialog-fix.md) | 材料页：自有对话框 + 上传（修 prompt 失效） | **已验收** | 2026-07-25 |
| [20260725-code-hygiene-rule](./20260725-code-hygiene-rule.md) | 权威文档：代码高效/无冗余/改完即清旧（P0 第九条） | 已验收 | 2026-07-25 |
| [20260725-user-file-templates-p0](./20260725-user-file-templates-p0.md) | 用户 Word/Excel 模板库 P0 实施 | **已验收** | 2026-07-25 |
| [20260724-user-file-templates-p0-plan](./20260724-user-file-templates-p0-plan.md) | 用户 Word/Excel 模板库 P0 方案 | **已收口** | 2026-07-24 |
| [20260724-doc-templates](./20260724-doc-templates.md) | Markdown 写作模板（非用户母版主路径） | 已验收 | 2026-07-24 |
| [20260724-gui-file-manager-plan](./20260724-gui-file-manager-plan.md) | 桌面 GUI 文件管理 Phase A+B | 已验收 | 2026-07-24 |
| [20260724-kb-lawyer-cards](./20260724-kb-lawyer-cards.md) | 知识库=办案可复用卡片（非流水账） | 已验收 | 2026-07-24 |
| [20260724-case-analysis-backlog](./20260724-case-analysis-backlog.md) | 裁判文书分析后续任务列表 | 本轮 1–5 已完成 | 2026-07-24 |
| [20260724-case-report-render](./20260724-case-report-render.md) | 长报告分节 + 流式轻量 + 图谱按需 | 已验收 | 2026-07-24 |
| [20260724-case-analysis-kb-phase-a](./20260724-case-analysis-kb-phase-a.md) | 知识库 Phase A：不自动读写 + 确认沉淀 | 已验收 | 2026-07-24 |
| [20260724-case-analysis-kb-plan](./20260724-case-analysis-kb-plan.md) | 裁判文书分析×知识库进出方案 | 实施中 | 2026-07-24 |
| [20260724-skill-page-guide](./20260724-skill-page-guide.md) | 技能页：预装只读 GUIDE / 用户可编辑原文 | 已验收 | 2026-07-24 |
| [20260724-skill-layers](./20260724-skill-layers.md) | 权威文档：技能四层边界（否决系统/律师二分） | 已验收 | 2026-07-24 |
| [20260724-no-patchwork-rule](./20260724-no-patchwork-rule.md) | 权威文档：产品+架构双视角，禁止修修补补 | 已验收 | 2026-07-24 |
| [20260724-gui-white-screen](./20260724-gui-white-screen.md) | 白屏 C2：去掉 5173 devUrl，默认 ui/dist | 已验收 | 2026-07-24 |
| [20260724-gui-runtime-errors](./20260724-gui-runtime-errors.md) | GUI 运行复现与联网搜索错误体验 | 已验收 | 2026-07-24 |
| [20260724-p1-stability-sprint](./20260724-p1-stability-sprint.md) | P1 稳定冲刺（体验/安全/会话列表） | 已验收 | 2026-07-24 |
| [20260724-p0-stability-sprint](./20260724-p0-stability-sprint.md) | P0 稳定冲刺（停止/上传/workspace/上下文/会话） | 已验收 | 2026-07-24 |
| [20260724-stability-audit](./20260724-stability-audit.md) | 全量稳定性与可用性体检（新功能前） | 已验收 | 2026-07-24 |
| [20260724-docs-folder-only](./20260724-docs-folder-only.md) | 非权威文档统一放入 docs/ | 已验收 | 2026-07-24 |
| [20260724-process-and-records](./20260724-process-and-records.md) | 固化变更流程与验收台账 | 已验收 | 2026-07-24 |
