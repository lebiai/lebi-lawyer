# 乐彼AI-超级律师

**LEBI-superlawyer** · 执业律师的工作搭子，帮助律师完成日常工作。  
本地桌面应用：下载 DMG / exe → 双击使用（非开发者工具链）。

定位不是「拖合同/判决提问」，也不是五个场景的清单——那些是搭子完成日常工作的能力与入口。权威定义见 [`PRODUCT_PRINCIPLES.md`](./PRODUCT_PRINCIPLES.md) 文首。

> **产品共识（仓库根仅此 4 份权威 Markdown）**  
> - [PRODUCT_PRINCIPLES.md](./PRODUCT_PRINCIPLES.md) — P0 产品原则  
> - [DEVELOPMENT_RULES.md](./DEVELOPMENT_RULES.md) — P1 开发规则与变更流程  
> - [AGENTS.md](./AGENTS.md) — P2 AI / 协作者入口  
> - [README.md](./README.md) — P3 本简介  
>
> **其他所有说明文档** → [`docs/`](./docs/)（台账：[`docs/records/`](./docs/records/)）  

原则：**一切站在用户角度**；功能必须好用、高效。  
**每一次修复**须同时用**产品经理 + 架构师**视角，**禁止修修补补**（见 P0 第七条）。  
**技能**分四层（引擎能力 / 平台元技能 / 行业技能包 / 用户扩展），**禁止**「系统 skill vs 律师 skill」二分；技能页对预装只展示介绍+教程，用户技能才可编辑原文（见 P0 第八条）。  
**代码须高效、无冗余；改完即清旧**——被替换的实现、死代码、失效注释与过时入口不得留尸（见 P0 第九条）。  
变更必须走完 **方案 → 实施 → 测试 → 验收** 并写入 `docs/records/`，否则视为未完成。  
与上述文档冲突的说明一律以产品原则为准。  
**禁止**在仓库根目录再增加其他 `*.md`。

---

## 用户怎么用

开箱路径（交付约束，不是定位）：

1. 安装 `乐彼AI-超级律师`（macOS `.dmg` / Windows 安装包）  
2. 首次启动填写 **AI API Key**  
3. 开始当天的工作：点选场景，或拖入合同 / 判决等材料提问（入口之一）  
4. 需要归档时，点回复下方 **导出 Word**（默认到桌面「乐彼AI-超级律师」）  

技能已预装；文件在本机处理。数据目录：**`~/.lebi-superlawyer/`**（与通用 Hermes 的 `~/.small-rust-hermes` 隔离；可用 `HERMES_DATA_DIR` 覆盖。若有 `~/.lebi-law` 或更早的律师数据，首次启动会复制到新目录）。

---

## 开发者：构建安装包

```bash
# 依赖：Rust、Node；打 dmg 时另需 tauri-cli
cargo install tauri-cli --version "^2.0" --locked

# 运行 GUI（必须先 build 前端到 ui/dist；不要依赖 5173）
cd crates/hermes-gui/ui && npm install && npm run build && cd ../../..
cargo run -p hermes-gui

# macOS DMG
scripts/build-dmg.sh

# Windows NSIS（在 Windows 上）
scripts/build-windows.sh
```

> **白屏 / localhost:5173**：本应用默认从 `crates/hermes-gui/ui/dist` 加载界面，**不需要** Vite 开发服务器。若 Web Inspector 报无法连接 5173，请更新代码后重新 `npm run build` 再 `cargo run -p hermes-gui`。

可选签名与公证：见 `scripts/macos-sign-env.example` 与 `scripts/build-dmg.sh` 头部注释。

### 仓库结构（简）

| 路径 | 含义 |
|------|------|
| `crates/hermes-gui` | 律师桌面应用（主交付） |
| `products/law-hermes/src/skills` | 律师技能 Markdown 源（嵌入 GUI） |
| `crates/*` | 共享 AI 引擎 |
| `scripts/` | 打包脚本 |

引擎另含 CLI / 消息渠道等能力，**不是**律师产品主路径；见 `AGENTS.md`。

---

## 许可证

见 [LICENSE](./LICENSE)。
