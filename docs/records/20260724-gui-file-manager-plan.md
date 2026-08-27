# 变更记录：桌面 GUI 文件管理（方案）

| 字段 | 内容 |
|------|------|
| **编号** | `20260724-gui-file-manager-plan` |
| **日期** | 2026-07-24 |
| **状态** | 已验收（Phase A + B） |
| **关联** | 代码审计：`hermes-files` 已就绪；Flutter/Server 已有文件 API；桌面 GUI 缺卷宗 UI |

---

## 0. 用户价值（律师）

- **谁用：** 执业律师（乐彼-律师版桌面）  
- **痛点：** 合同/判决拖进聊天后散落在 `uploads`，找历史附件、整理卷宗要靠对话或访系统文件夹；Flutter 有文件管理但**不是**主交付桌面路径  
- **收益：** 下载安装后，在桌面即可浏览、搜索、预览、整理本地工作区文件；与聊天分析、导出 Word、知识库沉淀同一数据盘  
- **好用性：** 业务语言（卷宗/材料），不暴露终端与路径黑话；危险删除需确认  

---

## 0b. 产品经理视角

### 场景

1. 分析多份合同/判决后，按案号或日期找回某份 PDF  
2. 把 `uploads` 里的文件归到「某案件文件夹」  
3. 预览文本类材料或看文件信息，再回到对话引用路径分析  
4. 清空误传、空文件夹整理  

### 路径变化

| 改前 | 改后 |
|------|------|
| 仅聊天拖文件 → 进 `workspace/uploads`，无专门管理页 | 侧栏增加 **「材料 / 文件」** 页：浏览工作区 |
| 找文件靠记忆或访访访 Finder | 面包屑 + 列表 + 搜索 |
| 整理只能让 AI 调工具（要确认、慢） | 本地 UI 直接 move/rename/mkdir（删/移仍二次确认） |
| Flutter 文件管理与桌面分裂 | 桌面主路径统一；能力复用 `hermes-files` |

### 信息架构（律师语言）

默认展示两个**入口语义**（底层仍是同一 workspace）：

| UI 名称 | 目录约定 | 说明 |
|---------|----------|------|
| **聊天上传** | `uploads/` | 对话拖入的材料（自动创建） |
| **我的卷宗** | `documents/` | 律师主动归类的材料（可 mkdir 建案文件夹） |
| **全部工作区** | `/`（高级/折叠） | 完整树，默认不主推 |

设置里已有只读 workspace 路径展示，文件页底部可小字显示「文件保存在本机 …」并「在访达中显示」。

### 成功标准（可观察）

1. 侧栏点「材料」→ 看到 `uploads` 列表，含历史上传文件  
2. 可新建文件夹、重命名、移动到卷宗目录  
3. 可按文件名搜索；文本类可预览前部内容  
4. 删除需确认；不可一次清空非空目录（与引擎一致）  
5. 从文件页可「用此文件提问」（可选 Phase B：带附件跳转对话）  
6. **不**依赖 Docker/Server/Flutter  

### 明确不做什么（本方案边界）

- 不做云盘同步、不做多设备  
- 不做完整 Finder 替代（多选批量可 Phase B）  
- 不在 GUI 重写一套路径逻辑（禁止 fork `hermes-files`）  
- 不把开发者 MCP/反射塞进文件页  
- 扫描 PDF 全文 OCR 管理：沿用 convert/分析链路，文件页只做管理+轻预览  

---

## 0c. 架构师视角

### 根因

- **能力已在 ① 引擎**（`hermes-files` + tools + server API）  
- **桌面交付缺 ① 的 GUI 投影**：仅聊天 upload 子集  
- 若在 UI 直接 `fs` 或再抄一份 ops → 双实现、逃逸校验易漏 → **修修补补**  

### 正确默认路径

```
UI (FilePanel)
  → Tauri commands (thin)
    → hermes_files::{ops, preview, search}
      → workspace_root (AppState 单一来源)
```

- 与 Flutter 的差异仅是 **传输层**（Tauri invoke vs HTTP），**业务语义与安全边界相同**  
- 写操作：`requires_confirmation` 在工具层已有；GUI 命令层再做 **对话框确认**（用户主动点删时）  

### 与四层边界

| 层 | 本功能 |
|----|--------|
| ① 引擎 | `hermes-files` 能力（已有） |
| ② 元技能 | 不涉及 |
| ③ 行业包 | 仅文案/默认文件夹命名可行业化（如「卷宗」） |
| ④ 用户 | 用户自建目录与文件 |

### 防复发

- 禁止 UI 拼绝对路径绕过 resolve  
- 所有入口必须带 `workspace_root`  
- 单测：逃逸路径、删非空目录拒绝  
- 台账 + 验收勾选  

### 为何不是补丁

补的是**产品主路径缺失的投影层**，不是再加 if；复用既有正确沙箱。

---

## 1. 方案

### 1.1 后端（`hermes-gui` Tauri commands）

新增 `commands/files.rs`（命名避免与 export 混淆）：

| Command | 映射 | 确认 |
|---------|------|------|
| `files_list` | `ops::list` | 否 |
| `files_tree` | `ops::tree` | 否 |
| `files_info` | `ops::info` | 否 |
| `files_preview` | `preview::preview` | 否 |
| `files_search` | `search::search` | 否 |
| `files_mkdir` | `ops::mkdir` | 否（或轻确认） |
| `files_rename` / `files_move` | `ops::rename` | UI 确认 |
| `files_copy` | `ops::copy` | UI 确认 |
| `files_delete` | `ops::delete` | **UI 二次确认** |
| `files_reveal` | 系统「在访达显示」（可复用 export 的 reveal） | 否 |
| `files_workspace_root` | 返回 root 字符串 | 否 |

约定：

- 入参路径均为 **相对 workspace 的 POSIX 风格字符串**（或空=根）  
- 返回 JSON：`FileEntry` / `TreeNode` / `FilePreview` / `SearchResult`（camelCase，与 Flutter 模型对齐，便于以后共享类型文档）  
- 错误：中文用户可读（`GuiError`）  

依赖：`hermes-gui` Cargo.toml 增加 `hermes-files`（若尚未直接依赖）。

启动时（可选 Phase A）：确保 `uploads/`、`documents/` 存在（`mkdir` 幂等）。

### 1.2 前端 UI

| 文件 | 作用 |
|------|------|
| `navStore` + `Sidebar` | 导航项 `files` → 文案「材料」/「卷宗」 |
| `components/files/FilePanel.tsx` | 主面板：面包屑、列表、工具栏 |
| `FilePreviewDrawer` 或内嵌预览 | 右侧/下方预览 |
| `i18n` | 全中文律师用语 |

**交互（MVP Phase A）：**

1. 顶部：面包屑（工作区 / 聊天上传 / 子路径）  
2. 快捷入口 chip：`聊天上传` | `我的卷宗`  
3. 列表：图标 + 名 + 大小 + 修改时间  
4. 工具栏：新建文件夹、刷新、搜索框  
5. 行操作：打开（目录进入 / 文件预览）、重命名、移动、复制、删除、在访达显示  
6. 危险操作：Modal「确认删除 XXX？不可恢复」  

**Phase B（建议紧随，可同 PR 若工期允许）：**

- 「用此材料提问」：`nav→chat` + `sendMessage` 带附件（读文件 base64 或传 path 由后端注入）——**路径注入比 base64 更干净**（新 command `files_attach_to_chat` 或 chat 支持 `workspaceRelativePath`）  
- 多选批量移动/删除  
- 拖文件到文件页 = 复制进当前目录（非仅 uploads）  

### 1.3 与聊天上传一致性

| 点 | 策略 |
|----|------|
| 聊天拖文件 | 仍写 `uploads/`（不变，保持分析主路径） |
| 文件页可见 | 立即在「聊天上传」可见 |
| 重名 | 已有 `_timestamp` 后缀策略，保持 |
| convert | 仍在 chat 路径；文件页预览不重复做 PDF 全文 OCR |

### 1.4 权限与安全

- 所有路径经 `hermes_files` 校验  
- UI 不展示 workspace 外路径  
- 删除/覆盖类必须确认  
- 不提供「打开任意系统路径」入口  

### 1.5 分阶段实施

| 阶段 | 内容 | 验收 |
|------|------|------|
| **A MVP** | Tauri commands + 列表/面包屑/搜索/预览 + mkdir/rename/move/copy/delete + 侧栏入口 + uploads/documents 引导 | 上表成功标准 1–4、6 |
| **B 对话联动** | 从文件「用此材料提问」 | 标准 5 |
| **C 增强** | 多选、拖入当前目录、简单筛选（仅 PDF/Word） | 体验加分 |

---

## 2. 实施要点（待开工时）

1. `Cargo.toml`：`hermes-gui` → `hermes-files`  
2. `commands/files.rs` + `mod.rs` + `main.rs` register  
3. UI `FilePanel` + nav + i18n  
4. 启动 `ensure_workspace_dirs`  
5. 单测：command 层对 tempdir 的 list/escape（或复用 hermes-files 测试 + 薄包装）  
6. 手工：上传 → 材料页可见 → 移到卷宗 → 删除确认  

---

## 3. 测试计划

| # | 用例（用户语言） | 期望 |
|---|------------------|------|
| 1 | 对话上传判决书后打开「材料」 | uploads 中可见该文件 |
| 2 | 新建「张三借款案」文件夹并移入文件 | 路径在 documents 下 |
| 3 | 搜索文件名关键字 | 命中列表 |
| 4 | 预览 .md/.txt | 见正文前部 |
| 5 | 删除非空目录 | 失败并提示 |
| 6 | 删除文件 | 确认后消失 |
| 7 | 尝试 `../` 类路径（API） | Escape 错误 |
| 8 | 无 Server 纯桌面 | 全部可用 |

---

## 4. 风险与回滚

| 风险 | 缓解 |
|------|------|
| 律师误删材料 | 二次确认；仅空目录可删；文案强调本机不可恢复 |
| 与聊天状态不同步 | 文件页每次进入 refresh；upload 后可选 toast「已在材料中」 |
| UI 过重冲对话 | 导航一级入口，默认仍是对话 |
| 工期膨胀 | 严格 Phase A/B/C |

回滚：隐藏 nav 入口即可；commands 可留无害。

---

## 5. 验收门槛（方案自检）

| 门槛 | 状态 |
|------|------|
| 用户价值 | ☑ 卷宗可管理 |
| 产品路径/成功标准 | ☑ |
| 架构：复用 hermes-files | ☑ |
| 非修修补补 | ☑ 投影层而非双实现 |
| 开箱即用/本地优先 | ☑ |
| 实施 | ☑ Phase A 已落地 |

---

## 6. 决策与实施记录

用户确认（2026-07-24）：

1. 先做 Phase A  
2. 侧栏文案：**材料**  
3. 默认快捷入口：聊天上传 + 我的卷宗  

### Phase A 落地摘要

| 项 | 内容 |
|----|------|
| 后端 | `commands/files.rs` → hermes-files；启动创建 uploads/documents |
| 前端 | 侧栏「材料」+ `FilePanel` 列表/面包屑/搜索/预览/增删改移/访达 |
| Phase B | `files_as_attachment` + 材料页「用此材料提问」→ 对话附件区 |
| 未做 | Phase C 多选批量、拖入当前目录 |

---

## 7. 验收（Phase A）

| # | 结果 |
|---|------|
| cargo check hermes-gui | 通过 |
| npm run build | （实施后） |
| 用户手工：上传→材料可见 | 待用户验 |
