//! 律师行业技能包 — 编译期嵌入二进制，启动时自动安装。
//!
//! 技能内容与 `products/law-hermes/src/skills/` 同源（`include_str!`），
//! 打包后的 dmg/exe 不依赖源码目录。
//!
//! **双轨文案（P0 第八条）：**
//! - `SKILL.md` → 仅模型执行（写入 skill store）
//! - `GUIDE.md` → 仅技能页「介绍 + 如何使用」；同时写入安装目录便于排查，
//!   UI 优先用编译期嵌入内容（不依赖磁盘 GUIDE 是否存在）

use std::path::Path;

/// 嵌入的律师技能：(目录名, SKILL.md 全文, GUIDE.md 全文)
const EMBEDDED_SKILLS: &[(&str, &str, &str)] = &[
    (
        "contract-review",
        include_str!("../../../products/law-hermes/src/skills/contract-review/SKILL.md"),
        include_str!("../../../products/law-hermes/src/skills/contract-review/GUIDE.md"),
    ),
    (
        "case-analysis",
        include_str!("../../../products/law-hermes/src/skills/case-analysis/SKILL.md"),
        include_str!("../../../products/law-hermes/src/skills/case-analysis/GUIDE.md"),
    ),
    (
        "legal-memo",
        include_str!("../../../products/law-hermes/src/skills/legal-memo/SKILL.md"),
        include_str!("../../../products/law-hermes/src/skills/legal-memo/GUIDE.md"),
    ),
    (
        "regulation-check",
        include_str!("../../../products/law-hermes/src/skills/regulation-check/SKILL.md"),
        include_str!("../../../products/law-hermes/src/skills/regulation-check/GUIDE.md"),
    ),
    (
        "litigation-strategy",
        include_str!("../../../products/law-hermes/src/skills/litigation-strategy/SKILL.md"),
        include_str!("../../../products/law-hermes/src/skills/litigation-strategy/GUIDE.md"),
    ),
];

/// 将嵌入的律师技能安装到 `user_skills_root`：
/// - `SKILL.md`（模型用）
/// - `GUIDE.md`（用户可见介绍/教程；与 SKILL 同步更新）
///
/// 返回本次写入/更新的文件次数（SKILL + GUIDE 各计）。
pub fn install_embedded(user_skills_root: &Path) -> usize {
    let mut written = 0;
    for (name, skill_md, guide_md) in EMBEDDED_SKILLS {
        let target_dir = user_skills_root.join(name);
        if let Err(e) = std::fs::create_dir_all(&target_dir) {
            tracing::warn!(skill = %name, error = %e, "创建技能目录失败");
            continue;
        }

        for (file_name, content, label) in [
            ("SKILL.md", *skill_md, "技能"),
            ("GUIDE.md", *guide_md, "使用指南"),
        ] {
            let target = target_dir.join(file_name);
            let needs_write = if target.exists() {
                match std::fs::read_to_string(&target) {
                    Ok(existing) => existing != content,
                    Err(_) => true,
                }
            } else {
                true
            };

            if !needs_write {
                tracing::debug!(skill = %name, file = file_name, "已是最新, 跳过");
                continue;
            }

            match std::fs::write(&target, content) {
                Ok(_) => {
                    tracing::info!(
                        skill = %name,
                        path = %target.display(),
                        "律师{label}已安装/更新"
                    );
                    written += 1;
                }
                Err(e) => {
                    tracing::warn!(skill = %name, file = file_name, error = %e, "写入失败");
                }
            }
        }
    }
    written
}

/// 是否为产品预装的行业技能名（③）。
pub fn is_embedded(name: &str) -> bool {
    let key = name.trim();
    EMBEDDED_SKILLS.iter().any(|(n, _, _)| *n == key)
}

/// 预装技能的用户可见教程（GUIDE.md，编译期嵌入，保证非空）。
pub fn user_guide(name: &str) -> Option<&'static str> {
    let key = name.trim();
    EMBEDDED_SKILLS
        .iter()
        .find(|(n, _, guide)| *n == key && !guide.trim().is_empty())
        .map(|(_, _, g)| *g)
}

/// 嵌入技能数量（用于 UI / 调试）。
#[allow(dead_code)]
pub fn embedded_count() -> usize {
    EMBEDDED_SKILLS.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_embedded_skill_has_nonempty_guide() {
        for (name, skill, guide) in EMBEDDED_SKILLS {
            assert!(
                !skill.trim().is_empty(),
                "SKILL.md empty: {name}"
            );
            assert!(
                !guide.trim().is_empty(),
                "GUIDE.md empty: {name}"
            );
            assert!(
                guide.contains("怎么用") || guide.contains("如何"),
                "GUIDE.md should contain how-to section: {name}"
            );
            assert_eq!(user_guide(name).map(|g| g.trim().is_empty()), Some(false));
            assert!(is_embedded(name));
        }
    }

    #[test]
    fn install_writes_guide_md() {
        let dir = std::env::temp_dir().join(format!(
            "hermes-guide-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let n = install_embedded(&dir);
        assert!(n >= 10, "expected skill+guide writes, got {n}");
        for (name, _, guide) in EMBEDDED_SKILLS {
            let path = dir.join(name).join("GUIDE.md");
            let on_disk = std::fs::read_to_string(&path).expect("GUIDE.md written");
            assert_eq!(on_disk, *guide);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
