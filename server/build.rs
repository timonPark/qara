use std::collections::BTreeMap;
use std::path::Path;
use std::{env, fs};

const DETAILS: &str = "src/ai/failure-details.json";

/// 마이그레이션 파일만 더해도 다시 컴파일되게 하고, 세부 원인의 목록에서 Rust 코드를 만든다.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
    println!("cargo:rerun-if-changed={DETAILS}");
    let names = fs::read_to_string(DETAILS).expect("세부 원인의 목록이 없다");
    let names = serde_json::from_str(&names).expect("세부 원인의 목록이 JSON 이 아니다");
    let folder = env::var("OUT_DIR").expect("cargo 가 정해 준다");
    let file = Path::new(&folder).join("failure_detail.rs");
    fs::write(file, failure_detail(&names)).expect("OUT_DIR 에 쓸 수 있다");
}

/// `FailureDetail` 과, 세부 원인이 속한 실패의 종류를 알려 주는 `kind`.
fn failure_detail(names: &BTreeMap<String, String>) -> String {
    let variants = names.keys().map(|name| format!("{},", pascal_case(name)));
    let kinds = names.iter().map(|(name, kind)| {
        let (name, kind) = (pascal_case(name), pascal_case(kind));
        format!("Self::{name} => FailureKind::{kind},")
    });
    let (variants, kinds): (String, String) = (variants.collect(), kinds.collect());
    format!(
        "/// 세부 원인. 목록은 `{DETAILS}` 에 있고, 화면도 그 파일을 읽는다.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
        #[serde(rename_all = \"snake_case\")]
        pub enum FailureDetail {{ {variants} }}
        impl FailureDetail {{
            /// 이 원인이 속한 실패의 종류.
            pub fn kind(self) -> FailureKind {{ match self {{ {kinds} }} }}
        }}"
    )
}

/// `no_api_key` → `NoApiKey`
fn pascal_case(name: &str) -> String {
    let words = name.split('_').filter_map(|word| word.split_at_checked(1));
    words
        .map(|(first, rest)| first.to_uppercase() + rest)
        .collect()
}
