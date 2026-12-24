use std::path::Path;
use std::{fs, io};

use serde_json::{Value, json};

use super::super::adapter::AdapterRequest;
use super::super::cli::Task;

/// 도구를 모두 뺀 에이전트. 기능을 한 번에 끄는 옵션이 없어 이것과 아래의 설정을 겹쳐 막는다.
const AGENT: &str = include_str!("qara-text.md");

/// CLI 가 에이전트를 찾는 폴더와 그 안의 파일 이름.
const AGENT_FOLDER: &str = ".agents/agents";
const AGENT_FILE: &str = "qara-text.md";

/// 대화 화면 없이 답 하나를 받는 인자. 하나하나의 뜻은 `docs/qara-ai-connection.md` 1.3 에 있다.
#[rustfmt::skip]
const ARGUMENTS: &[&str] = &[
    "--no-server", "--agent", "qara-text",
    "--input-format", "stream-json", "--output-format", "stream-json",
    "--disable-slash-commands",
];

/// 이 폴더에 에이전트를 두고, 이 요청의 글에 답하게 하는 일.
pub fn answering(folder: &Path, request: &AdapterRequest) -> io::Result<Task> {
    // 임시 폴더의 경로에 링크가 있으면 CLI 가 믿기로 한 폴더로 알아보지 못한다.
    let folder = folder.canonicalize()?;
    let agents = folder.join(AGENT_FOLDER);
    fs::create_dir_all(&agents)?;
    fs::write(agents.join(AGENT_FILE), AGENT)?;
    let log = folder.join("agy.log");
    let settings = settings_in(&folder).to_string();
    let own = [
        "--effort",
        request.effort(),
        "--log-file",
        &log.to_string_lossy(),
        "--settings",
        &settings,
    ];
    let input = message(&request.prompt);
    Ok(Task::new(&[ARGUMENTS, &own].concat(), input))
}

/// 표준 입력으로 넘기는 한 줄. 글이 인자에 드러나지 않는다.
fn message(prompt: &str) -> String {
    let message = json!({ "content": prompt });
    json!({ "event": "user", "message": message }).to_string() + "\n"
}

/// 이번 실행에만 적용하는 설정. `agentMode` 를 비워 두지 않으면 폴더 밖의 파일도 묻지 않고 읽고,
/// `modelProvider` 와 `useG1Credits` 는 구독이 아닌 요금이 나오는 것을 막는다.
fn settings_in(folder: &Path) -> Value {
    json!({
        "agentMode": "", "toolPermission": "strict", "allowNonWorkspaceAccess": false,
        "enableTerminalSandbox": true, "useG1Credits": false, "modelProvider": "",
        "disableSlashCommands": true, "trustedWorkspaces": [folder.to_string_lossy()],
        "permissions": { "allow": [], "ask": [], "deny": [
            "read_file(*)", "write_file(*)", "command(*)", "read_url(*)",
            "execute_url(*)", "download_url(*)", "mcp(*)",
        ] },
    })
}
