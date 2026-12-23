use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use qara_server::ai::{AiOptions, ConnectionList, ServerEnv};
use tempfile::TempDir;

use crate::ai_connections::with_secret_key;

/// CLI 를 흉내 내는 실행 파일. 링크로 두므로 테스트가 실행 파일을 쓰지 않는다.
const FAKE_CLI: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cli/fake-cli.sh");

/// 테스트용 실행 파일이 쓰는 `cat` 같은 명령이 있는 곳.
const SYSTEM_PATH: &str = "/usr/bin:/bin";

/// 로그인돼 있을 때 `claude auth status` 의 출력. 이메일과 조직은 qara 가 읽지 않아야 하는 칸이다.
pub const LOGGED_IN: &str = r#"{"loggedIn":true,"authMethod":"claude.ai","apiProvider":"firstParty","email":"secret@example.com","orgName":"secret-org"}"#;

/// 로그인돼 있지 않을 때의 출력. 종료 코드는 1 이다.
pub const LOGGED_OUT: &str = r#"{"loggedIn":false,"authMethod":"none","apiProvider":"firstParty","analyticsDisabled":false,"loginExpiresAt":null,"consoleProfileSignInOffered":true}"#;

/// 조사 5.1 의 성공 본보기에서 조각을 둘로 늘린 것.
pub const SUCCESS: &str = r#"{"type":"system","subtype":"init","session_id":"00000000-0000-0000-0000-000000000000","tools":[],"mcp_servers":[],"model":"claude-opus-5-6"}
{"type":"stream_event","event":{"type":"message_start","message":{"id":"msg_1","role":"assistant","content":[]}},"parent_tool_use_id":null}
{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"O"}},"parent_tool_use_id":null}
{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"K\n"}},"parent_tool_use_id":null}
{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"OK\n"}]}}
{"type":"rate_limit_event","rate_limit_info":{"status":"allowed_warning","resetsAt":1798030800,"rateLimitType":"seven_day","utilization":0.94}}
{"type":"result","subtype":"success","is_error":false,"num_turns":1,"result":"OK\n","stop_reason":"end_turn","permission_denials":[]}
"#;

/// 이 테스트만의 `claude` 가 있는 폴더.
pub struct TestCli {
    folder: TempDir,
}

impl TestCli {
    /// 설치돼 있고 로그인돼 있고, 성공한 답을 하는 `claude`.
    pub fn new() -> Self {
        let cli = Self {
            folder: tempfile::tempdir().unwrap(),
        };
        cli.install();
        cli.set("login", LOGGED_IN);
        cli.set("answer", SUCCESS);
        cli
    }

    /// 실행 파일의 경로.
    pub fn program(&self) -> PathBuf {
        self.folder.path().join("claude")
    }

    /// 실행 파일을 둔다.
    pub fn install(&self) {
        symlink(FAKE_CLI, self.program()).unwrap();
    }

    /// 실행 파일을 없앤다.
    pub fn uninstall(&self) {
        fs::remove_file(self.program()).unwrap();
    }

    /// 실행 파일이 할 답을 정한다. 이름의 뜻은 실행 파일에 적혀 있다.
    pub fn set(&self, name: &str, content: &str) {
        fs::write(self.folder.path().join(name), content).unwrap();
    }

    /// 답을 달라고 실행한 것들. 버전과 로그인을 확인한 실행은 AI 에 요청하지 않으므로 뺀다.
    pub fn answering_runs(&self) -> Vec<PathBuf> {
        let runs = fs::read_dir(self.folder.path().join("runs"));
        let folders = runs.into_iter().flatten().map(|run| run.unwrap().path());
        folders.filter(|run| arguments(run)[0] == "-p").collect()
    }

    /// 답을 달라고 한 단 하나의 실행.
    pub fn answering_run(&self) -> PathBuf {
        let runs = self.answering_runs();
        assert_eq!(runs.len(), 1);
        runs[0].clone()
    }

    /// 이 폴더가 `PATH` 에 있는 서버의 환경 변수.
    pub fn on_path(&self) -> Vec<(String, OsString)> {
        let folder = self.folder.path().display();
        vec![variable("PATH", format!("{folder}:{SYSTEM_PATH}"))]
    }
}

/// 이 실행이 남긴 파일의 내용.
pub fn recorded(run: &Path, name: &str) -> String {
    fs::read_to_string(run.join(name)).unwrap()
}

/// 실행 파일이 받은 인자.
pub fn arguments(run: &Path) -> Vec<String> {
    let recorded = recorded(run, "args");
    let arguments = recorded.strip_suffix('\0').unwrap_or(&recorded);
    arguments.split('\0').map(str::to_owned).collect()
}

/// 환경 변수 하나.
pub fn variable(name: &str, value: impl Into<OsString>) -> (String, OsString) {
    (name.to_owned(), value.into())
}

/// `PATH` 에는 `claude` 가 없고 `QARA_CLAUDE_BIN` 이 이 경로인 서버의 환경 변수.
pub fn chosen_program(program: &Path) -> Vec<(String, OsString)> {
    vec![
        variable("PATH", SYSTEM_PATH),
        variable("QARA_CLAUDE_BIN", program),
    ]
}

/// 환경 변수가 이것인 서버의 설정.
pub fn server_with(env: Vec<(String, OsString)>) -> AiOptions {
    AiOptions {
        connections: ConnectionList::on_server(&ServerEnv::new(env)),
        ..with_secret_key(b'a')
    }
}
