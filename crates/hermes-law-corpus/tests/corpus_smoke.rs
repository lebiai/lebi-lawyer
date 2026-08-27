//! Integration smoke against the monorepo Phase A corpus (skipped if missing).

use hermes_law_corpus::{ensure_deployed, LawCorpus, SearchOpts};
use std::path::PathBuf;

fn corpus_path() -> Option<PathBuf> {
    if let Some(p) = hermes_law_corpus::bundled_sqlite_path() {
        if p.is_file() {
            return Some(p);
        }
    }
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../products/law-hermes/data/law-corpus.sqlite");
    if p.is_file() {
        Some(p)
    } else {
        None
    }
}

#[test]
fn open_meta_and_search() {
    let Some(path) = corpus_path() else {
        eprintln!("skip: law-corpus.sqlite not built");
        return;
    };
    let c = LawCorpus::open(&path).expect("open");
    let meta = c.meta().expect("meta");
    assert!(meta.law_count >= 900, "laws={}", meta.law_count);
    assert!(meta.article_count >= 30_000, "articles={}", meta.article_count);

    let hits = c
        .search(&SearchOpts {
            query: "违约责任".into(),
            category: None,
            limit: 5,
        })
        .expect("search");
    assert!(!hits.is_empty(), "expected FTS hits for 违约责任");
    assert!(!hits[0].article_id.is_empty());
    assert!(!hits[0].snippet.is_empty());
}

#[test]
fn get_company_law_article_one_full() {
    let Some(path) = corpus_path() else {
        eprintln!("skip: law-corpus.sqlite not built");
        return;
    };
    let c = LawCorpus::open(&path).expect("open");
    let art = c
        .get_article_by_ref("中华人民共和国公司法", "第一条")
        .expect("get");
    assert_eq!(art.article_label, "第一条");
    assert!(art.law_title.contains("公司法"));
    // R1: full article text present (not truncated stub)
    assert!(
        art.content.contains("规范公司的组织"),
        "content start mismatch: {}",
        art.content.chars().take(80).collect::<String>()
    );
    assert!(art.content.chars().count() > 40);
}

#[test]
fn get_civil_code_577() {
    let Some(path) = corpus_path() else {
        eprintln!("skip: law-corpus.sqlite not built");
        return;
    };
    let c = LawCorpus::open(&path).expect("open");
    let art = c
        .get_article_by_ref("民法典", "第五百七十七条")
        .expect("get 577");
    assert!(art.law_title.contains("民法典"));
    assert!(art.content.contains("违约"), "577 should mention 违约: {}", art.content);
}

#[test]
fn list_articles_for_company_law() {
    let Some(path) = corpus_path() else {
        eprintln!("skip: law-corpus.sqlite not built");
        return;
    };
    let c = LawCorpus::open(&path).expect("open");
    let laws = c
        .list_laws(Some("law"), Some("公司法"), 5)
        .expect("list");
    assert!(!laws.is_empty());
    let law = &laws[0];
    let arts = c.list_articles(&law.law_id, 20, 0).expect("articles");
    assert!(!arts.is_empty());
    assert!(arts[0].article_label.contains("第"));
}

#[test]
fn deploy_to_temp_home() {
    let Some(src) = corpus_path() else {
        eprintln!("skip: law-corpus.sqlite not built");
        return;
    };
    std::env::set_var("HERMES_LAW_CORPUS", &src);
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join(".small-rust-hermes");
    let dest = ensure_deployed(&home).expect("deploy");
    assert!(dest.is_file());
    assert!(dest.to_string_lossy().contains("law-corpus"));
    let c = LawCorpus::open(&dest).expect("open deployed");
    assert!(c.meta().unwrap().law_count > 0);
    // second call is no-op reuse
    let dest2 = ensure_deployed(&home).expect("redeploy");
    assert_eq!(dest, dest2);
}
