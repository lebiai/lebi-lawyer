//! Surface the prebuilt corpus path to the crate when present (dev / monorepo builds).
//! Release packaging (Phase C) copies the same file into app resources separately.

use std::env;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let sqlite = manifest
        .join("../../products/law-hermes/data/law-corpus.sqlite")
        .canonicalize()
        .ok();
    if let Some(p) = sqlite {
        if p.is_file() {
            println!("cargo:rustc-env=LAW_CORPUS_SQLITE={}", p.display());
            println!("cargo:rerun-if-changed={}", p.display());
        }
    }
    let manifest_json = manifest
        .join("../../products/law-hermes/data/MANIFEST.json")
        .canonicalize()
        .ok();
    if let Some(p) = manifest_json {
        println!("cargo:rerun-if-changed={}", p.display());
    }
}
