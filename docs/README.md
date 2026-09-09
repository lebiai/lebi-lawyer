# 项目文档目录

除仓库根目录**权威文档**外，**所有**说明类 Markdown 必须放在本目录（或其子目录）中。

## 仓库根目录允许的 Markdown（仅此 4 个）

| 文件 | 层级 |
|------|------|
| [`../PRODUCT_PRINCIPLES.md`](../PRODUCT_PRINCIPLES.md) | P0 产品法 |
| [`../DEVELOPMENT_RULES.md`](../DEVELOPMENT_RULES.md) | P1 开发法 |
| [`../AGENTS.md`](../AGENTS.md) | P2 Agent 入口 |
| [`../README.md`](../README.md) | P3 简介 |

根目录**禁止**再增加其他 `*.md`。需要新说明 → 放在 `docs/` 下，并在本索引登记。

> 例外（非「文档」）：`LICENSE`、代码内嵌 `SKILL.md`、引擎/客户端自带的技术技能文件等运行时资源，不在本规则的「说明文档」之列。

## 本目录结构

| 路径 | 内容 |
|------|------|
| [`project-map.md`](./project-map.md) | **项目全景地图**（产品目标、架构、已验收、缺口优先级） |
| [`skills-map.md`](./skills-map.md) | **技能体系地图**（四层、五场景、元技能、缺口） |
| [`records/`](./records/) | 变更台账：方案 → 实施 → 测试 → 验收（强制） |
| [`full-project-scan-2026-09-07.md`](./full-project-scan-2026-09-07.md) | 全盘扫描与问题治理报告（不改代码） |
| [`stability-audit-2026-07-24.md`](./stability-audit-2026-07-24.md) | 新功能前全量稳定性/可用性体检报告 |
| [`gui-white-screen-debug.md`](./gui-white-screen-debug.md) | C2 白屏排查步骤（诊断页 / Web Inspector） |
| [`developer-logging.md`](./developer-logging.md) | 开发者日志：路径、HERMES_LOG、关键步骤 |
| [`ui-standard.md`](./ui-standard.md) | GUI 写法：零件 / token；服从 P1 写代码完成闸 |
| [`spec/work-spine.md`](./spec/work-spine.md) | 已落地切片备忘（**不得**覆盖完整清单） |
| [`spec/lebi-2.0-full-backlog.md`](./spec/lebi-2.0-full-backlog.md) | 2.0 改造编号索引 1–26（细节以原文为准） |
| [`spec/lebi-2.0-source-full.md`](./spec/lebi-2.0-source-full.md) | 《项目方向分析》第 1–333 页**逐页全文** |
| [`spec/lebi-2.0-by-item-full.md`](./spec/lebi-2.0-by-item-full.md) | 按条归页的原文全文（含全部 333 页） |
| [`spec/source/lebi-direction-analysis.pdf`](./spec/source/lebi-direction-analysis.pdf) | 用户提供的原件 PDF |
| （后续） | 构建说明、签名操作手册、设计备忘等 |

## 新增文档约定

1. 放在 `docs/<子目录>/`，文件名用英文或拼音 slug  
2. 在本 `README.md` 的结构表中加一行  
3. 不得与 P0/P1 冲突；冲突时改 P0/P1，不另立「第二权威」  
4. 有用户/交付影响的改动仍须走 `docs/records/` 四阶段流程  
