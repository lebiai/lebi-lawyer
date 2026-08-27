# 变更记录：内嵌「法规库」（法条/司法解释/监管）方案与 Phase A

| 字段 | 内容 |
|------|------|
| **编号** | `20260725-law-corpus-kb-plan` |
| **日期** | 2026-07-25 |
| **状态** | **方案已确认 · Phase A/B/C/D 已通过 · 待用户整体验收** |
| **关联** | `知识库/` 国家法律法规数据库批量下载；查询资料能力 |

---

## 0. 用户价值（律师）

- **谁用：** 执业律师  
- **痛点：** 查法条/司法解释切站多；AI 易编造条号；本地无权威底库  
- **收益：** 安装即有可检索「法规库」；对话可引用全称+条号+完整条文；与办案知识库分离  
- **好用性：** 开箱可搜，不配库、不打开终端  

**好用性自检：**

- [x] 不需要终端/技术概念（用户侧）  
- [x] 步骤可感知（搜 → 引用）  
- [x] 不增加无意义噪音（与用户 KB 分开）  
- [x] 高频「查这条」比切网站更快  

---

## 0b. 产品经理

### 已确认决策（2026-07-25 用户）

| # | 决策 |
|---|------|
| 1 | UI 名称：**法规库** |
| 2 | 范围：法律 + 司法解释 + **监管法规**（2 份带上） |
| 3 | 架构：独立只读 corpus + `statute_*` 工具 |
| 4 | 安装包体积：接受增加约几十 MB |
| 5 | **`law_list.json` / local_regulations：不做任何操作** |
| 6 | 地方法规目录为空：本阶段不覆盖 |

### 用户追加四项硬性要求（落地前必须满足）

| # | 要求 | 产品/架构含义 | 验收可观察现象 |
|---|------|---------------|----------------|
| **R1 内容不浪费** | 法规严谨，文档内容不得丢弃 | 入库存**全文**；切条后各条正文拼接覆盖率可度量；禁止为省事截断入库 | 校验报告：全文 char 与条文合计偏差在阈值内；抽样条文与源 docx 一致 |
| **R2 高效** | 检索与打包要快 | 运行期只读预建 SQLite+FTS；不在客户端解 zip/解析 docx；工具限返回条数 | 检索 ms 级可感；安装包无原始 zip |
| **R3 结构化可关联印证** | 能相互关联 | 篇→条层级；解释引用法律的关系边；稳定 id；元数据（文号/日期/分类） | 可从「条」回溯「法」；解释条目可链到相关法律标题 |
| **R4 权威流程不敷衍** | 严格 P0/P1 变更流程 | 方案→实施→测试→验收；双视角；台账；质量门槛；非补丁 | 每阶段有记录与可重复脚本/测试 |

### 资料盘点

| 分类 | 篇数 | 格式 | 备注 |
|------|------|------|------|
| 法律 | 349 | docx 为主 | `_YYYYMMDD` 文件名 |
| 司法解释 | 561 | docx 为主 | 含法释文号 |
| 监管法规 | 2 | docx | 带上 |
| **合计** | **912** | ~26MB 原文 | 已解压至 `_extracted/`（GBK zip 名） |

### 路径变化

- **改前：** 仅有网搜 + 用户办案 KB；无法条底库  
- **改后：** 预装只读法规库 → 对话/技能 `statute_search|get` → 引用完整条文  

### 成功标准（整体）

1. 新装即可检索民法典等常见法条全文/指定条  
2. 条文内容与源文件一致（抽样+覆盖率）  
3. 与 `knowledge.db` 隔离；升级语料不覆盖用户数据  
4. 关联：条属于法；解释可印证相关法律  

### 不做

- `law_list.json` 任何处理  
- 把 900 部法写入用户 `knowledge.db`  
- AI 无检索背法条  
- 实时立法同步（P0）  

---

## 0c. 架构师

### 根因与正确默认路径

- **根因：** 缺「只读国家规范语料」数据面；用户 KB 模型不适合承载全集与升级。  
- **默认路径：** 构建期 docx→结构化 SQLite；运行期只读 FTS；工具短结果+按需取全文条。  
- **R1：** 存储层禁止截断；展示/工具层可摘要，但 `statute_get` 返回该条**完整**正文。  
- **R2：** 预计算索引；不在运行期解析 Office。  
- **R3：** `laws` + `articles` + `relations`；引用抽取建边。  
- **非补丁：** 新 corpus 模块/工具，不是往 knowledge_save 堆 INSERT。  

### 逻辑模型

```
laws (一篇规范)
  id, category, title, promulgate_date, doc_number, preamble, full_text, source_file, pack_version

articles (一条)
  id, law_id, seq, article_label, content
  FTS(title of law, article_label, content)

relations
  source_id, target_id, relation_type
  — law_has_article
  — cites_law（解释/法文中出现的《…法》等）
```

### 打包

- 产物：`products/law-hermes/data/law-corpus.sqlite` + `MANIFEST.json`  
- 运行：`~/.small-rust-hermes/law-corpus/v{N}/` 首次复制  
- 原始 zip/`_extracted` **不进安装包**  

### 分阶段（严格顺序，不可跳步）

| 阶段 | 内容 | 出口标准 |
|------|------|----------|
| **A 语料工程** | 解压脚本、全文抽取、切条、关联、建库、校验报告 | 报告绿 + 黄金样本 |
| **B 引擎** | 打开 corpus、`statute_*`、allow、context | 单测+工具返回完整条 |
| **C 交付** | 打包、首次部署、版本 | dmg 路径可检索 |
| **D 体验** | 引用卡片、法规库浏览 UI | 律师路径验收 |

**Phase A/B/C/D 均已完成；待安装包路径用户手测验收。**

---

## 1. 方案确认

- [x] 用户确认命名/范围/架构/体积 · 2026-07-25  
- [x] 四项硬性要求写入契约  
- [x] `law_list.json` 排除  
- [x] 对照 P0 本地优先、开箱、行业深度  

---

## 2. 实施

### Phase A · 语料（已完成）

| 路径 | 说明 |
|------|------|
| `scripts/build-law-corpus.py` | 全文抽取、切条、关联、FTS、门槛报告 |
| `products/law-hermes/data/law-corpus.sqlite` | 只读语料库（~72MB） |
| `products/law-hermes/data/MANIFEST.json` | 篇数/覆盖率/gates/抽样 |
| `.gitignore` | 忽略 `_extracted` 与 zip 中间态 |

| 指标 | 值 |
|------|-----|
| laws | 912（law 349 / interpretation 561 / regulation 2） |
| articles | 30 409 |
| law_has_article | 30 409（= articles） |
| cites_law 边 | 1 270（未解析引用 452，可后续加强） |
| extract_errors | **0** |
| 覆盖率 mean/min | **1.0 / 1.0**（R1 通过） |
| gates_pass | **true** |

### Phase B · 引擎（已完成 · 2026-07-25）

| 路径 | 说明 |
|------|------|
| `crates/hermes-law-corpus/` | 只读打开、FTS+LIKE 检索、按 id/法名+条号取全文、版本化部署 |
| `crates/hermes-tools/src/statute.rs` | `statute_search` / `statute_get` |
| `crates/hermes-tools` BuiltinToolHost | `with_law_corpus` 注册 |
| `crates/hermes-gui/src/state.rs` | 启动 `ensure_deployed` → `~/.small-rust-hermes/law-corpus/v…/` |
| `crates/hermes-gui/src/commands/chat.rs` | 默认 allow `statute_search`/`statute_get` |
| `crates/hermes-gui/src/context.rs` | 系统提示：查法条走法规库；与 knowledge_* 分离 |
| `ui/.../toolLabels.ts` | 检索法规库 / 读取法条全文 |

**部署策略：**

- 源：编译期 `LAW_CORPUS_SQLITE`（monorepo）、`HERMES_LAW_CORPUS`、或可执行文件旁 `resources/law-corpus.sqlite`（Phase C 打包）
- 目标：`~/.small-rust-hermes/law-corpus/{pack_version}/law-corpus.sqlite` + `CURRENT` 指针
- **不**写入 `knowledge.db`；升级语料不覆盖用户知识库

偏离方案：无。未做 GUI 浏览页（属 Phase D）。

### Phase C · 交付打包（已完成 · 2026-07-25）

| 路径 | 说明 |
|------|------|
| `crates/hermes-gui/tauri.conf.json` | `bundle.resources` 映射 `law-corpus.sqlite` + MANIFEST → `$RESOURCE/` |
| `scripts/ensure-law-corpus.sh` | 打包前校验/可重建语料 |
| `scripts/build-dmg.sh` | 打包前 `--require`；打包后校验 `.app/Contents/Resources/law-corpus.sqlite` |
| `scripts/build-windows.sh` | 同上 + release 树内查找语料 |
| `hermes-law-corpus` deploy | 加强 exe/Resources 候选路径；`ensure_deployed_with_extra` |
| `hermes-gui` main/setup | `app.path().resource_dir()` → 首次部署源 |

**律师安装路径（无源码树）：**

1. 打开 dmg/exe 安装  
2. 首次启动：从 App Resources 复制到 `~/.small-rust-hermes/law-corpus/v{pack}/`  
3. 对话 `statute_search` / `statute_get` 可用  

**体积：** 安装包增加约 ~69MB（sqlite）。

### Phase D · 体验（已完成 · 2026-07-25）

| 路径 | 说明 |
|------|------|
| `commands/statute.rs` | UI：status / search / get / list_laws / list_articles |
| `ui/.../StatutePanel.tsx` | 侧栏「法规库」：分类筛选、检索、按法浏览条文、全文、复制引用/全文、带到对话 |
| `ui/.../StatuteCiteCard.tsx` | 对话中 `statute_get` 结果 → 可复制引用卡片 |
| `utils/statuteCites.ts` | 解析工具输出 |
| 导航 / 欢迎页 | `nav.statute`；欢迎场景「查法条」 |

**律师路径：**

1. 侧栏点「法规库」→ 搜「公司法 第一条」→ 打开全文 → 复制引用 / 带到对话  
2. 或对话让 AI 查条 → 过程区出现「法规引用」卡片可复制  

与「知识与笔记」分离（只读预装 vs 用户办案库）。

---

## 3. 测试

### Phase A

| # | 用例 | 结果 |
|---|------|------|
| 1 | `python3 scripts/build-law-corpus.py` | 通过 exit 0 |
| 2 | 篇数 912 / 覆盖率 1.0 / R3 边 | 通过 |

### Phase B

| # | 用例 | 结果 |
|---|------|------|
| 1 | `cargo test -p hermes-law-corpus` | 6 passed |
| 2 | `cargo check -p hermes-tools -p hermes-gui` | 通过 |
| 3 | R1：完整条正文 | 单测通过 |

### Phase C

| # | 用例 | 结果 |
|---|------|------|
| 1 | `scripts/ensure-law-corpus.sh --require` | 通过 v20260725 / 69M |
| 2 | `cargo tauri build --bundles app` | 通过 |
| 3 | `.app/Contents/Resources/law-corpus.sqlite` 存在且可查 | **912 laws** / pack_version=v20260725 |
| 4 | 模拟首次部署（仅用 App 内 sqlite） | 通过 |

### Phase D

| # | 用例 | 结果 |
|---|------|------|
| 1 | `cargo test -p hermes-law-corpus`（含 list_articles） | 通过 |
| 2 | `cargo check -p hermes-gui` | 通过 |
| 3 | `npm run build`（ui） | 通过 |
| 4 | 编译期接入 statute_ui_* commands | 通过 |

- **Phase A 结论：** [x] 通过  
- **Phase B 结论：** [x] 通过  
- **Phase C 结论：** [x] 通过  
- **Phase D 结论：** [x] 通过  

---

## 4. 验收

- [x] Phase A 门槛（R1–R3 语料侧）  
- [x] Phase B 引擎工具（打开 corpus + statute_* + allow + context + 部署）  
- [x] Phase C 安装打包（app Resources 嵌入 + 脚本门槛；dmg 同链路）  
- [x] Phase D 法规库浏览 UI / 引用卡片 / 欢迎场景  
- [ ] 用户整体验收（侧栏搜条 + 对话查民法典/公司法 + 复制引用）  

**下一步：** 本地 `cargo run -p hermes-gui` 或安装包手测；用户验收勾选后整条法规库能力收口。  
