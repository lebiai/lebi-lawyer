---
name: "项目总结"
description: "项目复盘与总结模板"
category: "report"
tags: ["项目", "总结", "复盘"]
variables:
  - name: "project_name"
    label: "项目名称"
    type: "string"
    required: true
  - name: "author"
    label: "作者"
    type: "string"
    required: true
  - name: "period"
    label: "项目周期"
    type: "string"
    required: true
    description: "例如 2026年1月 - 2026年6月"
  - name: "team_size"
    label: "团队规模"
    type: "string"
    default: ""
  - name: "role"
    label: "我的角色"
    type: "string"
    required: true
---

# 项目总结：{{project_name}}

**作者**: {{author}}  
**项目周期**: {{period}}  
**团队规模**: {{team_size}}  
**我的角色**: {{role}}

## 项目背景

## 项目目标

## 执行过程

### 阶段一

### 阶段二

## 核心成果

## 经验与教训

### 做得好的

### 可以改进的

## 个人成长

## 后续建议
