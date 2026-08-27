# 技能体系地图（Skill Map）

| 字段 | 内容 |
|------|------|
| **日期** | 2026-07-31（含营销 M0 骨架） |
| **权威** | 四层定义以 P0 第八条 / `AGENTS.md` 为准；本文是现状索引 |

---

## 1. 正式四层（禁止「系统 skill / 律师 skill」二分）

| 层 | 名称 | 是不是 SKILL.md | 律师默认 |
|----|------|-----------------|----------|
| **①** | 引擎能力 | **否**（tools / prompt / 安全 / 转换 / 知识库 / 法规库…） | 以「能力」呈现，不进技能列表冒充场景 |
| **②** | 平台元技能 | 是 | **默认隐藏**（开发者向） |
| **③** | 行业技能包 | 是 | **预装嵌入**，主卖点 |
| **④** | 用户/项目扩展 | 是 | 可自建；升级勿盲覆盖 |

```
① 引擎能力（不是 skill）
② 元技能 skill-creator / find-skills（律师主路径隐藏）
③ products/law-hermes 五场景（GUI include_str!）
④ ~/.lebi-superlawyer/skills 用户扩展
```

---

## 2. 双轨文案（预装技能强制）

| 文件 | 给谁看 | 用途 |
|------|--------|------|
| `SKILL.md` | **模型** | 触发、流程、输出模板、硬规则 |
| `GUIDE.md` | **律师（技能页）** | 这是什么、怎么用；**不展示 SKILL 原文** |

实现：`crates/hermes-gui/src/industry_skills.rs` 编译期 `include_str!` 嵌入两份；启动写入用户技能目录并按内容 diff 升级。

---

## 3. ③ 行业技能包（律师默认 · 5 个）

**源码：** `products/law-hermes/src/skills/<name>/`  
**安装：** GUI 启动 → `~/.lebi-superlawyer/skills/<name>/`（SKILL + GUIDE）

| 目录名 | 中文场景 | 触发意象（摘要） | 核心产出 | 与引擎配合 |
|--------|----------|------------------|----------|------------|
| **contract-review** | 合同审查 | 合同/条款/协议/审查 | 审查意见书（风险分级+可替换文本） | convert 读 PDF/Word；法规库可选 |
| **case-analysis** | 裁判文书分析 | 判决/裁定/调解/分析案子 | 11 维报告 + **【经验弹药】** | 完整性门禁/续写；保存知识库；禁自动 knowledge_save |
| **legal-memo** | 法律备忘录 | 备忘录/法律意见/出具意见 | 可归档备忘录（问题—结论） | statute / 可选 web；免责声明 |
| **regulation-check** | 合规检查 | 合规/监管/是否合法/牌照 | 合规报告 + 整改路线图 | 法规库；新规可 web（应标来源） |
| **litigation-strategy** | 诉讼策略 | 起诉/应诉/管辖/保全/仲裁 | 策略报告（请求权/证据/执行） | 可选经验库参考；免责声明 |

共性：

- 全部 `always_active: false`（按描述/触发词匹配，不每轮硬塞）  
- 均有中文输出模板与**免责声明**骨架  
- **深度与产品绑定最深：`case-analysis`**（经验包 E0–E4、U1 续写/弹药门禁）  

### 欢迎页场景 ↔ 技能

| 欢迎场景 | 倾向触发的 ③ |
|----------|----------------|
| 合同审查 | contract-review |
| 裁判文书分析 | case-analysis |
| 查法条 | **① 法规库工具**（不是单独 skill） |
| 法律备忘录 | legal-memo |
| 合规检查 | regulation-check |
| 诉讼策略 | litigation-strategy |

---

## 3b. 获客·营销技能包（④ 用户技能 · 可选安装）

**源码：** `products/law-hermes/src/skills-marketing/`  
**安装：** 技能页按钮 → `install_marketing_skills` → 写入 User 技能目录（**不**进法律预装列表）  
**台账：** `docs/records/20260731-marketing-skills-plan.md`（M0）

| 目录名 | 显示名 | 状态 |
|--------|--------|------|
| wechat-article | 公众号文章 | M0 骨架 |
| short-video-script | 短视频文案 | M0 骨架 |
| web-data-collect | 网页信息整理 | M0 骨架（web_fetch + 未核验） |
| prompt-engineer | 提示词生成 | M0 骨架 |
| video-generate | 视频生成（流程） | M0 骨架（**不成片**） |

可编辑；带 GUIDE；与法律五技能分离。

---

## 4. ② 平台元技能（律师主路径隐藏）

| 名 | 位置 | 作用 |
|----|------|------|
| **skill-creator** | `crates/hermes-cli/src/skills/skill-creator/` | 造 skill、评测、改 description |
| **find-skills** | `crates/hermes-cli/src/skills/find-skills/` | 从 skills.sh 等生态找/装 skill |

- 面向 **Agent 开发者**，不是执业律师日常  
- GUI 侧栏技能页应以 **③ 预装 + ④ 用户** 为主；元技能不得冲律师默认场景  

---

## 5. ① 不是 skill、但律师当「能力」用

这些**不要**做成可卸载 SKILL.md：

| 能力 | 载体 |
|------|------|
| 对话回合 / 权限 | hermes-turn |
| 读写转换、卷宗 | hermes-tools + convert + files |
| 办案经验库 | knowledge_* + GUI 保存按钮 |
| 法规库 | statute_* + hermes-law-corpus |
| 网页 | web_search / web_fetch |
| 模板库 | file_template_* |
| 系统身份与纪律 | hermes-gui `context.rs` |

---

## 6. ④ 用户扩展

- 路径：`~/.lebi-superlawyer/skills/<name>/`  
- 技能页：**可编辑 SKILL 原文**（与预装只读 GUIDE 不同）  
- 预装升级：内容 hash/全文比对更新；**勿静默覆盖用户改过的同名自定义 skill**（演进约束）  

---

## 7. 生命周期（律师 GUI）

```
编译：include_str!(products/.../SKILL.md + GUIDE.md)
  → 启动 install_embedded → 用户目录
  → 技能列表：预装只展示 GUIDE；模型用 SKILL
  → 用户提问匹配 description/triggers → skill_read 注入
  → 输出服从 SKILL 模板 + 引擎纪律
```

---

## 8. 健康度与缺口

| 技能 | 健康度 | 备注 |
|------|--------|------|
| case-analysis | **高** | 与产品主路径绑定最紧；弹药/续写/GUIDE 近期迭代多 |
| contract-review | 中高 | 模板完整；来源标注/导出策略待产品统一 |
| legal-memo | 中 | 可依赖 web；**应强制标网页/法规来源**（S0） |
| regulation-check | 中 | 明确可 web_search；责任边界靠 S0 |
| litigation-strategy | 中 | 策略模板完整；胜诉表述需保持克制 |
| ② 元技能 | 开发者 | 勿进欢迎页 |

**横切缺口（与 skill 相关）：**

1. **来源标注 S0** — 引擎+UI 标签/免责 + **正文按句着色**（20260824）；skill 标签放句首，勿另起一套名词  
2. **触发词过宽** — 如 case-analysis 含「案子/案件」可能抢触发；需产品观察  
3. **导出 Word** — 文末按钮已恢复；skill/GUIDE 指向「回复下方导出 Word」，禁止声称已导出  
4. **skill 与 ① 边界** — 经验库协议、门禁在 GUI/引擎；勿把协议只写在 skill 导致 CLI/server 漂移  

---

## 9. 改 skill 时自检

1. 改的是 ①②③④ 哪一层？  
2. 律师是否需要看见？预装是否只动 GUIDE 用户文案、SKILL 模型契约？  
3. 是否与 `context.rs` / tools 纪律冲突？  
4. 是否有台账与验收？  

---

*与 [`project-map.md`](./project-map.md) 配套；技能内容变更仍走 `docs/records/`。*
