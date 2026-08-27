# 变更记录：权限默认放行 + 历史过程假 loading

| 字段 | 内容 |
|------|------|
| **编号** | `20260725-permissions-and-history-process` |
| **日期** | 2026-07-25 |
| **状态** | **已验收**（用户验收通过 · 2026-07-25） |
| **关联** | 用户认可 P0：授权过多 + 历史「写入文件还在运行中」 |

---

## 0. 用户价值

- 办案主路径少弹窗（写卷宗、生成模板不打断）  
- 历史会话过程条不再假转圈  

---

## 0b. 产品经理

- **默认放行：** 读/分析、卷宗内 write/edit/mkdir/move/copy、模板 list/get/render/import  
- **仍确认：** bash、file_delete、MCP、propose_skill、knowledge_save/relate、subagent  
- **历史：** 打开旧会话，过程显示完成而非运行中  

---

## 0c. 架构师

- **假 loading 根因：** API 消息里 tool_result 在下一条 user；UI 只在 assistant 内配对 → 无 result 当 running  
- **正确路径：** `projectMessagesForUi` 合并；ProcessTrail 仅 `running===true` 转圈  
- **权限：** 扩展律师默认 allow；`extract_key_arg` 兼容 path/file_path  

---

## 2. 实施

| 文件 | 改动 |
|------|------|
| `utils/sessionMessages.ts` | 投影合并 tool_result |
| `chatStore.loadSession` | 使用投影 |
| `ProcessTrail` | 禁止历史假 spinner |
| `chat.rs` | 默认 allow 扩展 |
| `permissions.rs` | path 别名 |

---

## 3. 基线

- [x] 打开含工具历史的会话，无转圈  
- [x] 按模板生成 / 写 generated **不弹**写文件确认  
- [x] 删除文件 / bash 仍确认  

---

## 4. 验收

用户验收通过 · 2026-07-25。  
