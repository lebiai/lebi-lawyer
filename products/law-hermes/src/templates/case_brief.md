---
name: "案件简报"
description: "案件要素速览：当事人、争议焦点、程序节点、下一步工作"
category: "legal"
tags: ["案件", "简报", "诉讼", "办案"]
variables:
  - name: "case_name"
    label: "案件简称"
    type: "string"
    required: true
  - name: "case_no"
    label: "案号"
    type: "string"
    required: false
  - name: "court"
    label: "法院/仲裁机构"
    type: "string"
    required: false
  - name: "parties"
    label: "当事人"
    type: "markdown"
    required: true
  - name: "procedure"
    label: "程序阶段"
    type: "string"
    required: false
    placeholder: "一审/二审/执行/谈判"
  - name: "focus"
    label: "争议焦点"
    type: "markdown"
    required: true
  - name: "status"
    label: "当前状态"
    type: "markdown"
    required: true
  - name: "next_steps"
    label: "下一步工作"
    type: "markdown"
    required: true
  - name: "date"
    label: "更新日期"
    type: "string"
    required: true
---

# 案件简报：{{case_name}}

**更新日期：** {{date}}  
**案号：** {{case_no}}  
**法院/机构：** {{court}}  
**程序阶段：** {{procedure}}

## 一、当事人

{{parties}}

## 二、争议焦点

{{focus}}

## 三、当前状态

{{status}}

## 四、下一步工作

{{next_steps}}
