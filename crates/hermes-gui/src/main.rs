#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod attachment_read;
mod case_analysis_gate;
mod commands;
mod context;
mod error;
mod events;
mod industry_skills;
mod industry_templates;
mod logging;
mod marketing_skills;
mod state;
mod work_tools;

use state::AppState;
use tauri::Manager;

/// Show a native dialog when the app crashes during startup.
/// macOS: AppleScript dialog. Windows: MessageBox. Else: stderr only.
fn show_crash_dialog(title: &str, message: &str) {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        // AppleScript breaks on raw newlines/backslashes — sanitize first.
        let safe_msg = message
            .replace('\\', "\\\\")
            .replace('"', "'")
            .replace('\n', " | ")
            .chars()
            .take(500)
            .collect::<String>();
        let safe_title = title.replace('"', "'").replace('\n', " ");
        let _ = Command::new("osascript")
            .args([
                "-e",
                &format!(
                    r#"display dialog "{safe_msg}" with title "{safe_title}" buttons {{"OK"}} default button "OK" with icon stop"#
                ),
            ])
            .output();
    }
    #[cfg(target_os = "windows")]
    {
        #[link(name = "user32")]
        extern "system" {
            fn MessageBoxW(
                hwnd: *mut core::ffi::c_void,
                lp_text: *const u16,
                lp_caption: *const u16,
                u_type: u32,
            ) -> i32;
        }
        const MB_OK: u32 = 0x0000_0000;
        const MB_ICONERROR: u32 = 0x0000_0010;
        fn wide(s: &str) -> Vec<u16> {
            s.encode_utf16().chain(std::iter::once(0)).collect()
        }
        let text = wide(&format!("{title}\n\n{message}"));
        let caption = wide(title);
        // SAFETY: valid null-terminated UTF-16 strings; HWND(0) = no owner.
        unsafe {
            MessageBoxW(
                core::ptr::null_mut(),
                text.as_ptr(),
                caption.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    eprintln!("[FATAL] {}: {}", title, message);
}

fn main() {
    // Set up panic hook to show a dialog instead of silent crash
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            format!("{:?}", info.location())
        };
        show_crash_dialog("乐彼AI-超级律师 — 启动失败", &msg);
        default_hook(info);
    }));

    let log_dir = logging::init_developer_logging();
    eprintln!(
        "[lebi] developer logs → {} (HERMES_LOG overrides filter)",
        log_dir.display()
    );

    // Dev-only guard: fail fast if the frontend was never built.
    // Release bundles embed ui/dist into the binary via tauri::generate_context!,
    // so a disk check against the build-machine path must never run on user machines
    // (it silently killed packaged apps built on CI: the path only exists on the builder).
    #[cfg(debug_assertions)]
    {
        let index = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/dist/index.html");
        let app_js = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/dist/assets/app.js");
        tracing::info!(
            exists = index.exists(),
            path = %index.display(),
            "frontend index.html"
        );
        tracing::info!(
            exists = app_js.exists(),
            path = %app_js.display(),
            "frontend app.js"
        );
        eprintln!(
            "[lebi] frontend index exists={} path={}",
            index.exists(),
            index.display()
        );
        eprintln!(
            "[lebi] frontend app.js exists={} path={}",
            app_js.exists(),
            app_js.display()
        );
        if !index.exists() || !app_js.exists() {
            let msg = format!(
                "前端界面文件缺失，窗口会白屏。\n\n请在项目里执行：\n  cd crates/hermes-gui/ui && npm install && npm run build\n\n然后重新运行 cargo run -p hermes-gui\n\nindex: {}\napp.js: {}",
                index.display(),
                app_js.display()
            );
            show_crash_dialog("乐彼AI-超级律师 — 前端未构建", &msg);
            eprintln!("{msg}");
            std::process::exit(1);
        }
    }

    let rt = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            tracing::error!(error = %e, "tokio runtime failed");
            let msg = format!("Tokio 运行时创建失败: {}", e);
            show_crash_dialog("乐彼AI-超级律师 — 启动失败", &msg);
            eprintln!("{}", msg);
            std::process::exit(1);
        }
    };

    tracing::info!("starting tauri builder");
    tauri::Builder::default()
        .setup(move |app| {
            // Phase C: resolve 法规库 from Tauri $RESOURCE before AppState init
            let mut corpus_extras: Vec<std::path::PathBuf> = Vec::new();
            match app.path().resource_dir() {
                Ok(dir) => {
                    let p = dir.join("law-corpus.sqlite");
                    tracing::info!(
                        resource_dir = %dir.display(),
                        corpus_exists = p.is_file(),
                        "tauri resource_dir"
                    );
                    eprintln!(
                        "[lebi] resource_dir={} law-corpus.sqlite exists={}",
                        dir.display(),
                        p.is_file()
                    );
                    corpus_extras.push(p);
                }
                Err(e) => {
                    tracing::warn!(error = %e, "tauri resource_dir unavailable");
                }
            }

            let state = match rt.block_on(AppState::init_with_corpus_extras(&corpus_extras)) {
                Ok(s) => {
                    tracing::info!(
                        law_corpus = s.law_corpus.is_some(),
                        "AppState::init ok"
                    );
                    s
                }
                Err(e) => {
                    tracing::error!(error = %e, "AppState::init failed");
                    let msg = format!(
                        "{e}\n\n若提示法规库，请重新安装完整安装包（不要只拷贝一个程序文件）。\n配置目录：~/.lebi-superlawyer/"
                    );
                    show_crash_dialog("乐彼AI-超级律师 — 无法启动", &msg);
                    eprintln!("{msg}");
                    return Err(e.into());
                }
            };
            app.manage(state);

            if let Some(window) = app.get_webview_window("main") {
                // Force load built assets (ui/dist) via tauri:// protocol.
                // Without this, debug builds that still had devUrl tried http://localhost:5173
                // and produced a blank window when Vite was not running.
                match window.url() {
                    Ok(url) => {
                        tracing::info!(%url, "initial webview url");
                        eprintln!("[lebi] initial webview url = {url}");
                        if url.scheme() == "http" || url.scheme() == "https" {
                            if let Ok(host) = url.host_str().ok_or(()) {
                                if host == "localhost" || host == "127.0.0.1" {
                                    tracing::warn!(
                                        "refusing localhost dev server; navigate tauri://localhost/"
                                    );
                                    eprintln!(
                                        "[lebi] refusing localhost dev server; navigating to tauri://localhost/"
                                    );
                                    if let Ok(app_url) = "tauri://localhost/".parse() {
                                        let _ = window.navigate(app_url);
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, "could not read webview url");
                        eprintln!("[lebi] could not read webview url: {e}");
                    }
                }

                let _ = window.set_title(hermes_core::PRODUCT_NAME_ZH);
                #[cfg(debug_assertions)]
                {
                    window.open_devtools();
                }
                let _ = window.show();
                let _ = window.set_focus();

                if std::env::var("LEBI_UI_DIAG").ok().as_deref() == Some("1") {
                    eprintln!("[lebi] LEBI_UI_DIAG=1 → diag.html");
                    let _ = window.eval("window.location.replace('diag.html')");
                } else {
                    let _ = window.eval(
                        r#"
                        setTimeout(function () {
                          try {
                            var root = document.getElementById('root');
                            var mounted = window.__LEBI_UI_MOUNTED__;
                            var href = String(location.href || '');
                            if (href.indexOf('localhost:5173') !== -1 || href.indexOf('127.0.0.1:5173') !== -1) {
                              document.body.style.background = '#fef2f2';
                              document.body.innerHTML =
                                '<div style="font-family:system-ui;padding:2rem;color:#991b1b;max-width:28rem;margin:10vh auto">' +
                                '<h1 style="font-size:1.2rem">连错了地址：Vite 5173</h1>' +
                                '<p>当前页在尝试打开开发服务器，但 5173 未启动，所以白屏。</p>' +
                                '<p>请完全退出后重新 <code>cargo run -p hermes-gui</code>（已改为默认加载 ui/dist）。</p>' +
                                '<p style="font-size:12px;color:#64748b">' + href + '</p></div>';
                              return;
                            }
                            if (root && root.childNodes.length === 0 && !mounted) {
                              document.body.style.background = '#fef2f2';
                              document.body.innerHTML =
                                '<div style="font-family:system-ui;padding:2rem;max-width:28rem;margin:10vh auto;color:#991b1b">' +
                                '<h1 style="font-size:1.2rem">界面未加载</h1>' +
                                '<p>请先执行：<code>cd crates/hermes-gui/ui && npm run build</code> 再启动。</p>' +
                                '<p style="font-size:12px;color:#64748b">location: ' + href + '</p></div>';
                            }
                          } catch (e) { console.error(e); }
                        }, 3500);
                        "#,
                    );
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::chat::send_message,
            commands::chat::cancel_stream,
            commands::chat::respond_confirm,
            commands::session::list_sessions,
            commands::session::new_session,
            commands::session::load_session,
            commands::session::delete_session,
            commands::session::rename_session,
            commands::work::list_works,
            commands::case::list_cases,
            commands::case::get_case,
            commands::case::create_case,
            commands::case::update_case,
            commands::case::attach_work_to_case,
            commands::case::list_case_works,
            commands::case::get_case_workspace,
            commands::case::add_case_board_item,
            commands::case::confirm_case_fact,
            commands::case::remove_case_board_item,
            commands::case::set_case_stage,
            commands::case::mark_work_done,
            commands::material::list_materials,
            commands::material::ingest_material_bytes,
            commands::material::ingest_material_path,
            commands::material::promote_material_to_case,
            commands::material::remember_material,
            commands::material::set_material_role,
            commands::material::confirm_material_knowledge,
            commands::domain::get_local_person,
            commands::domain::save_local_person,
            commands::domain::list_domain_tasks,
            commands::domain::create_domain_task,
            commands::domain::set_domain_task_status,
            commands::domain::list_domain_decisions,
            commands::domain::create_domain_decision,
            commands::domain::list_domain_outputs,
            commands::domain::create_domain_output,
            commands::domain::list_domain_agent_runs,
            commands::domain::list_domain_memories,
            commands::domain::create_domain_memory,
            commands::domain::list_domain_experiences,
            commands::domain::list_storage_layers,
            commands::memory::list_memories,
            commands::memory::create_memory,
            commands::memory::delete_memory,
            commands::memory::toggle_pin_memory,
            commands::skills::list_skills,
            commands::skills::get_skill,
            commands::skills::save_skill,
            commands::skills::delete_skill,
            commands::skills::refresh_skills,
            commands::skills::install_marketing_skills,
            commands::knowledge::list_knowledge,
            commands::knowledge::delete_knowledge,
            commands::knowledge::persist_case_analysis,
            commands::knowledge::preview_case_persist,
            commands::knowledge::commit_case_persist,
            commands::knowledge::playbook_list_suggestions,
            commands::knowledge::playbook_confirm,
            commands::knowledge::playbook_list_saved,
            commands::statute::statute_status,
            commands::statute::statute_ui_search,
            commands::statute::statute_ui_get,
            commands::statute::statute_ui_list_laws,
            commands::statute::statute_ui_list_articles,
            commands::statute::statute_ui_get_law,
            commands::mcp::list_mcp_tools,
            commands::mcp::list_mcp_servers,
            commands::config::get_config,
            commands::config::update_config,
            commands::config::complete_setup,
            commands::config::clear_api_key,
            commands::license::get_license_status,
            commands::license::apply_license,
            commands::license::mark_license_nudge_seen,
            commands::license::license_dev_tools_enabled,
            commands::license::license_dev_has_backup,
            commands::license::license_dev_simulate_expired,
            commands::license::license_dev_restore_backup,
            commands::update::app_version,
            commands::update::check_for_update,
            commands::export::export_to_docx,
            commands::export::open_path,
            commands::export::reveal_in_folder,
            commands::files::files_workspace_info,
            commands::files::files_list,
            commands::files::files_tree,
            commands::files::files_info,
            commands::files::files_preview,
            commands::files::files_search,
            commands::files::files_mkdir,
            commands::files::files_rename,
            commands::files::files_copy,
            commands::files::files_delete,
            commands::files::files_as_attachment,
            commands::files::files_write_bytes,
            commands::files::files_reveal,
            commands::templates::templates_list,
            commands::templates::templates_get,
            commands::file_templates::file_templates_list,
            commands::file_templates::file_templates_get,
            commands::file_templates::file_templates_import_bytes,
            commands::file_templates::file_templates_import_from_workspace,
            commands::file_templates::file_templates_rename,
            commands::file_templates::file_templates_delete,
            commands::file_templates::file_templates_render,
            commands::reflect::run_reflection,
            commands::reflect::accept_skill_candidate,
            commands::reflect::accept_memory_candidate,
            commands::reflect::handle_conflict,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
