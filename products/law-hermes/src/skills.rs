//! 自动安装律师技能包
//! 启动时将技能写入 ~/.small-rust-hermes/industry-skills/
//! 这些技能会被标记为 Scope::Industry，只读显示。

use std::path::Path;

pub fn auto_install(industry_root: &Path) {
    let skills_data: &[(&str, &str)] = &[
        ("contract-review", include_str!("./skills/contract-review/SKILL.md")),
        ("case-analysis", include_str!("./skills/case-analysis/SKILL.md")),
        ("legal-memo", include_str!("./skills/legal-memo/SKILL.md")),
        ("regulation-check", include_str!("./skills/regulation-check/SKILL.md")),
        ("litigation-strategy", include_str!("./skills/litigation-strategy/SKILL.md")),
    ];

    for (name, raw) in skills_data {
        let target = industry_root.join(name).join("SKILL.md");

        // 内容相同则跳过；不同则覆盖（随应用升级更新技能）
        if target.exists() {
            if let Ok(existing) = std::fs::read_to_string(&target) {
                if existing == *raw {
                    tracing::info!(skill = %name, "已是最新, 跳过");
                    continue;
                }
            }
        }

        if let Some(parent) = target.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                tracing::warn!(skill = %name, error = %e, "创建目录失败");
                continue;
            }
        }

        match std::fs::write(&target, raw) {
            Ok(_) => tracing::info!(skill = %name, path = %target.display(), "律师技能安装/更新成功"),
            Err(e) => tracing::warn!(skill = %name, error = %e, "技能写入失败"),
        }
    }

    println!("✅ 律师技能包已加载");
}
