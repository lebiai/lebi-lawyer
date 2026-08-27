# GUI 写法标准（编码规范）

| 字段 | 内容 |
|------|------|
| **权威** | 服从 P1「写代码完成闸」。本文不是第二套产品法。 |
| **对象** | 写/改 `crates/hermes-gui/ui` 的人 |
| **零件** | `crates/hermes-gui/ui/src/components/ui/` |

改到的界面必须用零件。新写第三套主按钮颜色 = **未完成**。

未改到的面板（材料/法规/技能/经验等）仍有散装类名，属债务，另开台账还，禁止借「统一 UI」一次做完全库。

---

## Token

定义在 `ui/src/index.css` `@theme`（气质：**现代律所** · 冷灰纸面 + 海军主操作）：

| 名 | 用途 |
|----|------|
| `lebi-ink` | 标题、主文 |
| `lebi-ink-muted` | 次文、说明 |
| `lebi-line` | 分割、描边 |
| `lebi-paper` | 应用底、侧栏 |
| `lebi-surface` | 工作区、卡片、报告 |
| `lebi-primary` | 唯一主操作色（发送、确定、开始使用）— 海军，不是聊天蓝 |
| `lebi-primary-hover` | 主操作悬停 |
| `lebi-primary-soft` | 选中态、场景卡图标底（**不是**第二套主按钮色） |

危险操作用红（`Button variant="danger"`）：停止生成、删除。  
类型标签（案/规则/策略）可以保留辅助色，**不得**当主按钮。

圆角：控件 `rounded-md`；卡片 `rounded-lg`。字号：控件 `text-sm`，次要 `text-xs`，报告正文宜 `text-[15px] leading-7`。间距：8 / 12 / 16。  
运动：仅 150–200ms 颜色/透明度。

---

## 零件

| 组件 | 何时用 |
|------|--------|
| `Button` | 所有可点的主/次/幽灵/危险按钮。`variant`: primary / secondary / ghost / danger；`size`: sm / md / icon |
| `Field` + `fieldControlClass` | 带标签的输入；裸 input/textarea 用 `fieldControlClass` |
| `EmptyState` | 整页/整区无内容或崩溃恢复 |
| `PageHeader` | 抽屉/面板顶栏：返回、标题、关闭 |

禁止在功能文件再手写 `bg-blue-600` / `bg-violet-600` / `bg-indigo-600` / `bg-emerald-600` / `bg-amber-600` 当主按钮。

例外：图表/来源角标/文件类型图标/类型徽章，不是按钮。

---

## 改 UI 时

1. 先看能否用现有零件 + `className` 补布局（如 `w-full`）。
2. 缺的是新变体而不是新颜色 → 改零件，不要在功能文件开分叉。
3. 同 diff 把**改到的文件**换成零件；不要顺手重构没点开的面板。
