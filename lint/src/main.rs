mod checker;
mod context;
mod layer;
mod naming;
mod no_container_query;
mod rules;
mod use_tree;
mod violation;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use syn::visit::Visit;

use crate::checker::Checker;
use crate::context::Context;
use crate::layer::{Layer, get_layer};
use crate::rules::Rule;
use crate::violation::Violation;

fn collect_rust_files(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_rust_files(&path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

fn get_query_service_module(relative: &Path) -> Option<String> {
    if !relative.starts_with("src/query_service") || relative == Path::new("src/query_service.rs") {
        return None;
    }
    relative
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
}

fn check_file(rules: &[Box<dyn Rule>], root: &Path, path: &Path) -> Result<Vec<Violation>, String> {
    let source =
        fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let file = syn::parse_file(&source).map_err(|error| format!("{}: {error}", path.display()))?;
    let relative = path.strip_prefix(root).unwrap_or(path);
    let text_violations = no_container_query::check_text(relative, &source);
    let layer = get_layer(relative);
    let cx = Context {
        path: relative,
        in_domain: layer == Some(Layer::Domain),
        in_query_service: layer == Some(Layer::QueryService),
        query_service_module: get_query_service_module(relative),
        layer,
        violations: Vec::new(),
    };
    let mut checker = Checker::new(rules, cx);
    checker.visit_file(&file);
    let mut violations = checker.into_violations();
    violations.extend(text_violations);
    Ok(violations)
}

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("lint クレートはリポジトリの直下にある");
    let mut files = Vec::new();
    if let Err(error) = collect_rust_files(&root.join("src"), &mut files) {
        eprintln!("src/ を読めない: {error}");
        return ExitCode::FAILURE;
    }
    files.sort();

    let rules = rules::build_rules();
    let mut violations = Vec::new();
    for path in &files {
        match check_file(&rules, root, path) {
            Ok(found) => violations.extend(found),
            Err(error) => {
                eprintln!("構文を読めない: {error}");
                return ExitCode::FAILURE;
            }
        }
    }

    let css_path = Path::new("app.css");
    match fs::read_to_string(root.join(css_path)) {
        Ok(source) => violations.extend(no_container_query::check_text(css_path, &source)),
        Err(error) => {
            eprintln!("app.css を読めない: {error}");
            return ExitCode::FAILURE;
        }
    }

    for violation in &violations {
        println!("{violation}");
    }
    if violations.is_empty() {
        println!("lint: {} ファイルを確かめ、違反は無かった", files.len());
        ExitCode::SUCCESS
    } else {
        println!("lint: {} 件の違反", violations.len());
        ExitCode::FAILURE
    }
}
