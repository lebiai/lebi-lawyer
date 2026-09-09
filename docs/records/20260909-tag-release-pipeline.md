# 20260909 打 tag 自动发布安装包到 GitHub Releases

## 用户价值
发版不再依赖本地手工构建/上传：打 `v2.0.0` tag，Actions 自动出 macOS dmg + Windows exe 并挂到 Releases，应用内「检查更新」直接可用。

## 背景
`code/small-rust-hermes`（lebi-lawyer）此前 CI 的 dmg/exe 构建 job 依赖 ubuntu `check`，而 ubuntu check 自 v1.0 起即历史性失败（全库 667 文件未过 rustfmt、另有 1 条 ubuntu 特有编译错误，日志需登录才能看），导致打包 job 一直被跳过，Releases 无产物。
对照已验收的 `newdata/small-rust-hermes`（lebi-AI v1.3.0）发布模式：安装包只在 `v*` tag 时由独立 release workflow 构建发布，与日常质量 CI 解耦。

## 方案（架构师视角）
- 新增 `.github/workflows/release.yml`（移植 newdata release.yml）：
  - `macos-dmg`（macos-14，`SIGN_ADHOC=1 scripts/build-dmg.sh`）
  - `windows-nsis`（windows-latest，`scripts/build-windows.sh`）
  - `publish`（下载两个 artifact → `softprops/action-gh-release` 建/刷新 Release，正文取 `docs/releases/release-notes.md`）
- 触发器：`push tags: v*` + `workflow_dispatch`（可选手动补发）。
- 本应用为手动更新（update.rs 查 releases/latest），无 tauri-plugin-updater，故无需签名 key / latest.json。
- 产物命名保持 `LEBI-superlawyer_<version>_*.dmg|*-setup.exe`（update.rs 与 CI 产物匹配）。

## 代码面清单
- [x] `.github/workflows/release.yml` 新建
- [x] `docs/releases/release-notes.md` 新建（v2.0.0）
- [x] 本台账
- [x] 打 `v2.0.0` tag 验证 → Release v2.0.0 已出现 dmg/exe（35.2MB dmg / 21.6MB exe，2026-09-09）

## 未做 / 后续
- ubuntu `check`/`fmt` 历史红错未修（与发布路径解耦）；需原始日志定位后单独收口，或全库统一 `cargo fmt`。
- macOS 正式分发仍缺开发者签名+公证（当前 SIGN_ADHOC，他人安装需右键打开）。
