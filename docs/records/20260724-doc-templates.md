# 变更记录：文件模板 + 按模板生成文档

| 字段 | 内容 |
|------|------|
| **编号** | `20260724-doc-templates` |
| **日期** | 2026-07-24 |
| **状态** | 已验收 |
| **关联** | 材料页第三入口；用户「按照 xxx 模板生成文档」 |

---

## 0. 用户价值

律师可从「材料 → 文件模板」选模板，或在对话说「按法律备忘录模板写…」，生成可导出 Word 的正式文稿。

---

## 0b/0c

- **产品：** 三入口：聊天上传 / 我的卷宗 / **文件模板**；生成走对话+工具  
- **架构：** 复用 `hermes-templates` + `template_*` 工具；律师模板 `include_str!` 补齐安装；GUI 薄 `templates_list/get`  

---

## 实施

- 律师模板：法律备忘录、合同审查意见书、案件简报  
- `industry_templates::ensure_law_templates`  
- 材料页模板列表 +「用此模板生成」  
- system 纪律：按模板时 list/get/render  
- 对话预填文案  

---

## 测试

- cargo check hermes-gui  
- npm run build  
