# 开发者日志（hermes-gui）

面向**开发排查**，不是律师产品功能。

## 位置

```
~/.small-rust-hermes/logs/lebi.YYYY-MM-DD
```

按日滚动（`tracing-appender` daily）。同时写 **stderr**（`cargo run` 可见）。

启动时终端会打印：

```text
[lebi] developer logs → /Users/…/.small-rust-hermes/logs (HERMES_LOG overrides filter)
```

## 级别

默认过滤器（无需配置）：

```text
info,hermes_gui=debug,hermes_tools=debug,hermes_turn=debug,hermes_llm=debug,hermes_store=debug,...
```

覆盖方式：

```bash
# 更详细
HERMES_LOG=debug cargo run -p hermes-gui

# 只看工具与回合
HERMES_LOG=warn,hermes_tools=trace,hermes_turn=debug cargo run -p hermes-gui

# 安静
HERMES_LOG=warn cargo run -p hermes-gui
```

## 已覆盖的关键步骤（示例）

| 步骤 | 日志关键字 |
|------|------------|
| 启动 / 前端资源 | `developer logging initialized`, `frontend index` |
| 发消息 | `send_message start` |
| 回合 | `run_turn begin` / `run_turn ok` / `run_turn failed` |
| 工具权限 | `tool auto-allowed` / `tool requires user confirmation` / `tool denied` |
| 工具执行 | `tool exec start` / `tool exec done` / `tool exec error` |
| 参数截断 | `tool call arguments truncated` |
| 模板生成 | `file_template_render start` / `ok` |
| 加载会话 | `load_session start` / `ok` |
| 用户确认 | `respond_confirm` |

## 注意

- 日志可能含路径、工具摘要；**勿提交含 API Key / 当事人隐私的日志到公开仓库**。  
- 生产 DMG 默认无终端；仍会写文件日志，便于从用户机器取 `logs/`。  
- 本模块**不是**律师 UI 里的「诊断导出」；那是后续产品项。  
