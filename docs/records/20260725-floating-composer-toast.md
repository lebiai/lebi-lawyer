# 变更记录：悬浮一体化 Composer + 附件卡片 + 全局 Toast

| 字段 | 内容 |
|------|------|
| **编号** | `20260725-floating-composer-toast` |
| **日期** | 2026-07-25 |
| **状态** | **已验收**（用户 2026-07-25 一并验收） |
| **关联** | 用户确认方案 A：工具入框、悬浮、欢迎页共用；附件横向卡片（缩小）；5 行上限；去掉对话附件「存为模板」 |

---

## 0. 用户价值（律师）

- **谁用：** 执业律师  
- **痛点：** 附件 / 参考知识库 / 发送割裂；操作反馈条固定占位；附件 chip 难看或过大  
- **用完后：** 一个输入卡片完成附件+选项+发送；提示悬浮 3 秒消失；附件卡片紧凑可读  
- **好用性自检：**
  - [x] 不需要技术概念  
  - [x] 路径可预期  
  - [x] 少占纵向空间（缩小卡片）  
  - [x] 欢迎页与对话同一套输入  

---

## 0b. 产品经理视角

- **场景：** 欢迎页开聊、对话中途发消息、拖文件、开关参考知识库  
- **路径变化：**
  - 改前：底部分割条 + 外置开关 + 外置附件条 + 发送  
  - 改后：单张悬浮 Composer 内含附件区 / 输入 / 底栏工具  
- **成功标准：**
  1. 附件、参考知识库、发送在同一卡片  
  2. 欢迎页与 ChatView 共用 `InputArea`  
  3. 输入最多 5 行后区内滚动  
  4. 附件为横向小卡片（非列表行）；无「存为模板」按钮  
  5. 全局 `toast.success/error` 底部悬浮约 3s  
- **明确不做什么：** 附件预览弹层；工具收入「+」菜单；改拖拽语义  

---

## 0c. 架构师视角

- **根因层级：** UI 信息架构 + 组件边界（提示应全局、Composer 应单一）  
- **正确的长期默认路径：**
  - 全局 `utils/toast.ts` + `ToastHost` 挂 App  
  - 全局 `AppDialogHost`（材料页等，另见 materials 台账）  
  - 单一 `InputArea` 服务 Welcome + Chat  
- **边界：** 仅 `hermes-gui/ui`；不改发送协议  
- **防复发：** 新反馈禁止再写页面内 sticky 条；用 `toast.*`  
- **非补丁：** 统一 Composer 与 Toast 契约，不是叠第三套按钮条  

---

## 1. 方案（Plan）

- **目标：** 一体化悬浮输入 + 公共 Toast  
- **范围：** InputArea、ChatView、WelcomePanel、App、toast 工具  
- **方案确认：** [x] 用户：1 A；2 参考知识库；3 欢迎共用；附件横向卡片并缩小；5 行；去存为模板  

---

## 2. 实施（Implement）

### Composer

- 圆角卡片 + 阴影；焦点 ring  
- 上：横向附件卡片（类型色图标 / 文件名 / 扩展名 / ×）  
- 中：textarea，`leading-6`，max 5 行（`TEXTAREA_MAX_H`）  
- 下：附件 · 参考知识库胶囊 · 发送/停止  
- 欢迎页挂载同一 `InputArea`；场景只预填 draft  

### Toast

- `ui/src/utils/toast.ts`：`toast.success/error/info`  
- `ToastHost` 挂 `App.tsx`  
- 材料页 / 设置保存 / 知识库沉淀 / 聊天附件错误等改用全局 toast  

### 关键路径

| 文件 | 改动 |
|------|------|
| `ui/src/components/chat/InputArea.tsx` | 一体化 Composer + 附件卡片 + 5 行 |
| `ui/src/components/chat/ChatView.tsx` | 布局适配悬浮 Composer |
| `ui/src/components/chat/WelcomePanel.tsx` | 共用 Composer |
| `ui/src/utils/toast.ts` | 全局 API |
| `ui/src/components/common/ToastHost.tsx` | Host |
| `ui/src/App.tsx` | 挂载 ToastHost |
| 材料/设置/MessageBubble 等 | 调用 toast |

- **偏离方案处：** 附件尺寸按用户反馈二次缩小（`5.25rem` 级）  

---

## 3. 测试（Test）

| # | 用例 | 期望 | 结果 |
|---|------|------|------|
| 1 | `npm run build` | 通过 | 通过 |
| 2 | 欢迎页与对话 Composer 一致 | 底栏同一套 | 待用户 |
| 3 | 拖文件 | 横向小卡片 | 待用户 |
| 4 | 长输入 | 最多 5 行内滚 | 待用户 |
| 5 | 参考知识库开关 | 卡片内胶囊 | 待用户 |
| 6 | 操作成功/失败 | 底部 toast 约 3s | 待用户 |

- **测试结论：** [ ] 全部通过 · [x] 待手工  

---

## 4. 验收（Accept）

| 门槛 | 是否达标 | 说明 |
|------|----------|------|
| 用户价值成立 | ☑ | 输入区一体 |
| 开箱即用未破坏 | ☑ | |
| 本地优先未破坏 | ☑ | |
| 测试通过 | ☐ | 待用户 |
| 记录完整 | ☑ | 本文（补记） |
| 产品+架构两视角齐全 | ☑ | |
| 非修修补补 | ☑ | 单一 Composer/Toast |
| 代码卫生 | ☑ | 去掉外置割裂按钮与页面内提示条 |

- **结论：** ☐ 通过 · ☐ 驳回  
- **遗留项：** 无；附件尺寸若仍不满意可再微调  

---

## 5. 附注

- 材料页 `window.prompt` 失效修复见 `20260725-materials-dialog-fix`（对话框层，与本 Toast/Composer 互补）。  
- 新建对话状态机见 `20260725-new-chat-draft-session`。  
