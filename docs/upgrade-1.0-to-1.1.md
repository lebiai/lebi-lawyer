# 从 1.0 升级到 1.1

当前安装包版本：**1.0.0**。数据在本机 `~/.lebi-superlawyer/`，升级安装包**不会**清空会话、知识库、授权。

## 律师怎么升

1. 打开「设置」→「版本」→「检查更新」
2. 若 GitHub 已发布 1.1，会显示新版本与下载页
3. **完全退出**本应用
4. 下载对应安装包：Mac 用 `.dmg`，Windows 用 `.exe`
5. 按提示安装（覆盖旧版即可）
6. 再打开：仍是同一数据目录，授权与 API Key 还在

Windows 与 Mac 功能对齐：同一套 `crates/hermes-gui` 源码，CI 分别打包。

## 我们怎么发 1.1

1. 把 workspace / `tauri.conf.json` 的 `version` 改为 `1.1.0`
2. 在 `docs/records/` 写清用户价值
3. 推送到 `https://github.com/lebiai/lebi-lawyer` 的 `main`
4. GitHub Actions 打出 dmg + nsis exe
5. 在仓库 **Releases** 发布 tag `v1.1.0`，附上两个安装包
6. 客户端 `check_for_update` 读 `releases/latest`，比 semver，大于本机则提示

无热替换二进制：律师重装安装包。数据目录不变即完成 1.0→1.1。
