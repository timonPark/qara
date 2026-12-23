use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use qara_server::ai::{self, AiOptions, CliSpec, ConnectionList, ServerEnv};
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

/// 흉내 낼 CLI. 준비돼 있고 성공했을 때의 출력을 갖는다.
pub struct Imitated {
    /// 실행 파일의 이름.
    pub name: &'static str,
    /// qara 가 이 CLI 를 다루는 방법.
    pub spec: &'static CliSpec,
    /// 이 CLI 로 연결하는 AI.
    pub provider: &'static str,
    /// 실행 파일의 경로를 정하는 변수.
    pub path_variable: &'static str,
    /// 구독으로 로그인돼 있을 때와 아닐 때의 출력.
    pub logged_in: &'static str,
    pub logged_out: &'static str,
    /// 성공한 답의 출력.
    pub success: &'static str,
    /// 답을 달라고 할 때의 첫 인자.
    pub asks_with: &'static str,
}

pub static CLAUDE: Imitated = Imitated {
    name: "claude",
    spec: &ai::CLAUDE_CODE,
    provider: "claude",
    path_variable: "QARA_CLAUDE_BIN",
    logged_in: LOGGED_IN,
    logged_out: LOGGED_OUT,
    success: SUCCESS,
    asks_with: "-p",
};

/// 조사 5.2 의 성공 본보기. 답의 글만 바꿨다.
pub static CODEX: Imitated = Imitated {
    name: "codex",
    spec: &ai::CODEX,
    provider: "openai",
    path_variable: "QARA_CODEX_BIN",
    logged_in: "Logged in using ChatGPT\n",
    logged_out: "Not logged in\n",
    success: r#"{"type":"thread.started","thread_id":"0199a213-81c0-7800-8aa1-bbab2a035a53"}
{"type":"turn.started"}
{"type":"item.completed","item":{"id":"item_3","type":"agent_message","text":"OK\n"}}
{"type":"turn.completed","usage":{"input_tokens":24763,"cached_input_tokens":24448,"output_tokens":122,"reasoning_output_tokens":0}}
"#,
    asks_with: "exec",
};

/// 조사 5.3 의 성공 본보기. 답의 글만 바꿨다.
pub static ANTIGRAVITY: Imitated = Imitated {
    name: "agy",
    spec: &ai::ANTIGRAVITY,
    provider: "gemini",
    path_variable: "QARA_AGY_BIN",
    logged_in: "Logged in as secret@example.com\n",
    logged_out: "Not logged in\n",
    success: r#"{"event":"init","conversation_id":"9ec58bfd-4d67-4f5e-83a5-9d907e9c6b1f","init":{"cwd":"/home/user/project","tools":["ask_permission","..."],"permission_mode":"request-review"}}
{"event":"step_update","step_update":{"step_index":2,"state":"ACTIVE","step_type":"agent_response","text_delta":"O"}}
{"event":"step_update","step_update":{"step_index":2,"state":"DONE","step_type":"agent_response","text_delta":"K\n"}}
{"event":"result","result":{"conversation_id":"9ec58bfd-4d67-4f5e-83a5-9d907e9c6b1f","status":"SUCCESS","response":"OK\n","num_turns":1}}
"#,
    asks_with: "--no-server",
};

/// 이 테스트만의 CLI 가 있는 폴더.
pub struct TestCli {
    folder: TempDir,
    pub imitated: &'static Imitated,
}

impl TestCli {
    /// 설치돼 있고 로그인돼 있고, 성공한 답을 하는 `claude`.
    pub fn new() -> Self {
        Self::like(&CLAUDE)
    }

    /// 설치돼 있고 로그인돼 있고, 성공한 답을 하는 이 CLI.
    pub fn like(imitated: &'static Imitated) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let cli = Self { folder, imitated };
        cli.install();
        cli.set("login", imitated.logged_in);
        cli.set("answer", imitated.success);
        cli
    }

    /// 실행 파일의 경로.
    pub fn program(&self) -> PathBuf {
        self.folder.path().join(self.imitated.name)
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

    /// 첫 인자가 이것인 실행들.
    pub fn runs_with(&self, first: &str) -> Vec<PathBuf> {
        let runs = fs::read_dir(self.folder.path().join("runs"));
        let folders = runs.into_iter().flatten().map(|run| run.unwrap().path());
        folders.filter(|run| arguments(run)[0] == first).collect()
    }

    /// 답을 달라고 실행한 것들. 버전과 로그인을 확인한 실행은 AI 에 요청하지 않으므로 뺀다.
    pub fn answering_runs(&self) -> Vec<PathBuf> {
        self.runs_with(self.imitated.asks_with)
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
    chosen_as(&CLAUDE, program)
}

/// `PATH` 에는 CLI 가 없고, 이 CLI 의 경로를 정하는 변수가 이 경로인 서버의 환경 변수.
pub fn chosen_as(imitated: &Imitated, program: &Path) -> Vec<(String, OsString)> {
    vec![
        variable("PATH", SYSTEM_PATH),
        variable(imitated.path_variable, program),
    ]
}

/// 환경 변수가 이것인 서버의 설정.
pub fn server_with(env: Vec<(String, OsString)>) -> AiOptions {
    AiOptions {
        connections: ConnectionList::on_server(&ServerEnv::new(env)),
        ..with_secret_key(b'a')
    }
}
