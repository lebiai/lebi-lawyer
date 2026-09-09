# 变更记录：安装包英文名 / 法规库必装 / DeepSeek 开箱 / 设置重整

| 字段 | 内容 |
|------|------|
| **编号** | `20260828-settings-deepseek-pack` |
| **日期** | 2026-08-28 |
| **状态** | 待验收 |
| **负责人** | Agent |
| **关联** | 用户五点意见 |

---

## 0. 用户价值

- **谁用：** 执业律师
- **痛点：** 安装包文件名是中文、法规库缺失还能半开、向导像开发者选模型、设置页堆在一起、左上角到期日吵
- **用完后：** 下载到的是 `LEBI-superlawyer_….dmg/.exe`；没法规库会明确失败；开箱只填 DeepSeek Key；设置是三张卡片

---

## 0b. 产品经理

| # | 改后 |
|---|------|
| 1 | 安装包文件名英文；窗口/应用内仍中文品牌 |
| 2 | 法规库缺失 → 启动失败对话框，不进半残界面 |
| 3 | 向导与设置只谈 DeepSeek Key；内部仍走 Anthropic 兼容协议 |
| 4 | **不做** Logo 百分比环（见方案）；**去掉**侧栏到期文字 |
| 5 | 设置：① DeepSeek ② 授权 ③ 版本；高级只留语言/工作区路径 |

**不做：** 进度环；不把 Token/权限/反思放回律师默认设置。

---

## 0c. 架构师

- 安装包名：打包后把产物改名为 `LEBI-superlawyer_*`，不改窗口 title
- 法规库：`AppState` 打不开语料即 `Err`；脚本缺 sqlite 失败（Windows 原先只 WARN）
- DeepSeek：默认 toml + complete_setup 写入 `anthropic` + `https://api.deepseek.com/anthropic` + `deepseek-chat`
- 设置：分区保存 Key，不再一张表保存全部开发项

---

## 0d. 代码面清单

| 面 | 必须动 | 证据 |
|----|--------|------|
| 行为 | `state.rs` 语料必有；`config.rs` DeepSeek 默认；向导/设置 | |
| 对端 | complete_setup 固定 DeepSeek；build 脚本改名+Windows 语料失败 | |
| 旧实现 | 向导双供应商；设置大表单；侧栏到期字 | |
| UI 零件 | Settings 卡片 + Button/Field | |
| 核对 | `cargo test -p hermes-llm`；`npm run build` | |

---

## 1. 方案

Logo 环：品牌被进度条圈住，试用 3 天会一直像「快没了」。到期放设置与锁定页。侧栏 Logo 保持干净。
