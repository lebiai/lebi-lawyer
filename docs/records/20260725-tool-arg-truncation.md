# 变更记录：工具参数截断（file_template_render）与同类加固

| 字段 | 内容 |
|------|------|
| **编号** | `20260725-tool-arg-truncation` |
| **日期** | 2026-07-25 |
| **状态** | **已验收**（用户验收通过 · 2026-07-25） |
| **关联** | 用户：按模板生成失败 `Tool call truncated... file_template_render` |

---

## 0. 用户价值

- 按会议纪要等母版生成不再因「参数太长」失败  
- 错误提示为中文可执行步骤  

---

## 0b. 产品经理

- **根因用户语言：** AI 把整篇纪要塞进工具参数，模型输出长度不够，参数半截失败  
- **正确路径：** 短字段 values + 长正文先写文件再 `content_path`  
- **成功：** 再跑「按模板生成」能出 docx  

---

## 0c. 架构师

- **根因：** tool_use 的 input JSON 与 assistant 文本共享 max_tokens；超长 content_markdown/values 触发 `truncated_tool_ids`  
- **正确默认：** 大 payload 走工作区文件引用，不走 tool 参数  
- **同类：** write/edit/knowledge_save 同样风险  

---

## 2. 实施

| 改动 | 说明 |
|------|------|
| `content_path` / `values_path` | render 从文件读填充内容 |
| 内联长度校验 | 过长直接中文报错指引 |
| 截断提示中文化 | `truncated_tool_hint` 按工具给步骤 |
| context / 草稿 / write 描述 | 强制短参数纪律 |

---

## 3. 基线

- [x] 按会议纪要模板生成成功  
- [x] 若仍失败，提示含 content_path 步骤（中文）  
- [x] 单元测试 user_file 通过  

---

## 4. 验收

- **手工：** 用户验收通过 · 2026-07-25
  
