---
name: "法律备忘录"
description: "对内/对客法律问题分析备忘录结构，可直接导出 Word 归档"
category: "legal"
tags: ["备忘录", "法律意见", "memo", "法律"]
variables:
  - name: "title"
    label: "备忘录标题"
    type: "string"
    required: true
    placeholder: "例如：关于某合同解除权的法律分析"
  - name: "client"
    label: "致送对象"
    type: "string"
    required: false
    default: "内部讨论"
  - name: "date"
    label: "日期"
    type: "string"
    required: true
  - name: "author"
    label: "拟稿"
    type: "string"
    required: false
    default: "乐彼AI-超级律师"
  - name: "question"
    label: "法律问题"
    type: "markdown"
    required: true
  - name: "facts"
    label: "事实概要"
    type: "markdown"
    required: true
  - name: "analysis"
    label: "法律分析"
    type: "markdown"
    required: true
  - name: "conclusion"
    label: "结论与建议"
    type: "markdown"
    required: true
---

# 法律备忘录

**致：** {{client}}  
**日期：** {{date}}  
**拟稿：** {{author}}  
**主题：** {{title}}

---

## 一、问题陈述

{{question}}

## 二、事实概要

{{facts}}

## 三、法律分析

{{analysis}}

## 四、结论与建议

{{conclusion}}

---

**免责声明：** 本备忘录由 AI 辅助生成，供法律专业人士参考，不构成正式法律意见或律师事务所出具的法律意见书。最终决策请结合完整案卷与执业律师判断。
