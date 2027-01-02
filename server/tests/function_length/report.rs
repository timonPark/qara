use std::fs;
use std::path::{Path, PathBuf};

use crate::functions::functions_in;

/// 이 폴더들의 Rust 함수 가운데 `limit` 줄을 넘는 것. 파일, 줄 번호, 이름, 센 줄 수를 한 줄씩 적는다.
pub fn long_functions(root: &Path, folders: &[&str], limit: usize) -> Vec<String> {
    let files = folders.iter().flat_map(|folder| {
        let files = rust_files(&root.join(folder));
        assert!(!files.is_empty(), "검사할 Rust 파일이 없다: {folder}");
        files
    });
    let reports = files.flat_map(|file| long_functions_in(root, &file, limit));
    reports.collect()
}

/// 파일 하나에서 한도를 넘는 함수.
fn long_functions_in(root: &Path, file: &Path, limit: usize) -> Vec<String> {
    let source = fs::read_to_string(file).unwrap();
    let name = file.strip_prefix(root).unwrap().display();
    let functions = functions_in(&source).unwrap_or_else(|error| panic!("{name}: {error}"));
    let long = functions.iter().filter(|function| function.length > limit);
    let reports = long.map(|f| format!("{name}:{} {} {}줄", f.line, f.name, f.length));
    reports.collect()
}

/// 폴더와 그 아래 모든 폴더의 Rust 파일. 이름 순서로 둔다.
fn rust_files(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).unwrap();
    let mut paths: Vec<PathBuf> = entries.map(|entry| entry.unwrap().path()).collect();
    paths.sort();
    let files = paths.into_iter().flat_map(|path| {
        if path.is_dir() {
            return rust_files(&path);
        }
        let is_rust = path.extension().is_some_and(|extension| extension == "rs");
        Vec::from_iter(is_rust.then_some(path))
    });
    files.collect()
}
