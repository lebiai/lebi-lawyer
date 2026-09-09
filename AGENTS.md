# Agent / 开发者必读（项目共识入口）

> **本文件是仓库内所有 AI 助手与人类协作者的第一入口。**  
> 做任何功能、重构、文档、打包决策前，先读完本节，再读权威文档。

**2.0 改造（对照用户《项目方向分析》）：**  
- **原文全文（禁止删节）：** [`docs/spec/source/lebi-direction-analysis.pdf`](./docs/spec/source/lebi-direction-analysis.pdf)、[`docs/spec/lebi-2.0-source-full.md`](./docs/spec/lebi-2.0-source-full.md)（第 1–333 页逐页）、[`docs/spec/lebi-2.0-by-item-full.md`](./docs/spec/lebi-2.0-by-item-full.md)（按条归页，含全部 333 页）。  
- **编号清单：** [`docs/spec/lebi-2.0-full-backlog.md`](./docs/spec/lebi-2.0-full-backlog.md) 第 1–26 条。清单是索引，**细节以原文页为准**。  
- 禁止自行缩小；禁止用 `docs/spec/work-spine.md` 裁掉清单。上下文满了重新打开原文文件，不以聊天纪要为准。用户给编号 N → 读该条下全部原页 → 做满。

---

## 产品定位（不可变）

**乐彼AI-超级律师（LEBI-superlawyer）是执业律师的工作搭子，帮助律师完成日常工作。**

详见 [`PRODUCT_PRINCIPLES.md`](./PRODUCT_PRINCIPLES.md) 文首。与此冲突的功能、文案、架构选择：**以定位为准。**

| 是定位 | 不是定位 |
|--------|----------|
| 执业律师的工作搭子 | 拖合同 / 判决提问（功能入口） |
| 帮律师完成日常工作 | 五个场景、导出 Word、填 API Key |
| | 下载 → 安装 → 双击（开箱约束） |

**交付形态（约束，不是定位）：** 开箱即用的桌面应用 `乐彼AI-超级律师.dmg` / `.exe`。  
**主交付物：** `crates/hermes-gui` + 内嵌律师技能。  
**用户不是开发者。** 律师只下载、打开、开始干活。

**一切站在用户角度：功能必须对律师好用、高效，并把当天的工作往能交差 / 能归档推近。**  
写不出用户价值 → 不做。

**每一次修复 / 改动必须同时用产品经理 + 架构师视角。**  
**禁止修修补补**（只堵症状、堆特判、依赖环境碰巧可用）。  
**代码必须高效、无冗余；更新/修改时必须同步清理旧实现、死代码、失效注释与过时入口——凡旧必清。**  
细节：[`PRODUCT_PRINCIPLES.md`](./PRODUCT_PRINCIPLES.md) 第七条 / **第九条**、[`DEVELOPMENT_RULES.md`](./DEVELOPMENT_RULES.md)「修复问题的工作方式」、§六·附「代码卫生」、**§六·附二 写代码完成闸**。

### 技能四层（改 skill / 工具前必读）

**禁止**用「系统 skill vs 律师 skill」做设计分类。正式四层（P0 第八条）：

| 层 | 是什么 | 律师默认 |
|----|--------|----------|
| ① 引擎能力 | tools / prompt / 安全 — **不是** SKILL.md | 以能力呈现 |
| ② 平台元技能 | skill-creator、find-skills 等 | **隐藏** |
| ③ 行业技能包 | `products/law-hermes/…` 业务场景 | **预装嵌入** |
| ④ 用户扩展 | User/Project 自建 | 可定制；升级勿盲覆盖 |

**技能页：** 预装（③ 等）只展示 **介绍 + 使用教程**（`GUIDE.md`），**不**展示/编辑 `SKILL.md` 原文；仅 ④ 用户技能可编辑原文。  
细节：[`PRODUCT_PRINCIPLES.md`](./PRODUCT_PRINCIPLES.md) 第八条、[`DEVELOPMENT_RULES.md`](./DEVELOPMENT_RULES.md) §五·附。

若与定位冲突：**以产品定位为准。**

---

## 文档摆放铁律

### 仓库根目录只允许这 4 个 Markdown

| 文件 | 层级 |
|------|------|
| `PRODUCT_PRINCIPLES.md` | P0 |
| `DEVELOPMENT_RULES.md` | P1 |
| `AGENTS.md` | P2（本文件） |
| `README.md` | P3 |

- **禁止**在根目录新增任何其他 `*.md`  
- **所有其他说明文档**必须放在 [`docs/`](./docs/)（见 [`docs/README.md`](./docs/README.md)）  
- 变更台账：[`docs/records/`](./docs/records/)  
- 非文档例外：`LICENSE`；代码内嵌运行时 `SKILL.md` 等资源  

发现根目录出现多余 md → **移入 `docs/` 或删除**，并写台账。

---

## 变更铁律（每次必须）

```
方案（产品+架构） → 实施（正确设计） → 测试 → 验收 → 写入 docs/records/
```

1. **开工前：** 复制 [`docs/records/_TEMPLATE.md`](./docs/records/_TEMPLATE.md) 为 `docs/records/YYYYMMDD-slug.md`  
   - 写清 **用户价值**  
   - **产品经理：** 场景、路径变化、成功标准、不做什么  
   - **架构师：** 根因、正确默认路径、边界、如何防复发  
   - **代码面清单：** 必须改哪些文件/符号；没有清单不准实施  
   - 若只能写出「临时 if / 遮错 / 碰运气」→ **停手重做方案**  
2. **实施中：** 按正确默认路径落地；禁止叠补丁；**同步删除旧路径/死代码/过时注释**；偏差写进记录  
3. **实施后：** 用户语言测试 + 必要自动化  
4. **收工前：** 质量门槛勾选；代码面清单按「做成 / 未做」汇报；更新 [`docs/records/README.md`](./docs/records/README.md)  
   - 有未做项禁止写「已完成」  
   - 用户可见改动不得自标「已验收」  

**无台账 / 无两视角方案 / 无代码面清单 / 未验收 = 任务未完成。**

细则：[`DEVELOPMENT_RULES.md`](./DEVELOPMENT_RULES.md) §变更流程、§六·附二（写代码完成闸）。

---

## 文档权威层级

冲突时序号小的覆盖大的：

| 优先级 | 文件 |
|--------|------|
| **P0** | [`PRODUCT_PRINCIPLES.md`](./PRODUCT_PRINCIPLES.md) |
| **P1** | [`DEVELOPMENT_RULES.md`](./DEVELOPMENT_RULES.md) |
| **P2** | 本文件 `AGENTS.md` |
| **P3** | [`README.md`](./README.md) |
| **其他文档** | 仅允许在 [`docs/`](./docs/)，服从 P0/P1 |

禁止另起第二套产品说明；禁止 Docker/CLI 写成律师主路径。

---

## 架构速记

```
crates/*                 → 共享引擎（① 能力 + 可选 ② 元技能）
crates/hermes-gui        → 律师桌面交付
products/law-hermes      → ③ 行业技能源（include_str! 嵌入）
~/.lebi-superlawyer/     → **本产品**用户数据（与通用 Hermes `~/.small-rust-hermes` 隔离；旧 `~/.lebi-law` 会复制过来）
HERMES_DATA_DIR          → 可选覆盖数据根；首次可从旧目录自动复制迁移
scripts/build-*.sh       → 安装包
docs/                    → 非权威文档唯一位置
docs/records/            → 变更与验收台账
```

---

## 改代码前自检

0. **定位是否未漂？** 仍是工作搭子、帮完成日常工作？有没有把拖文件提问等入口写成「我们是谁」？  
1. 律师要额外安装什么吗？  
2. 要打开终端吗？  
3. 对律师是否**更好用、更高效**？是否把当天的工作往能交差/能归档推近？  
4. 数据是否仍本地（除用户 AI API）？  
5. 是否律师日常工作而非开发者功能？  
6. 引擎是否仍可共享？  
7. 是否已建/更新 `docs/records/` 并准备验收？  
8. 新增 md 是否放在 `docs/` 而非根目录？  
9. **产品经理视角**是否写清（场景/路径/成功标准）？  
10. **架构师视角**是否写清（根因/默认路径）？是否在避免修修补补？  
11. 若动 skill/工具/提示词：是否已归入 **①②③④**？是否误用「系统/律师 skill」二分？  
12. 技能页是否符合：预装只读介绍+教程、用户技能才可编辑原文？  
13. **代码是否高效、无冗余？** 旧实现 / 死代码 / 注释尸块 / 过时 i18n 与 invoke 是否已清理？  
14. **是否已搜全再改？** 代码面清单是否写在台账？对端（command/invoke/类型）是否在同一清单？  
15. **收工能否列出未做项？** 有未做却写「已完成」→ 停手。Agent 不得自标「已验收」。  
16. **本次改到的 UI 是否用零件？** `components/ui` 的 Button/Field/EmptyState/PageHeader；有无新写第三套主按钮色？  

任一「否」→ 停手。

---

## 与引擎能力

CLI / MCP / 飞书微信 / server / Flutter 可保留，**不是**律师主路径；UI 默认弱化开发者面板。  
平台元技能（②）与完整 skill 管理属开发者向，不得冲律师默认场景。

---

*对齐 PRODUCT_PRINCIPLES **v0.10** / DEVELOPMENT_RULES **v0.11** · 2026-08-27*
