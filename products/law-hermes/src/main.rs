//! 乐彼AI-超级律师（LEBI-superlawyer）行业包入口
//!
//! 基于 Hermes 引擎，预装律师行业技能包。
//! 启动时自动安装律师技能，然后启动 Hermes CLI 聊天。

use std::path::PathBuf;

fn main() {
    // 1. 初始化日志
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("warn".parse().unwrap())
                .add_directive("law_hermes=info".parse().unwrap()),
        )
        .init();

    // 2. 数据根：默认 ~/.lebi-superlawyer（与通用 Hermes 的 ~/.small-rust-hermes 隔离）
    hermes_core::maybe_migrate_from_legacy();
    let _ = hermes_core::ensure_data_root();

    // 3. 加载配置
    let _config = match hermes_llm::Config::load_default_or_create() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ 配置加载失败: {e}");
            eprintln!(
                "请先配置 API Key: 编辑 {}/config.toml",
                hermes_core::data_root().display()
            );
            std::process::exit(1);
        }
    };

    let industry_root = hermes_core::data_path("industry-skills");
    std::fs::create_dir_all(&industry_root).expect("无法创建行业技能目录");

    // 4. 自动安装律师技能包（写入 industry root）
    println!("📚 正在加载律师技能包...");
    crate::skills::auto_install(&industry_root);

    // 5. 打印品牌信息
    println!("╔══════════════════════════════════════╗");
    println!("║     乐彼AI-超级律师 · LEBI-superlawyer    ║");
    println!("║     自进化 AI 引擎      ║");
    println!("╚══════════════════════════════════════╝");
    println!();
    println!("已加载技能:");
    println!("  📋 合同审查     — 审查合同风险条款");
    println!("  🔍 案例检索     — 检索相关判例");
    println!("  📝 法律备忘录   — 起草法律意见");
    println!("  ⚖️  合规检查     — 分析合规风险");
    println!("  🗡️  诉讼策略     — 诉讼方案分析");
    println!();

    // 6. 找到同目录下的 hermes 二进制并启动
    let hermes_bin = find_hermes_binary();
    match hermes_bin {
        Some(path) => {
            println!("🚀 正在启动 Hermes 引擎...");
            // 设置环境变量，告诉引擎行业技能目录位置
            let status = std::process::Command::new(&path)
                .arg("chat")
                .env("HERMES_INDUSTRY_SKILLS", &industry_root)
                .env("HERMES_INDUSTRY_SKILL_NAMES", "contract-review,case-analysis,legal-memo,regulation-check,litigation-strategy")
                .status()
                .expect("无法启动 Hermes 引擎");
            if !status.success() {
                eprintln!("❌ Hermes 引擎异常退出: {status}");
                std::process::exit(1);
            }
        }
        None => {
            println!("📌 技能已安装！请运行以下命令开始对话:");
            println!("   HERMES_INDUSTRY_SKILLS={} cargo run -p hermes-cli -- chat", industry_root.display());
            println!();
            println!("或直接使用已编译的 hermes 二进制:");
            println!("   HERMES_INDUSTRY_SKILLS={} hermes chat", industry_root.display());
        }
    }
}

mod skills;

/// 在 target 目录中查找 hermes 二进制
fn find_hermes_binary() -> Option<PathBuf> {
    // 1. 优先查找同目录下的 hermes
    if let Ok(exe) = std::env::current_exe() {
        let dir = exe.parent()?;
        // 同目录下的 hermes
        let sibling = dir.join("hermes");
        if sibling.exists() {
            return Some(sibling);
        }
        #[cfg(windows)]
        {
            let sibling_exe = dir.join("hermes.exe");
            if sibling_exe.exists() {
                return Some(sibling_exe);
            }
        }
    }

    // 2. 在 PATH 中查找
    if let Ok(path) = std::env::var("PATH") {
        for p in std::env::split_paths(&path) {
            let candidate = p.join("hermes");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }

    None
}
