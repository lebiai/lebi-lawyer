# 变更记录：白屏/崩溃路径加固（用户反馈 C）

| 字段 | 内容 |
|------|------|
| **编号** | `20260724-gui-white-screen` |
| **日期** | 2026-07-24 |
| **状态** | 已验收（加固完成；待用户真机确认） |
| **关联** | 用户选择 C：弹窗/白屏/崩溃 |

---

## 0. 用户价值

律师打开应用应稳定看到界面，而不是白屏或卡死；长会话不应拖垮窗口。

---

## 1. 方案与发现

复现环境：本机 `hermes-gui` **可启动且存活**，无系统崩溃报告。  
更可能是：**加载中卡住、长会话渲染卡死（像白屏）、启动失败弹窗、或配置 IPC 异常**。

---

## 2. 实施

| 改动 | 目的 |
|------|------|
| 窗口显式 `label: main` + focus/center | 避免 capability/窗口焦点异常 |
| `main.tsx` 启动失败中文兜底 + 强制去掉 loading | 防永久白屏转圈 |
| `App.tsx` bootError 横幅 | 配置读取失败仍可见 UI |
| markdown 截断 + try/catch | 防渲染抛错白屏 |
| ChatView 默认只渲染最近 30 条 | 防长案例分析会话卡死 |
| crash dialog 转义换行 | 防 AppleScript 弹窗二次失败 |

---

## 3. 测试

- `npm run build` 通过  
- `cargo build -p hermes-gui` 通过  
- 进程启动 RUNNING  

---

## 4. 验收

- ☑ 加固合入  
- ☐ 用户真机确认白屏/崩溃是否消失（请反馈）  

**请用户：** 完全退出旧窗口 → 再运行新构建。

### 用户确认 C2 后追加修复

| 根因假设 | 处理 |
|----------|------|
| Vite 给 script 加 `crossorigin`，Tauri asset 协议下脚本加载失败 → 空白 | 构建时 strip `crossorigin` |
| 超时强行隐藏 loading → 变成纯白 | 仅在 React 成功挂载后隐藏；失败保留错误文案 |
| 依赖未声明 | 正式加入 `marked` / `dompurify` |
| 长会话 | 仍保留最近 30 条消息策略 |

请用户：**完全退出 → 先 `npm run build` 再 `cargo run -p hermes-gui`**。

C2 追加（仍白屏时）：

1. 单文件/分块修复 + 去掉 crossorigin  
2. **仅 App 挂载成功后关 loading**（避免空 root 白屏）  
3. 启动打印 `[lebi] frontend … exists=`  
4. Debug 自动打开 Web Inspector  
5. 4 秒未挂载 → 红色「界面未加载」诊断页  
6. `LEBI_UI_DIAG=1` 绿页验证 WebView  

说明见 `docs/gui-white-screen-debug.md`。

### 用户确认根因：5173 连不上

Web Inspector：`Failed to load resource: Could not connect to the server (localhost)`  
→ Debug 配置了 `devUrl: http://localhost:5173`，Vite 未启动导致白屏。

**修复：** 删除 `devUrl` / `beforeDevCommand`；默认加载 `ui/dist`；日志应出现：

```text
[lebi] initial webview url = tauri://localhost
```

（已在本机验证，不再是 `:5173`。）
