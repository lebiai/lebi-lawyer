//! 获客·营销技能包（④ 用户技能）— 编译期嵌入，经「安装」写入用户技能目录。
//!
//! 与法律预装五技能（industry_skills）分离：默认不自动安装，不冲淡律师主场景。
//! 源码：`products/law-hermes/src/skills-marketing/`。

use std::path::Path;

/// (目录名, SKILL.md, GUIDE.md)
const MARKETING_SKILLS: &[(&str, &str, &str)] = &[
    (
        "wechat-article",
        include_str!(
            "../../../products/law-hermes/src/skills-marketing/wechat-article/SKILL.md"
        ),
        include_str!(
            "../../../products/law-hermes/src/skills-marketing/wechat-article/GUIDE.md"
        ),
    ),
    (
        "short-video-script",
        include_str!(
            "../../../products/law-hermes/src/skills-marketing/short-video-script/SKILL.md"
        ),
        include_str!(
            "../../../products/law-hermes/src/skills-marketing/short-video-script/GUIDE.md"
        ),
    ),
    (
        "web-data-collect",
        include_str!(
            "../../../products/law-hermes/src/skills-marketing/web-data-collect/SKILL.md"
        ),
        include_str!(
            "../../../products/law-hermes/src/skills-marketing/web-data-collect/GUIDE.md"
        ),
    ),
    (
        "prompt-engineer",
        include_str!(
            "../../../products/law-hermes/src/skills-marketing/prompt-engineer/SKILL.md"
        ),
        include_str!(
            "../../../products/law-hermes/src/skills-marketing/prompt-engineer/GUIDE.md"
        ),
    ),
    (
        "video-generate",
        include_str!(
            "../../../products/law-hermes/src/skills-marketing/video-generate/SKILL.md"
        ),
        include_str!(
            "../../../products/law-hermes/src/skills-marketing/video-generate/GUIDE.md"
        ),
    ),
];

/// 写入 User 技能目录（SKILL + GUIDE）。内容不同则覆盖，便于升级骨架。
/// 返回写入/更新的文件数。
pub fn install_to_user_skills(user_skills_root: &Path) -> usize {
    let mut written = 0;
    for (name, skill_md, guide_md) in MARKETING_SKILLS {
        let target_dir = user_skills_root.join(name);
        if let Err(e) = std::fs::create_dir_all(&target_dir) {
            tracing::warn!(skill = %name, error = %e, "创建营销技能目录失败");
            continue;
        }
        for (file_name, content, label) in [
            ("SKILL.md", *skill_md, "技能"),
            ("GUIDE.md", *guide_md, "指南"),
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
                continue;
            }
            match std::fs::write(&target, content) {
                Ok(_) => {
                    tracing::info!(
                        skill = %name,
                        file = file_name,
                        "营销{label}已安装/更新"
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

#[allow(dead_code)] // for future UI origin badges
pub fn is_marketing_skill(name: &str) -> bool {
    let key = name.trim();
    MARKETING_SKILLS.iter().any(|(n, _, _)| *n == key)
}

pub fn marketing_names() -> Vec<&'static str> {
    MARKETING_SKILLS.iter().map(|(n, _, _)| *n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_marketing_skills_nonempty() {
        for (name, skill, guide) in MARKETING_SKILLS {
            assert!(!skill.trim().is_empty(), "empty SKILL: {name}");
            assert!(!guide.trim().is_empty(), "empty GUIDE: {name}");
            assert!(
                skill.contains("name:") || skill.contains("name :"),
                "frontmatter name: {name}"
            );
        }
        assert_eq!(MARKETING_SKILLS.len(), 5);
    }

    #[test]
    fn install_writes_files() {
        let dir = std::env::temp_dir().join(format!(
            "hermes-mkt-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let n = install_to_user_skills(&dir);
        assert!(n >= 10, "expected 5 skills × 2 files, got {n}");
        for name in marketing_names() {
            assert!(dir.join(name).join("SKILL.md").is_file());
            assert!(dir.join(name).join("GUIDE.md").is_file());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
