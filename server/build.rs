// 마이그레이션 파일만 더해도 다시 컴파일되게 한다.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
