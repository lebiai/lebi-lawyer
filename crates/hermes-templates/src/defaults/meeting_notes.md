---
name: "会议纪要"
description: "会议记录与任务分配模板"
category: "memo"
tags: ["会议", "纪要", "记录"]
variables:
  - name: "title"
    label: "会议主题"
    type: "string"
    required: true
  - name: "date"
    label: "日期"
    type: "string"
    required: true
    description: "例如 2026-07-24"
  - name: "host"
    label: "主持人"
    type: "string"
    required: true
  - name: "attendees"
    label: "参会人员"
    type: "markdown"
    required: false
    placeholder: "列出参会人员名单"
---

# 会议纪要：{{title}}

**日期**: {{date}}  
**主持人**: {{host}}  
**参会人员**: {{attendees}}

## 会议目标

## 讨论内容

### 议题一

### 议题二

## 决议事项

## 待办任务

| 任务 | 负责人 | 截止日期 |
|------|--------|----------|
|      |        |          |

## 下次会议安排
