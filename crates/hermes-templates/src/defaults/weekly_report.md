---
name: "周报"
description: "每周工作汇报模板"
category: "report"
tags: ["周报", "汇报", "工作"]
variables:
  - name: "author"
    label: "作者"
    type: "string"
    required: true
    placeholder: "请输入姓名"
  - name: "week_range"
    label: "周次范围"
    type: "string"
    required: true
    description: "例如 2026年第30周(7/20-7/24)"
  - name: "department"
    label: "部门"
    type: "select"
    options: ["技术部", "产品部", "市场部", "运营部"]
    default: "技术部"
---

# {{author}} 周报 ({{week_range}})

**部门**: {{department}}

## 本周工作内容

### 1. 重点工作

### 2. 日常事务

## 工作成果与亮点

## 遇到的问题与解决方案

## 下周计划

## 需要协调的事项
