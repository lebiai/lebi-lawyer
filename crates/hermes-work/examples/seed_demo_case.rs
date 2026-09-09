//! Local demo case so the case page can be reviewed with full columns filled.
//! `cargo run -p hermes-work --example seed_demo_case`

use std::path::PathBuf;

use hermes_work::{
    confirm_case_fact, insert_case, insert_case_communication, insert_case_evidence,
    insert_case_fact, insert_case_issue, insert_case_legal_basis, insert_case_strategy,
    insert_case_timeline, insert_decision, insert_material, insert_output, insert_task, link_case,
    rebuild_derived_case, resolve_domain_db_path, set_case_stage, sha256_hex, Case, Decision,
    Material, Output, Task, ROLE_CLIENT_PROVIDED, ROLE_EVIDENCE, ROLE_FINAL_OUTPUT, ROLE_OPPOSING,
    SRC_CASE_INPUT, SRC_UPLOAD,
};

fn main() {
    let home = std::env::var("HOME").expect("HOME");
    let root = PathBuf::from(home).join(".lebi-superlawyer");
    let db_path = resolve_domain_db_path(&root);
    let db = hermes_work::init_db(&db_path).expect("open lebi.db");

    let mut cse = Case::new("张三诉星河科技劳动争议（演示卷宗）");
    cse.cause = "劳动合同纠纷".into();
    cse.stage = "一审准备".into();
    cse.parties_json =
        r#"[{"name":"张三","role":"原告"},{"name":"星河科技有限公司","role":"被告"}]"#.into();
    insert_case(&db, &cse).expect("insert case");
    set_case_stage(&db, &cse.id, "一审准备").expect("stage");
    let cid = cse.id.clone();

    let f_hire = insert_case_fact(
        &db,
        &cid,
        "张三于2022年3月1日入职星河科技，岗位为产品经理",
        "unconfirmed",
    )
    .unwrap();
    confirm_case_fact(&db, &f_hire).unwrap();
    let f_contract = insert_case_fact(
        &db,
        &cid,
        "双方签订书面劳动合同，约定月薪25000元、工作地点上海",
        "unconfirmed",
    )
    .unwrap();
    confirm_case_fact(&db, &f_contract).unwrap();
    let f_rules = insert_case_fact(
        &db,
        &cid,
        "公司主张张三严重违纪，但尚未出示规章制度签收记录",
        "unconfirmed",
    )
    .unwrap();
    let _f_notice = insert_case_fact(
        &db,
        &cid,
        "解除前三十日是否已书面通知仍待核对",
        "unconfirmed",
    )
    .unwrap();

    for issue in [
        "解除劳动合同是否合法",
        "违法解除的赔偿金如何计算",
        "竞业限制是否成立、补偿是否已支付",
    ] {
        insert_case_issue(&db, &cid, issue).unwrap();
    }

    for (d, body) in [
        ("2022-03-01", "入职并签订劳动合同"),
        ("2024-11-08", "公司以不胜任为由调岗，张三未签字确认"),
        ("2025-01-15", "公司发出《解除劳动合同通知书》"),
        ("2025-02-10", "张三申请劳动仲裁"),
        ("2026-03-20", "一审立案，本案进入一审准备"),
    ] {
        insert_case_timeline(&db, &cid, d, body).unwrap();
    }

    let mat_contract = put_mat(
        &db,
        &root,
        "劳动合同.pdf",
        "application/pdf",
        b"%PDF-1.4 demo labor contract",
        ROLE_EVIDENCE,
    );
    let mat_notice = put_mat(
        &db,
        &root,
        "解除劳动合同通知书.pdf",
        "application/pdf",
        b"%PDF-1.4 demo termination notice",
        ROLE_CLIENT_PROVIDED,
    );
    let mat_pay = put_mat(
        &db,
        &root,
        "工资流水.xlsx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        b"PK demo payroll",
        ROLE_EVIDENCE,
    );
    let mat_att = put_mat(
        &db,
        &root,
        "考勤记录.xlsx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        b"PK demo attendance",
        ROLE_EVIDENCE,
    );
    let mat_opp = put_mat(
        &db,
        &root,
        "对方答辩状.docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        b"PK demo defence",
        ROLE_OPPOSING,
    );
    for m in [&mat_contract, &mat_notice, &mat_pay, &mat_att, &mat_opp] {
        link_case(&db, &m.id, &cid).unwrap();
    }
    insert_case_evidence(&db, &cid, &mat_contract.id, Some(&f_contract), "supports").unwrap();
    insert_case_evidence(&db, &cid, &mat_pay.id, Some(&f_contract), "supports").unwrap();
    insert_case_evidence(&db, &cid, &mat_notice.id, Some(&f_hire), "supports").unwrap();
    insert_case_evidence(&db, &cid, &mat_opp.id, Some(&f_rules), "contradicts").unwrap();
    insert_case_evidence(&db, &cid, &mat_att.id, None, "supports").unwrap();

    insert_case_legal_basis(
        &db,
        &cid,
        "法律",
        "劳动合同法第四十七条",
        "经济补偿按工作年限，每满一年支付一个月工资",
    )
    .unwrap();
    insert_case_legal_basis(
        &db,
        &cid,
        "法律",
        "劳动合同法第八十七条",
        "违法解除应支付二倍经济补偿的赔偿金",
    )
    .unwrap();
    insert_case_legal_basis(
        &db,
        &cid,
        "司法解释",
        "劳动争议司法解释（一）第三十六条",
        "竞业限制补偿约定不明时的处理",
    )
    .unwrap();

    insert_case_strategy(&db, &cid, "主张", "主攻违法解除，竞业限制作备位请求").unwrap();
    insert_case_strategy(
        &db,
        &cid,
        "举证",
        "先固定规章制度未经民主程序、未经签收的事实",
    )
    .unwrap();
    insert_case_strategy(&db, &cid, "调解", "调解底线：N+1 另加三个月工资").unwrap();

    let mut d1 = Decision::new("暂不提交张三与前同事的微信聊天记录");
    d1.reason = "可能暴露其他在职情况，对违纪抗辩不利".into();
    d1.actor = "律师".into();
    d1.case_id = Some(cid.clone());
    insert_decision(&db, &d1).unwrap();
    let mut d2 = Decision::new("本案按仲裁裁决起诉一审路径推进，暂不申请行为保全");
    d2.reason = "解除已发生，保全对恢复劳动关系帮助有限".into();
    d2.actor = "律师".into();
    d2.case_id = Some(cid.clone());
    insert_decision(&db, &d2).unwrap();

    for (title, status) in [
        ("整理工资流水与考勤，做加班对照表", "open"),
        ("起草仲裁申请书并核对请求权基础", "open"),
        ("核对竞业限制条款是否有效、补偿是否支付", "open"),
        ("已约见张三做事实核对", "done"),
    ] {
        let mut t = Task::new(title);
        t.case_id = Some(cid.clone());
        t.status = status.into();
        insert_task(&db, &t).unwrap();
    }

    let opinion = put_mat(
        &db,
        &root,
        "违法解除法律意见.docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        b"PK demo legal opinion",
        ROLE_FINAL_OUTPUT,
    );
    link_case(&db, &opinion.id, &cid).unwrap();
    let mut o1 = Output::new("legal_opinion", "关于张三被违法解除的法律意见");
    o1.case_id = Some(cid.clone());
    o1.material_id = Some(opinion.id.clone());
    insert_output(&db, &o1).unwrap();
    let mut o2 = Output::new("legal-memo", "劳动仲裁申请书（草稿）");
    o2.case_id = Some(cid.clone());
    insert_output(&db, &o2).unwrap();

    insert_case_communication(
        &db,
        &cid,
        "2026-03-22",
        "电话",
        "张三确认解除当天未收到书面通知原件，仅微信图片",
    )
    .unwrap();
    insert_case_communication(
        &db,
        &cid,
        "2026-04-03",
        "微信",
        "对方代理律师催告于本周五前补充证据目录",
    )
    .unwrap();
    insert_case_communication(
        &db,
        &cid,
        "2026-04-18",
        "面谈",
        "与张三核对加班事实，其称钉钉记录在公司侧，个人无法导出",
    )
    .unwrap();

    rebuild_derived_case(&db, &cid).unwrap();
    println!("seeded case id={} title={}", cse.id, cse.title);
}

fn put_mat(
    db: &rusqlite::Connection,
    root: &std::path::Path,
    name: &str,
    mime: &str,
    bytes: &[u8],
    role: &str,
) -> Material {
    let sha = sha256_hex(bytes);
    let mut m = Material::new(name, SRC_UPLOAD, "", mime, &sha);
    m.source = SRC_CASE_INPUT.into();
    m.role = role.into();
    m.size_bytes = bytes.len() as i64;
    m.persist = "persistent".into();
    let rel = format!("materials/original/{}/{name}", m.id);
    m.rel_path = rel.clone();
    let path = root.join(&rel);
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).unwrap();
    }
    std::fs::write(&path, bytes).unwrap();
    insert_material(db, &m).unwrap();
    m
}
