# GUI 白屏排查（含 localhost:5173）

## 根因（已确认）

Debug 构建若配置了 `devUrl: http://localhost:5173`，`cargo run -p hermes-gui` 会去连 **Vite 开发服务器**。  
5173 没开 → Web Inspector 报：

```text
Failed to load resource: Could not connect to the server. (localhost)
```

窗口表现为 **整页白屏（C2）**。

**已修复：** `tauri.conf.json` **删除了 `devUrl` / `beforeDevCommand`**，默认始终加载 `ui/dist`（`tauri://localhost`）。

---

## 正确启动方式

```bash
cd /path/to/small-rust-hermes

# 1. 构建前端（产出 ui/dist）
cd crates/hermes-gui/ui
npm install
npm run build
cd ../../..

# 2. 启动（不要手动起 5173）
cargo run -p hermes-gui
```

终端应出现：

```text
[lebi] frontend index exists=true ...
[lebi] frontend app.js exists=true ...
[lebi] initial webview url = tauri://localhost/   # 或类似，不应是 :5173
```

---

## 若仍白屏

1. 看 Web Inspector → Console 是否还有 `localhost:5173`  
2. 看 location 是否为 `tauri://localhost/...`  
3. 确认 `crates/hermes-gui/ui/dist/assets/app.js` 存在  
4. 诊断绿页：`LEBI_UI_DIAG=1 cargo run -p hermes-gui`  

---

## 需要 Vite 热更新时（可选）

仅开发联调：临时在 `tauri.conf.json` 加回：

```json
"devUrl": "http://localhost:5173",
"beforeDevCommand": "cd ui && npm run dev"
```

并用 `cargo tauri dev`（不要只用 `cargo run` 却不启 Vite）。  
**律师交付 / 默认路径请保持无 devUrl。**
