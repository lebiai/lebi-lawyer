---
name: "合同审查意见书"
description: "合同审查正式意见书结构：总体评价、风险条款、修改建议、谈判策略"
category: "legal"
tags: ["合同", "审查", "意见书", "风险"]
variables:
  - name: "contract_name"
    label: "合同名称"
    type: "string"
    required: true
  - name: "contract_type"
    label: "合同类型"
    type: "string"
    required: false
    placeholder: "买卖/服务/租赁等"
  - name: "our_side"
    label: "我方地位"
    type: "string"
    required: true
    placeholder: "甲方/乙方/…"
  - name: "date"
    label: "审查日期"
    type: "string"
    required: true
  - name: "risk_level"
    label: "综合风险"
    type: "select"
    options: ["🔴 高风险", "🟡 中风险", "🟢 低风险"]
    required: true
  - name: "sign_advice"
    label: "是否建议签署"
    type: "select"
    options: ["建议签署", "修改后签署", "不建议签署"]
    required: true
  - name: "overall"
    label: "总体评价"
    type: "markdown"
    required: true
  - name: "risks"
    label: "主要风险条款"
    type: "markdown"
    required: true
  - name: "missing"
    label: "缺失条款建议"
    type: "markdown"
    required: false
  - name: "negotiation"
    label: "谈判策略建议"
    type: "markdown"
    required: false
---

# 合同审查意见书

**合同名称：** {{contract_name}}  
**合同类型：** {{contract_type}}  
**我方地位：** {{our_side}}  
**审查日期：** {{date}}  
**审查人：** 乐彼AI-超级律师

## 一、总体评价

{{overall}}

**综合风险等级：** {{risk_level}}  
**是否建议签署：** {{sign_advice}}

## 二、主要风险条款

{{risks}}

## 三、缺失条款建议

{{missing}}

## 四、谈判策略建议

{{negotiation}}

---

**免责声明：** 本意见书由 AI 辅助生成，供法律专业人士参考，不构成正式法律意见。最终决策请结合完整合同与执业律师判断。
