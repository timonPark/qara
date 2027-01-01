//! `docs/coding-rules.md` 의 "함수 20줄 이하"를 선언부터 센다. clippy 는 몸통만 세어 선언이 긴 함수를 놓친다.

mod functions;
mod report;

use std::fs;
use std::path::Path;

use functions::functions_in;
use report::long_functions;
use tempfile::TempDir;

/// 코드 규칙이 정한 한도.
const LIMIT: usize = 20;

/// 소스에 있는 함수마다 "이름:시작하는 줄 길이".
fn measured(source: &str) -> Vec<String> {
    let functions = functions_in(source).unwrap().into_iter();
    let parts = functions.map(|f| format!("{}:{} {}", f.name, f.line, f.length));
    parts.collect()
}

#[test]
fn counts_from_the_signature_to_the_closing_brace() {
    let source = "\nfn add(\n    left: i32,\n    right: i32,\n) -> i32 {\n    left + right\n}\n";

    assert_eq!(measured(source), ["add:2 6"]);
}

#[test]
fn leaves_out_blank_lines_and_comments() {
    let source = "/// 설명\n#[must_use]\npub fn one() -> i32 {\n\n    // 주석\n    /* 여러\n       줄 */\n    1 // 값\n}\n";

    assert_eq!(measured(source), ["one:3 3"]);
}

#[test]
fn leaves_out_doc_comments_inside_a_function() {
    let source = "fn outer() {\n    /// 안의 설명\n    /// 둘째 줄\n    const ONE: i32 = 1;\n}\n";

    assert_eq!(measured(source), ["outer:1 3"]);
}

#[test]
fn counts_methods_and_signatures_without_a_body() {
    let source = "trait Named {\n    fn name(\n        &self,\n    ) -> String;\n    fn short(&self) -> String {\n        self.name()\n    }\n}\nimpl Named for i32 {\n    fn name(&self) -> String {\n        String::new()\n    }\n}\n";

    assert_eq!(measured(source), ["name:2 3", "short:5 3", "name:10 3"]);
}

#[test]
fn counts_a_function_inside_a_function_in_both() {
    let source = "fn outer() {\n    fn inner() {\n        run();\n    }\n    inner();\n}\n";

    assert_eq!(measured(source), ["outer:1 6", "inner:2 3"]);
}

#[test]
fn reads_braces_and_slashes_inside_a_string_as_code() {
    let source = "fn page() -> &'static str {\n    \"{\n// 글\n\n}\"\n}\nfn next() {\n}\n";

    assert_eq!(measured(source), ["page:1 5", "next:7 2"]);
}

/// 선언이 다섯 줄이고 모두 `length` 줄인 함수.
fn function_of(name: &str, length: usize) -> String {
    let body = "    run();\n".repeat(length - 6);
    format!("fn {name}(\n    a: i32,\n    b: i32,\n    c: i32,\n) {{\n{body}}}\n")
}

/// 이 파일들이 든 임시 폴더.
fn folder_with(files: &[(&str, String)]) -> TempDir {
    let root = tempfile::tempdir().unwrap();
    for (path, source) in files {
        let path = root.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }
    root
}

#[test]
fn reports_every_function_over_the_limit() {
    let sources = function_of("fits", 20) + &function_of("over", 21);
    let root = folder_with(&[
        ("src/deep/a.rs", sources),
        ("tests/b.rs", function_of("longer", 22)),
    ]);

    let found = long_functions(root.path(), &["src", "tests"], LIMIT);

    let expected = ["src/deep/a.rs:21 over 21줄", "tests/b.rs:1 longer 22줄"];
    assert_eq!(found, expected);
}

#[test]
#[should_panic(expected = "Rust 파일이 없다: src")]
fn fails_when_a_folder_has_no_rust_files() {
    let root = folder_with(&[("src/readme.md", String::new())]);

    long_functions(root.path(), &["src"], LIMIT);
}

#[test]
fn every_function_of_the_server_is_within_the_limit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    let found = long_functions(root, &["src", "tests"], LIMIT);

    assert!(
        found.is_empty(),
        "{LIMIT}줄을 넘는 함수가 있다. 나눈다 (docs/coding-rules.md)\n{}",
        found.join("\n")
    );
}
