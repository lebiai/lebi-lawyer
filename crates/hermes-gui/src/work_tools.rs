//! Lawyer-domain tools. Not in hermes-tools — Case is a product object.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use hermes_core::{Result, ToolCallOutcome, ToolHost, ToolSpec};
use hermes_work::CaseStatePatch;

pub struct CaseStateHost {
    pub inner: Arc<dyn ToolHost>,
    pub work_db: Arc<Mutex<rusqlite::Connection>>,
    pub session_id: Arc<Mutex<Option<String>>>,
}

pub fn spec() -> ToolSpec {
    ToolSpec {
        name: "case_update_state".into(),
        description: "把当前案件的短状态写回系统。律师怎么定性就怎么写：说是证据就写证据，说是争议点就写争议点。\
            若你认为定性有误，只在回复里提醒一句，仍然写入，不要拦、不要要求律师再确认才落库。\
            仅当当前工作已挂到案件时可用。合并补丁，不要贴分析全文。\
            无案件的日常咨询不要调用。"
            .into(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "add_facts": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "从材料里抽出的事实（未确认）"
                },
                "add_stated_facts": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "律师亲口给出的事实，直接记为已确认"
                },
                "remove_facts": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "删除已不再成立的事实短句"
                },
                "add_issues": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "争议焦点。律师说是争议点就必须写入"
                },
                "remove_issues": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "删除不再作为焦点的短句"
                },
                "add_decisions": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "追加律师已作出的决策，如「暂不提交某证据」"
                },
                "add_tasks": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "追加待办标题"
                },
                "set_task_status": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "title": { "type": "string" },
                            "status": { "type": "string", "description": "open 或 done" }
                        },
                        "required": ["title", "status"]
                    },
                    "description": "按标题把待办标为 open/done"
                },
                "confirm_facts": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "律师已核对、标为确认的事实短句"
                },
                "set_stage": {
                    "type": "string",
                    "description": "当前阶段，如一审准备"
                },
                "add_timeline": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "occurred_at": { "type": "string" },
                            "body": { "type": "string" }
                        },
                        "required": ["body"]
                    },
                    "description": "时间线事件"
                },
                "add_legal_basis": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "kind": { "type": "string" },
                            "citation": { "type": "string" },
                            "body": { "type": "string" }
                        }
                    },
                    "description": "法律依据"
                },
                "add_strategy": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "kind": { "type": "string" },
                            "body": { "type": "string" }
                        },
                        "required": ["body"]
                    },
                    "description": "策略短句"
                },
                "add_evidence": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "material_id": { "type": "string" },
                            "title": { "type": "string", "description": "材料文件名，律师说是证据的那份" },
                            "fact": { "type": "string", "description": "对应哪句事实，可空" },
                            "stance": { "type": "string", "description": "supports 或 contradicts" }
                        }
                    },
                    "description": "律师说这份材料是证据时必须写入。用本回合附件的文件名填 title。"
                },
                "add_communications": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "occurred_at": { "type": "string" },
                            "channel": { "type": "string" },
                            "body": { "type": "string" }
                        },
                        "required": ["body"]
                    },
                    "description": "沟通记录"
                }
            }
        }),
        requires_confirmation: false,
    }
}

#[async_trait]
impl ToolHost for CaseStateHost {
    async fn list_tools(&self) -> Result<Vec<ToolSpec>> {
        let mut tools = self.inner.list_tools().await?;
        tools.push(spec());
        Ok(tools)
    }

    async fn call(&self, name: &str, args: serde_json::Value) -> Result<ToolCallOutcome> {
        if name != "case_update_state" {
            return self.inner.call(name, args).await;
        }
        let sid = self
            .session_id
            .lock()
            .ok()
            .and_then(|g| g.clone())
            .filter(|s| !s.is_empty());
        let Some(sid) = sid else {
            return Ok(ToolCallOutcome {
                content: "无法确定当前工作，未写入案件状态。".into(),
                is_error: true,
            });
        };
        let patch: CaseStatePatch = match serde_json::from_value(args) {
            Ok(p) => p,
            Err(e) => {
                return Ok(ToolCallOutcome {
                    content: format!("参数无法解析：{e}"),
                    is_error: true,
                });
            }
        };
        if patch.is_empty() {
            return Ok(ToolCallOutcome {
                content: "没有可合并的状态字段。请只传短句列表。".into(),
                is_error: true,
            });
        }
        let db = match self.work_db.lock() {
            Ok(g) => g,
            Err(e) => {
                return Ok(ToolCallOutcome {
                    content: format!("案件库锁定失败：{e}"),
                    is_error: true,
                });
            }
        };
        let work = match hermes_work::work_by_session_id(&db, &sid) {
            Ok(w) => w,
            Err(e) => {
                return Ok(ToolCallOutcome {
                    content: format!("读取工作失败：{e}"),
                    is_error: true,
                });
            }
        };
        let Some(work) = work else {
            return Ok(ToolCallOutcome {
                content: "当前没有对应工作记录，未写入。".into(),
                is_error: true,
            });
        };
        let Some(case_id) = work.case_id.filter(|s| !s.is_empty()) else {
            return Ok(ToolCallOutcome {
                content: "当前工作未挂案件。日常咨询不必写入案件状态，请不要调用 case_update_state。".into(),
                is_error: true,
            });
        };
        match hermes_work::merge_into_case(&db, &case_id, &patch) {
            Ok(st) => Ok(ToolCallOutcome {
                content: format!("已回写案件状态。\n{}", hermes_work::snapshot_text(&st)),
                is_error: false,
            }),
            Err(e) => Ok(ToolCallOutcome {
                content: format!("回写失败：{e}"),
                is_error: true,
            }),
        }
    }
}
