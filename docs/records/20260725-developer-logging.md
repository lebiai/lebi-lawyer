# 变更记录：开发者完整步骤日志

| 字段 | 内容 |
|------|------|
| **编号** | `20260725-developer-logging` |
| **日期** | 2026-07-25 |
| **状态** | **已验收**（用户验收通过 · 2026-07-25） |
| **关联** | 用户：需要给开发者看的完整步骤日志以定位问题 |

---

## 0. 用户价值

- **谁用：** 开发者 / 支持排查  
- **收益：** 每步关键操作落盘，复现「模板截断 / 权限 / 回合失败」时可对日志  

---

## 0b/0c

- **路径：** 启动即双写 stderr + `~/.small-rust-hermes/logs/lebi.YYYY-MM-DD`  
- **根因：** 原先仅 `fmt::init()` 打终端，打包后不可见、无持久化  
- **非补丁：** 统一 logging 模块 + 关键路径 instrumentation  

---

## 2. 实施

- `hermes-gui/src/logging.rs` + `tracing-appender`  
- chat / turn / session / template render 补 `tracing`  
- `docs/developer-logging.md`  

---

## 3. 基线

- [x] 启动后 `logs/` 下有当日文件  
- [x] 发消息后日志含 `send_message` / `run_turn` / `tool exec`  
- [x] `HERMES_LOG=debug` 可调  

---

## 4. 验收

- **手工：** 用户验收通过 · 2026-07-25
  
