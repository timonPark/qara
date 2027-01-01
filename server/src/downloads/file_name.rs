use std::fmt::Write;

/// 내려받는 파일의 이름. `<인스턴스 이름> <뒷부분>.<확장자>` 다.
pub struct FileName(String);

impl FileName {
    /// 이 인스턴스의 결과물에 붙일 이름.
    pub fn new(instance_name: &str, suffix: &str, extension: &str) -> Self {
        Self(format!("{} {suffix}.{extension}", storable(instance_name)))
    }

    /// 화면에 열지 않고 이 이름의 파일로 받으라는 `Content-Disposition` 의 값. 한글이 깨지지 않게 `filename*` 로 적는다.
    pub fn as_attachment(&self) -> String {
        format!("attachment; filename*=UTF-8''{}", percent_encoded(&self.0))
    }
}

/// 운영체제가 파일 이름에 받지 않는 글자.
const UNSTORABLE: &[char] = &['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// 파일 이름에 쓸 수 있는 것만 남긴 인스턴스의 이름. 남는 글자가 없으면 `qara` 다.
fn storable(instance_name: &str) -> String {
    let kept = |letter: &char| !letter.is_control() && !UNSTORABLE.contains(letter);
    let kept: String = instance_name.chars().filter(kept).collect();
    let name = kept.trim_matches(|letter: char| letter.is_whitespace() || letter == '.');
    if name.is_empty() { "qara" } else { name }.to_owned()
}

/// 헤더에 그대로 적을 수 없는 글자를 UTF-8 의 `%XX` 로 바꾼다.
fn percent_encoded(text: &str) -> String {
    text.bytes().fold(String::new(), |mut encoded, byte| {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            // 글에 적는 것은 실패하지 않는다.
            let _ = write!(encoded, "%{byte:02X}");
        }
        encoded
    })
}
