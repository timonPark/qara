use std::path::PathBuf;
use std::time::Duration;

use futures_util::FutureExt;
use serde::Deserialize;
use tokio::fs;
use tokio::time::timeout;

use super::super::cli::{Cleanup, Cli};

/// 대화 하나를 지우는 데 기다리는 시간. 보통 1초 안에 끝난다.
const CLEAN_LIMIT: Duration = Duration::from_secs(3);

/// 대화마다 보낸 글과 답의 전문이 남는 곳. 홈 폴더 아래에 있다.
const TEXTS: &str = ".gemini/antigravity-cli/brain";

/// 이 실행이 만든 대화의 번호가 있는 줄. 시작을 알리는 줄에 있다.
#[derive(Deserialize)]
struct ConversationLine {
    conversation_id: String,
}

/// 저장을 끌 수 없어 CLI 가 남긴 대화를 지우는 일.
pub fn cleanup(cli: Cli) -> Cleanup {
    Cleanup {
        find: id_in,
        run: Box::new(|id| erase(cli, id).boxed()),
    }
}

/// 이 줄에 있는 대화 번호.
fn id_in(line: &str) -> Option<String> {
    let line: ConversationLine = serde_json::from_str(line).ok()?;
    Some(line.conversation_id).filter(|id| is_uuid(id))
}

/// 이 실행이 만든 대화만 지운다. 대화 목록에 제목으로 남는 글의 앞부분은 지울 방법이 없다.
async fn erase(cli: Cli, id: Option<String>) {
    let Some(id) = id else {
        eprintln!("agy 의 대화 번호를 받지 못해, 남은 대화가 있어도 지우지 못한다");
        return;
    };
    let clean = ["conversations", "clean", "--yes", &id];
    let cleaned = timeout(CLEAN_LIMIT, cli.finish(&clean)).await;
    let cleaned = matches!(cleaned, Ok(Ok(finished)) if finished.status.success());
    let text_is_gone = erase_text(&cli, &id).await;
    if !cleaned || !text_is_gone {
        eprintln!("agy 가 남긴 대화를 모두 지우지는 못했다");
    }
}

/// 대화를 지워도 남는 글의 전문을 지운다. 이제 없는지 돌려준다.
async fn erase_text(cli: &Cli, id: &str) -> bool {
    let Some(home) = cli.home() else {
        return true;
    };
    let text = PathBuf::from(home).join(TEXTS).join(id);
    fs::remove_dir_all(&text).await.is_ok() || !text.exists()
}

/// UUID 모양인가. 경로에 넣으므로 다른 폴더를 가리킬 수 있는 글자를 받지 않는다.
fn is_uuid(id: &str) -> bool {
    let lengths = id.split('-').map(str::len);
    let is_hex = |letter: char| letter.is_ascii_hexdigit() || letter == '-';
    lengths.eq([8, 4, 4, 4, 12]) && id.chars().all(is_hex)
}
