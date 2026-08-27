# 变更记录：API Key / 授权码 / 发布与升级

| 字段 | 内容 |
|------|------|
| **编号** | `20260827-license-key-release` |
| **日期** | 2026-08-27 |
| **状态** | 待验收 |
| **负责人** | Agent |
| **关联** | 用户 6 项后续：Key、授权码、GitHub、打包、Logo、1.0→1.1 |

---

## 0. 用户价值

- **谁用：** 执业律师（首次打开、续期、改 Key、装新版本）
- **解决什么痛点：** 不知何时填 Key、无法删改 Key；试用结束后无人拦；没有正式安装包与更新路径；马头 Logo 不像律所
- **用完后律师多得到什么：** 开箱填 Key、可改可删；3 天试用后贴授权码才能继续，界面写明到期日；Mac/Windows 安装包；可从 1.0 升到 1.1
- **好用性自检：** 不需终端；到期日可见；删 Key 有确认

---

## 0b. 产品经理视角

| # | 改前 | 改后 |
|---|------|------|
| 1 | 无 Key 弹出向导；设置里留空=不改，**不能删除** | 首次无 Key → 向导；设置里可见「已设置/未设置」，可**修改**与**删除**（删后再次向导） |
| 2 | 无授权 | 首次启动开始 3 天试用；到期全屏锁；设置展示到期日；授权码与 newdata 同一套 LEBI1+Ed25519 |
| 3 | 代码在个人仓库 | 全量推 `github.com/lebiai/lebi-lawyer`（不含 `.env`、原始法规 zip） |
| 4 | 本机可打 dmg；exe 靠 CI | 本机打 dmg；Windows 用 GitHub Actions `windows-latest` 打 NSIS |
| 5 | 赛博马头 | 新海军律所标，替换全部图标资源 |
| 6 | 版本 0.1.1，无升级 | 产品版本 **1.0.0**；设置里检查 GitHub Release，1.1 发版后提示下载 |

**明确不做什么：** 不把签发私钥做成面向律师的功能；不把 `.env` 推进仓库；不在本机交叉编译 Windows（无稳定工具链则走 CI）。

---

## 0c. 架构师视角

- **根因：** Key 更新把空串当「保持」；授权在 newdata 的 `hermes-core::license`，本仓未接；进程/图标/版本未当产品交付物。
- **默认路径：**
  - 空 Key → `needs_setup`；`update_config` 允许写空串清除
  - **原样复制** `license.rs`（同一公钥、同一 `PRODUCT_ID=lebi-ai`、同一 token 格式）→ 两端码互通；状态文件在本产品 `~/.lebi-superlawyer/license.json`
  - 对话 `can_use_main()` 闸
  - 升级：读 GitHub `releases/latest`，比较 semver，提示下载资产，不强制热更新二进制
- **边界：** 授权校验在 ① 引擎；律师 GUI 只展示。签发脚本仅开发者用。
- **为何不是补丁：** 复用已验收的授权状态机，而不是另写一套码。

---

## 0d. 代码面清单

| 面 | 必须动 | 证据 |
|----|--------|------|
| 行为 | `license.rs` 复制；chat 闸；`clear_api_key`；lock screen | |
| 对端 | `get_license_status` / `apply_license`；`clear_api_key`；`check_for_update` | |
| 旧实现 | 空 Key 无法删除；旧马头图标 | |
| UI 零件 | Settings 授权卡 + Key 按钮；Lock 用 Button/Field | |
| 核对 | `cargo test -p hermes-core license`；`npm run build` | |

---

## 1. 方案

见 0b/0c。授权码与 newdata **字节级同一校验模块**。

---

## 2–4

实施后填。
