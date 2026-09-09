# 20260909 v2.0.1 修复：打包后 Windows 安装成功但无法启动

## 用户价值
用户在 Windows 安装 v2.0.0 exe 成功，但双击无任何反应。2.0.1 修复后应能正常启动；再出异常也会弹窗而非静默。

## 根因（架构师视角）
`crates/hermes-gui/src/main.rs` 有一道「前端未构建」开发期守卫（5d9dff2 引入）：
- 用 `env!("CARGO_MANIFEST_DIR")` 拼接 `ui/dist/index.html` 并 `exists()` 检查，不存在则 `exit(1)`。
- `CARGO_MANIFEST_DIR` 是**编译机绝对路径**。本地开发机编译+运行（路径存在）永远测不出问题；CI（GitHub runner）产物在用户机器上运行时该路径必然不存在 → 进程直接退出。
- Windows release 无控制台（`windows_subsystem = "windows"`）且原 `show_crash_dialog` 仅实现 macOS → **静默失败 = “打不开”**。
- newdata（lebi-AI，发布已验收）main.rs 无此磁盘守卫：Tauri 通过 `generate_context!` 把前端内嵌进二进制，发布包本就不需要磁盘上的 ui/dist。

## 方案
- 守卫改为 `#[cfg(debug_assertions)]`（仅开发构建生效；release 使用内嵌前端资源）。
- （尝试过给 `show_crash_dialog` 加 Windows `MessageBoxW` FFI，但 workspace `unsafe_code = "forbid"` 编译不过 → 放弃，仅保留 eprintln + 开发者日志。）
- 版本 2.0.0 → 2.0.1 重新发布。

## 代码面清单
- [x] main.rs：前端守卫加 `#[cfg(debug_assertions)]`
- [x] Cargo.toml / tauri.conf.json / Cargo.lock：2.0.1
- [x] release-notes.md → v2.0.1
- [x] v2.0.1 Windows/macOS 构建绿（2026-09-09 run success）；真机复测待用户

## 未做
- dmg/exe 体积差异说明（NSIS LZMA 单文件 vs DMG 磁盘镜像格式）→ 附于对话，无需改码。
