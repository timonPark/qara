# AI 연결 방법 조사

qara 가 일곱 연결(구독 CLI 셋, API 셋, 로컬 모델)을 어떻게 부르는지의 기준이다. 이슈 #12 의 결과이고, 연결을 만드는 이슈들이 "조사 결과"라고 부르는 것이 이 문서다. 약관을 확인한 결과는 [PRD 8장](qara-PRD.md#8-확인이-필요한-것)에 있다.

- 모든 항목을 2026-12-23 에 확인했다. 회사의 문서와 CLI 는 자주 바뀌므로, 연결을 만들 때 출처를 다시 연다.
- 실제 AI 에 보낸 요청은 여섯 번이다. 사용자의 허락을 받고, 세 CLI 에 아래에 적은 인자 그대로 짧은 글을 한 번씩, 세 API 에 가짜 키로 한 번씩 보냈다. 나머지는 공식 문서, 공개된 소스, 도움말·버전·로그인 확인 명령으로 알아냈다.
- 근거는 넷으로 가른다. 표시가 없으면 공식 문서다. **소스**는 공개된 코드를 읽어 안 것, **직접 돌림**은 이 컴퓨터(macOS)에서 본 것, **정함**은 근거를 보고 이 조사가 고른 것이다.
- 얻지 못한 것은 "확인하지 못함"과 이유를 적었다. 모아 둔 목록은 7절이다.

바로 쓸 값은 [4. 조사가 정한 것](#4-조사가-정한-것)에 모여 있다.

## 1. 구독 CLI

셋에 똑같이 하는 것 (정함):

- 셸 없이 인자 배열로 실행하고, 보낼 글은 표준 입력으로 넘긴다.
- git 저장소 밖의 새 임시 폴더에서 실행한다.
- 새 세션(`setsid`)으로 띄운다. 자식 프로세스까지 한 번에 끝낼 수 있고, CLI 가 터미널을 찾아 로그인을 묻느라 멈추는 일을 막는다.
- 환경 변수는 CLI 마다 적은 목록만 넘긴다.
- 표준 출력은 한 줄에 JSON 하나로 읽고, 모르는 줄은 넘긴다. 표준 오류도 읽되 글을 그대로 로그에 남기지 않는다.

### 1.1 Claude Code (`claude`)

확인한 버전: 2.1.354 (macOS).

**이름과 명령**: PRD 4.4 의 "Claude Code(`claude`)"는 공식 문서와 같다. [개요](https://code.claude.com/docs/en/overview), [CLI 참고](https://code.claude.com/docs/en/cli-reference)

**실행 방법**: `-p` (`--print`) 를 붙이면 대화 화면 없이 답 하나를 내고 끝난다. qara 가 쓸 인자는 아래와 같다. 셸 없이 인자 배열로 넘긴다.

```text
claude -p
  --output-format stream-json --verbose --include-partial-messages
  --tools "" --strict-mcp-config
  --restricted --safe-mode --disable-slash-commands --no-chrome
  --permission-mode dontAsk --permission-prompts none
  --no-session-persistence
  --system-prompt "<qara 가 정한 짧은 지시>"
  --effort <medium 또는 high>
```

- 보낼 글은 표준 입력으로 넘기고 닫는다. 명령 인자로 넘기지 않는다. 프로세스 목록에 글이 보이지 않고, 운영체제의 인자 길이 한도에도 걸리지 않는다.
- 표준 입력은 10MB 까지다. 넘으면 오류를 내고 0 이 아닌 코드로 끝난다. [프로그램에서 실행하기](https://code.claude.com/docs/en/headless#pipe-data-through-claude)
- `--bare` 는 쓰지 않는다. 구독 로그인을 읽지 않고 API 키만 쓰기 때문이다. 문서는 `--bare` 가 앞으로 `-p` 의 기본값이 된다고 적었다. 그때는 구독 연결이 동작하지 않게 되므로 다시 확인해야 한다. [bare mode](https://code.claude.com/docs/en/headless#start-faster-with-bare-mode)
- 이 인자 그대로 답을 받았다. 쓸 수 있는 도구를 물으니 하나도 없다고 답했고, `init` 줄의 `tools`, `mcp_servers`, `slash_commands` 도 비어 있었다 (직접 돌림).

**출력의 모양**: 한 줄에 JSON 하나다. [스트림 받기](https://code.claude.com/docs/en/headless#stream-responses), [메시지 종류](https://code.claude.com/docs/en/agent-sdk/typescript#sdkresultmessage)

| 줄 | 뜻 |
|---|---|
| `{"type":"system","subtype":"init",...}` | 시작. AI 에 요청하기 전에 나온다 |
| `{"type":"stream_event","event":{...}}` | API 의 스트림 이벤트가 그대로 들어 있다. `event.delta.type` 이 `text_delta` 인 것의 `event.delta.text` 가 답의 조각이다 |
| `{"type":"assistant","message":{...},"error":"..."}` | 블록 하나가 끝날 때의 전체 글. 조각과 겹치므로 답에 다시 붙이지 않는다. 실패했을 때는 `error` 에 원인의 이름이 있다 |
| `{"type":"system","subtype":"api_retry",...}` | CLI 가 스스로 다시 시도한다 |
| `{"type":"rate_limit_event",...}` | 사용 한도의 상태. `rate_limit_info.status` 가 `rejected` 면 막힌 것이다 |
| `{"type":"result","is_error":...,"stop_reason":...,"result":"..."}` | 끝. 성공과 실패 모두 이 줄로 온다 |

- 답을 조각으로 내보낸다. 한꺼번에만 내보내지 않는다.
- 성공인지는 `result` 줄의 `is_error` 로 본다. 로그인이나 사용 한도 때문에 실패해도 `subtype` 은 `"success"` 다. [구조화된 출력](https://code.claude.com/docs/en/headless#get-structured-output)
- 종료 코드: 성공 0, 실패 0 이 아닌 값, SIGTERM 으로 멈추면 143. 잘못된 인자는 표준 오류로 알리고, 로그인 실패 같은 실행 중의 실패는 표준 출력의 결과로 알린다. [기본 사용법](https://code.claude.com/docs/en/headless#basic-usage)
- **조각이 겹칠 수 있다.** 연결이 끊기면 CLI 가 요청을 다시 보내고, 이때 이미 나온 글이 다시 처음부터 나올 수 있다. 잘린 답을 이어 쓰게 하기도 한다. [자동 재시도](https://code.claude.com/docs/en/errors#automatic-retries) `message_start` 가 두 번째로 오면 앞의 조각이 온전하다고 볼 수 없다. 이 CLI 의 연결 이슈가 다룬다.

**한도 시간**: 첫 신호까지 120초, 신호 사이 330초.

- 첫 줄(`init`)은 요청 전에 나오므로 120초로 충분하다.
- CLI 는 끊긴 연결을 스스로 알아챈다. 첫 응답은 180초(보낸 글 32KB 마다 1초 더함), 이벤트는 300초 동안 없으면 요청을 끊고 다시 시도하거나 오류로 끝낸다. qara 가 120초에 먼저 끊으면 살아날 답을 버리므로, CLI 의 가장 긴 값 300초보다 길게 둔다. [스트림 감시](https://code.claude.com/docs/en/network-config#streaming-idle-watchdogs)

**설치와 로그인 확인**

| 알아낼 것 | 방법 | 요청 없이 | 자격 증명 파일을 qara 가 읽지 않고 |
|---|---|---|---|
| 설치 | `claude --version` 이 종료 코드 0 | 예 | 예 |
| 로그인 | `claude auth status`. 로그인돼 있으면 0, 아니면 1. JSON 의 `loggedIn`, `authMethod` | 예 | 예 |

- [CLI 참고](https://code.claude.com/docs/en/cli-reference#cli-commands). 직접 돌려 두 경우를 모두 확인했다.
- `authMethod` 가 `claude.ai` 일 때 구독 로그인이다. `api_key`, `api_key_helper`, `third_party` 면 구독이 아닌 요금이 나온다. 직접 돌려 보니 거짓 값을 넣은 `ANTHROPIC_API_KEY` 만 있어도 `loggedIn: true`, `authMethod: "api_key"` 였다. 그래서 qara 는 종료 코드만 보지 않고 `authMethod` 도 본다.
- 이 명령은 저장된 로그인이 있는지만 본다. 만료된 로그인은 실제 요청에서 드러난다.
- 출력에 이메일과 조직 이름이 있다. qara 는 위 두 칸만 읽고 나머지는 로그에도 남기지 않는다.

**환경 변수**

- 넘길 것: `PATH`, `HOME`, `USER`, 언어(`LANG`, `LC_ALL`), `TMPDIR`. 사용자가 서버에 정해 두었으면 `CLAUDE_CONFIG_DIR` 도 넘긴다. 설정 폴더와 로그인이 그 폴더에 묶이기 때문이다. [자격 증명 관리](https://code.claude.com/docs/en/authentication#credential-management)
- **macOS 에서는 `USER` 가 있어야 한다.** 직접 돌려 보니 `PATH` 와 `HOME` 만 넘기면 로그인돼 있어도 `loggedIn: false` 였고, `USER` 를 더하면 `true` 였다. 공식 문서에는 없다. Linux 에서도 필요한지는 확인하지 못했다. 넘겨도 해가 없으므로 둘 다 넘긴다.
- qara 가 값을 정해 넣을 것 (사용자의 환경에서 물려받지 않는다): `CLAUDE_CODE_MAX_OUTPUT_TOKENS=128000` (답의 길이 한도), `DISABLE_AUTO_COMPACT=1` (긴 글을 CLI 가 요약해 줄이지 않게), `DISABLE_AUTOUPDATER=1`. [환경 변수](https://code.claude.com/docs/en/env-vars)
- 넘기지 않을 것, 계정과 요금을 바꾼다: `ANTHROPIC_API_KEY` (`-p` 에서는 있으면 언제나 구독 대신 쓴다), `ANTHROPIC_AUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN`, `ANTHROPIC_PROFILE`, `ANTHROPIC_FEDERATION_RULE_ID`, `ANTHROPIC_ORGANIZATION_ID`, `ANTHROPIC_BASE_URL`, `ANTHROPIC_CUSTOM_HEADERS`, `CLAUDE_CODE_USE_` 로 시작하는 것(Bedrock, Vertex, Foundry 등). [인증 순서](https://code.claude.com/docs/en/authentication#authentication-precedence)
- 넘기지 않을 것, 답을 바꾼다: `ANTHROPIC_MODEL`, `CLAUDE_CODE_EFFORT_LEVEL` (`--effort` 보다 앞선다).

**글만 받게 하는 방법**: 있다. [CLI 참고](https://code.claude.com/docs/en/cli-reference#cli-flags)

| 막을 것 | 인자 |
|---|---|
| 파일, 명령 실행, 웹 | `--tools ""` (내장 도구를 모두 끈다) |
| MCP 서버 | `--strict-mcp-config` 만 넣고 `--mcp-config` 는 넣지 않는다 |
| 사용자, 프로젝트의 설정 파일 | `--restricted`. 설정 파일의 `env` 와 `apiKeyHelper` 로 요금이 바뀌는 길도 막는다 |
| `CLAUDE.md`, 스킬, 플러그인, 훅, 자동 메모리 | `--safe-mode` |
| `/` 로 시작하는 글이 명령으로 읽히는 것 | `--disable-slash-commands` |
| 대화 기록 저장 | `--no-session-persistence` |

남는 한계: 회사가 관리하는 설정(managed settings)과 그 훅은 끌 수 없다. [깨끗한 설정으로 시험하기](https://code.claude.com/docs/en/debug-your-config#test-against-a-clean-configuration) CLI 는 자기 상태 파일(`~/.claude.json` 등)을 읽고 쓴다.

**답변 수준**: `--effort` 가 있다. 모델이 모르는 수준이면 CLI 가 그 아래의 되는 수준으로 낮춘다. 모델 이름을 넘기지 않아도 된다. [수준 고르기](https://code.claude.com/docs/en/model-config#adjust-effort-level)

**사용 한도와 잘림**

- 구독의 한도: 글은 `You've hit your session limit · resets 3:45pm` 모양이고 `weekly limit`, `Opus limit`, `Sonnet limit` 도 있다. `assistant` 줄의 `error` 는 `rate_limit` 이다. 글로 가르지 않고 이 이름으로 가른다. [한도 오류](https://code.claude.com/docs/en/errors#youve-hit-your-session-limit)
- 잘림: `API Error: Claude's response exceeded the ... output token maximum.` 로 끝나고 `error` 는 `max_output_tokens` 다. [길이 한도 오류](https://code.claude.com/docs/en/errors#response-exceeded-the-output-token-maximum)

**멈추는 방법**: SIGTERM 을 보낸다. 새 요청을 보내지 않고 종료 코드 143 으로 끝난다. 끝나지 않으면 SIGKILL. [SIGTERM 으로 멈추기](https://code.claude.com/docs/en/headless#stop-a-run-with-sigterm)

**설치와 로그인 안내** ([설치](https://code.claude.com/docs/en/setup), [로그인](https://code.claude.com/docs/en/authentication#log-in-to-claude-code))

- 설치 (macOS, Linux): `curl -fsSL https://claude.ai/install.sh | bash`. macOS 는 `brew install --cask claude-code`, Node.js 가 있으면 `npm install -g @anthropic-ai/claude-code@latest` 도 된다.
- 로그인: 터미널에서 `claude auth login`. 브라우저가 열리면 구독 계정으로 로그인한다.

### 1.2 Codex CLI (`codex`)

확인한 버전: 0.178.0-alpha.5 (macOS). 소스는 같은 태그의 [openai/codex](https://github.com/openai/codex/tree/rust-v0.178.0-alpha.5/codex-rs)와 최신 0.180.0 을 읽었다.

**이름과 명령**: PRD 4.4 의 "Codex CLI(`codex`)"는 공식 문서와 같다. [Codex CLI](https://learn.chatgpt.com/docs/codex/cli)

**실행 방법**: `codex exec` 에 `-` 를 주면 표준 입력 전체를 보낼 글로 읽는다. 다 쓰고 닫아야 시작한다. [대화 화면 없는 실행](https://learn.chatgpt.com/docs/non-interactive-mode)

```text
codex exec --json --ephemeral --skip-git-repo-check --ignore-user-config --ignore-rules
  --sandbox read-only --color never
  --disable shell_tool --disable view_image --disable apps --disable plugins --disable remote_plugin
  --disable tool_suggest --disable hooks --disable memories --disable image_generation --disable goals
  --disable unbounded_connection_retries
  -c approval_policy="never" -c web_search="disabled" -c agents.enabled=false
  -c project_doc_max_bytes=0 -c skills.include_instructions=false -c skills.bundled.enabled=false
  -c cli_auth_credentials_store="file"
  -c model_reasoning_effort="<medium 또는 high>"
  -
```

- `-c` 의 값은 `approval_policy="never"` 처럼 따옴표까지 한 인자다.
- `-c` 는 도움말에 없어질 예정(Deprecated)이라고 나온다. 대신할 `--effort` 등은 0.180 에 있고 0.178 에는 없다. 지금은 `-c` 를 쓴다. 없어지는 날짜는 확인하지 못함: 문서에 없다.
- 글의 길이: 1,048,576 글자를 넘으면 요청 전에 `Input exceeds the maximum length of 1048576 characters.` 로 거절한다 (소스). 모델의 문맥 한도도 따로 있다.
- 이 인자 그대로 답을 받았다 (직접 돌림).

**출력의 모양**: `--json` 이면 한 줄에 JSON 하나다. [기계가 읽는 출력](https://learn.chatgpt.com/docs/non-interactive-mode)

| 줄 | 뜻 |
|---|---|
| `thread.started`, `turn.started` | 시작. AI 가 답하기 전에 나온다 |
| `item.completed` 이고 `item.type` 이 `agent_message` | `item.text` 에 답의 글이 **통째로** 있다. 여러 번 오면 마지막 것이 답이다 |
| `error` | 다시 연결한다는 알림일 수도 있다. 끝이 아니다 |
| `turn.completed` / `turn.failed` | 성공 / 실패의 끝. 실패의 글은 `error.message` |

- **답을 조각으로 내보내지 않는다. 끝에 한꺼번에만 내보낸다** (소스).
- 종료 코드: 성공 0, 실패 1 (소스). 문서에는 종료 코드가 없다.
- 로그인되지 않았으면 `turn.*` 줄 없이 표준 오류에만 이유를 쓰고 1 로 끝난다 (소스).

**한도 시간**: 첫 신호까지 120초, 신호 사이 1,800초.

- 답을 다 만들 때까지 아무 줄도 오지 않을 수 있어 120초로는 안 된다. 걸리는 시간의 공식 수치는 없다. OpenAI 의 [긴 작업 예제](https://developers.openai.com/api/docs/guides/background)가 쓰는 30분을 따랐다 (정함).
- Codex 는 300초 동안 조용한 연결을 스스로 끊는다(`stream_idle_timeout_ms`). [설정 참고](https://learn.chatgpt.com/docs/config-file/config-reference) 그래서 30분을 다 기다리는 일은 드물다.
- 연결이 안 되면 끝없이 다시 시도하며 `Reconnecting...` 을 내보낸다 (소스). 이것이 신호로 세어지면 한도 시간이 영원히 다시 시작된다. `--disable unbounded_connection_retries` 로 끄고, `Reconnecting...` 으로 시작하는 `error` 는 신호로 세지 않는다.

**설치와 로그인 확인**

| 알아낼 것 | 방법 | 요청 없이 | 자격 증명 파일을 qara 가 읽지 않고 |
|---|---|---|---|
| 설치 | `codex --version` 이 종료 코드 0 | 예 | 예 |
| 로그인 | `codex -c cli_auth_credentials_store="file" login status` 의 표준 오류가 `Logged in using ChatGPT` | 예 | 예 |

- [명령 참고](https://learn.chatgpt.com/docs/developer-commands). 직접 돌려 로그인된 경우(0)와 `Not logged in`(1)을 확인했다.
- API 키로 로그인해도 종료 코드는 0 이다. 구독인지는 글로 가른다. 그 글에는 가린 키가 나오므로 로그에 남기지 않는다.
- 저장된 로그인이 아직 유효한지는 알려 주지 않는다. 실제 요청에서 드러난다.
- 설정에서 로그인을 키체인에 두기로 한 사용자는 "로그인되지 않음"으로 나온다. `--ignore-user-config` 가 그 설정을 읽지 않아 실행도 되지 않으므로, 확인과 실행의 결과를 맞춘 것이다 (소스. 재현하지는 않음).

**환경 변수** ([환경 변수](https://learn.chatgpt.com/docs/config-file/environment-variables))

- 넘길 것: `PATH`, `HOME`, `USER`, `LANG`, `LC_ALL`, `TMPDIR`. 사용자가 정해 두었으면 `CODEX_HOME` 도 넘긴다. 로그인에 있어야 하는 것은 `HOME`(또는 `CODEX_HOME`)이다 (직접 돌림).
- 넘기지 않을 것, 계정과 요금을 바꾼다: `CODEX_API_KEY` (구독 대신 API 요금. `login status` 에 드러나지 않는다), `CODEX_ACCESS_TOKEN`, `OPENAI_FEDERATION_RULE_ID`, `OPENAI_IDENTITY_TOKEN_FILE`, `OPENAI_ORGANIZATION`, `OPENAI_PROJECT`, 그 밖에 `OPENAI_` 로 시작하는 모든 것.

**글만 받게 하는 방법**: 위의 인자로 명령 실행, 웹, 앱, 플러그인, 훅, 메모리, 하위 에이전트, 스킬, 사용자 설정과 규칙 파일, 실행한 폴더의 `AGENTS.md` 를 끈다. 끌 수 없는 것은 아래와 같다 (소스).

- 사용자의 전역 지시(`$CODEX_HOME/AGENTS.md`, `AGENTS.override.md`)가 답에 섞일 수 있다. 로그인과 같은 폴더에 있어 폴더를 바꿔 피할 수도 없다.
- Codex 의 기본 지시와 도구 몇 개가 남는다. 쓸 수 있는 도구를 물으니 `apply_patch`, `functions.exec`, `clock.sleep`, MCP 자원을 읽는 것 등 열 개를 답했다 (직접 돌림). 파일 쓰기는 읽기 전용 샌드박스가 막고, `functions.exec` 는 격리된 JavaScript 실행이다 (소스). 명령 실행과 웹 검색은 목록에 없었다.
- 회사가 관리하는 설정이 적용된다. [관리 설정](https://learn.chatgpt.com/docs/enterprise/managed-configuration)
- `$CODEX_HOME` 에 상태와 로그를 쓴다.

**답변 수준**: `model_reasoning_effort` 가 있다. CLI 에 들어 있는 모든 모델이 `medium` 과 `high` 를 받는다 (소스). 넘기지 않으면 모델마다 다르고, 첫째 모델은 `low` 다.

**사용 한도와 잘림**: JSON 에 원인을 나타내는 칸이 없어 `turn.failed` 의 글로만 가른다 (소스). 문구가 바뀌면 `cli_failed` 로 간다. 5절의 표 참고.

**멈추는 방법**: SIGTERM 을 보낸다. 자식까지 정리하고 1 로 끝나며, 끝을 알리는 줄은 없다. 몇 초 안에 끝나지 않으면 그룹 전체에 SIGKILL (소스).

**설치와 로그인 안내** ([설치](https://learn.chatgpt.com/docs/codex/cli), [로그인](https://learn.chatgpt.com/docs/auth))

- 설치 (macOS, Linux): `curl -fsSL https://chatgpt.com/codex/install.sh | sh`. 또는 `npm install -g @openai/codex`, macOS 는 `brew install --cask codex`.
- 로그인: `codex login`. 브라우저가 없으면 `codex login --device-auth`.
- ChatGPT 데스크톱 앱 안에도 CLI 가 있다. 앱만 설치한 사용자의 `PATH` 에 언제나 잡히는지는 확인하지 못함: 문서에 없다.

### 1.3 Antigravity CLI (`agy`)

확인한 버전: 1.6.3 (macOS). "이슈"는 공식 저장소에 사용자가 올린 보고이고 Google 의 보증이 아니다.

**이름과 명령**: PRD 4.4 의 "Antigravity CLI(`agy`)"는 공식 문서와 같다. [시작하기](https://antigravity.google/docs/getting-started/?tab=cli)

**실행 방법**: 표준 입력으로 JSON 한 줄을 쓰고 닫는다. `-p` 는 쓰지 않는다. `-p` 는 글을 인자로만 받아 길이 한도에 걸리고 프로세스 목록에 보인다. [대화 화면 없는 실행](https://antigravity.google/docs/cli/headless)

```text
agy --no-server --agent qara-text
  --input-format stream-json --output-format stream-json
  --disable-slash-commands --effort <medium 또는 high>
  --log-file <임시 파일> --settings <아래의 설정 JSON>
```

```json
{"event":"user","message":{"content":"<보낼 글>"}}
```

임시 폴더에 `.agents/agents/qara-text.md` 하나를 미리 만든다. 기능을 끄기 위해서다. [하위 에이전트](https://antigravity.google/docs/subagents)

```markdown
---
name: qara-text
description: Text only answer.
mainAgent: true
subagent: false
excludeDefaultComponents: true
inheritCustomizations: false
inheritMcp: false
tools: []
commandExecutionPolicy: off
---
Answer the user's request directly with text only.
```

설정 JSON 은 이번 실행에만 적용된다. [설정](https://antigravity.google/docs/settings?tab=cli), [권한](https://antigravity.google/docs/permissions)

```json
{"agentMode":"","toolPermission":"strict","allowNonWorkspaceAccess":false,"enableTerminalSandbox":true,
 "useG1Credits":false,"modelProvider":"","disableSlashCommands":true,
 "trustedWorkspaces":["<임시 폴더의 실제 경로>"],
 "permissions":{"allow":[],"ask":[],"deny":["read_file(*)","write_file(*)","command(*)","read_url(*)","execute_url(*)","download_url(*)","mcp(*)"]}}
```

- `"agentMode":""` 가 꼭 있어야 한다. 1.5.7 부터 정하지 않은 `-p` 실행은 `auto` 로 돌고, `auto` 는 폴더 밖의 파일도 묻지 않고 읽는다. [변경 기록](https://antigravity.google/docs/changelog)
- `"modelProvider":""` 와 `"useG1Credits":false` 는 구독이 아닌 요금이 나오는 것을 막는다. [크레딧](https://antigravity.google/docs/cli/credits)
- 글의 길이 한도: 확인하지 못함. 문서에 없다. 한 줄은 500만 자도 읽는다 (1.6.3, 직접 돌림). 모델의 문맥은 512K 토큰까지다. [모델](https://antigravity.google/docs/models)
- 이 명령 그대로 답을 받았다. 새 임시 폴더의 에이전트도 막히지 않았다 (직접 돌림).

**출력의 모양**

| 줄 | 뜻 |
|---|---|
| `init` | 시작. AI 가 답하기 전에 나온다. 여기의 `tools` 는 끈 도구까지 보여 주므로 판단에 쓰지 않는다 (직접 돌림) |
| `step_update` 이고 `step_type` 이 `agent_response` | `text_delta` 가 답의 조각이다. `state` 가 `DONE` 인 줄에도 있을 수 있다 |
| `result` | 끝. `status`, `response`(답 전체), `error`, `finished_reason`, `denied_actions` |

- 답을 조각으로 내보낸다. 한꺼번에만 내보내지 않는다.
- 성공인지는 `result.status` 가 `SUCCESS` 이고 `response` 가 비어 있지 않은 것으로 본다. 종료 코드로 보지 않는다. 표준 입력 방식은 모델이 실패해도 이어 가도록 돼 있어 0 으로 끝날 수 있다. [변경 기록](https://antigravity.google/docs/changelog) 1.2.10
- 종료 코드: 0 성공, 1 답을 내지 못함, 2 잘못된 사용, 3 모델이나 API 의 실패(표준 오류에 `AGY_ERROR: {...}`).
- `finished_reason` 은 일찍 끝난 까닭이고, 온전한 답에는 없다 (1.6.3, 직접 돌림).
- 답을 낸 뒤 프로세스가 끝나지 않는다는 [보고](https://github.com/google-antigravity/antigravity-cli/issues/947)가 있다. `result` 를 받으면 성공이든 실패든 답을 확정하고, 프로세스가 끝나기를 기다리지 않고 끝낸다 (정함).

**한도 시간**: 첫 신호까지 120초, 신호 사이 300초. CLI 가 분당 한도를 만나면 4분까지 스스로 기다렸다 다시 하기 때문이다(변경 기록 1.5.10). 생각하는 동안 신호가 오는지는 확인하지 못함: 문서에 없다.

**설치와 로그인 확인**

| 알아낼 것 | 방법 | 요청 없이 | 자격 증명 파일을 qara 가 읽지 않고 |
|---|---|---|---|
| 설치 | `agy --version` 이 종료 코드 0 | 예 | 예 |
| 로그인 | `agy login --status`. 로그인돼 있으면 0, 아니면 1 (1.5.28 부터) | 예 | 예 |

- [설치와 로그인](https://antigravity.google/docs/install?tab=cli). 로그인된 경우의 0 은 직접 돌려 확인했다. 출력에 이메일이 나올 수 있어 종료 코드만 보고 버린다.

**환경 변수**

- 넘길 것: `PATH`, `HOME`, `USER`, `LANG`, `LC_ALL`, `TMPDIR`. macOS 에서 로그인에 있어야 하는 것은 `HOME` 이다 (직접 돌림). Linux 는 로그인을 Secret Service 에 두므로 `DBUS_SESSION_BUS_ADDRESS` 가 있으면 넘긴다. 정말 필요한지는 확인하지 못함: Linux 에서 돌려 보지 않았다. [문제 해결](https://antigravity.google/docs/cli/troubleshooting)
- qara 가 값을 정해 넣을 것: `AGY_CLI_DISABLE_AUTO_UPDATE=true`.
- 넘기지 않을 것, 계정과 요금을 바꾼다: `GEMINI_API_KEY`, `GOOGLE_API_KEY`, `AGY_ADC_AUTH`, `GOOGLE_CLOUD_QUOTA_PROJECT`, `GOOGLE_CLOUD_LOCATION`, `GOOGLE_GEMINI_BASE_URL`.

**글만 받게 하는 방법**: 한 번에 끄는 옵션은 없다. Google 의 협력자가 [이슈 2690](https://github.com/google-antigravity/antigravity-cli/issues/2690)에서 확인했다. 위의 에이전트 파일(도구를 빼고 사용자의 설정을 물려받지 않음), 거절 규칙, 임시 폴더를 겹친다. 남는 한계:

- 사용자의 훅(`~/.gemini/config/hooks.json`)을 끄는 방법이 없다. 이 에이전트에서도 도는지는 확인하지 못함: 문서에 없다.
- 뒤에서 도는 작업을 다루는 도구 `manage_task` 하나가 남는다. 쓸 수 있는 도구를 물으니 이것만 답했다 (직접 돌림).
- 웹 검색 도구에 맞는 거절 규칙이 문서에 없다. 에이전트의 `tools: []` 로만 뺀다.
- **보낸 글과 답이 사용자의 컴퓨터(`~/.gemini/antigravity-cli`)에 남고, 저장을 끌 수 없다.** qara 는 실행이 끝나면 `init` 에서 받은 번호로 자기가 만든 대화만 지운다 (정함). 아래는 모두 직접 돌려 본 것이다.
  - `agy conversations clean --yes <번호>`. `--yes` 를 번호 뒤에 두면 지우지 않고 오류로 끝난다.
  - 이것만으로는 보낸 글과 답의 전문이 `brain/<번호>` 폴더에 남는다. qara 가 그 폴더도 지운다. 번호가 UUID 모양인지 먼저 본다.
  - 둘을 다 해도 `conversation_summaries.db` 에 보낸 글의 앞부분이 제목으로 남는다. 이것은 지우지 못한다.
  - `implicit/` 에 실행마다 읽을 수 없는 작은 파일(약 324바이트)이 하나 남는다. 무엇이 들었는지는 확인하지 못했다. 이름이 대화 번호와 달라 어느 실행의 것인지 가릴 수 없으므로 지우지 않는다.
  - 문서: [대화](https://antigravity.google/docs/cli/conversations)
- Google 은 개인 계정의 대화를 제품 개선에 쓸 수 있다. 사용자가 CLI 설정에서 끌 수 있다. 설치 안내에 적는다. [저장소의 안내](https://github.com/google-antigravity/antigravity-cli)

**답변 수준**: `--effort` 가 있고 이번 실행에만 적용된다. 조절되는 모든 모델이 `medium` 과 `high` 를 받는다. 기본 모델(유료 요금제는 Neon, 무료는 Helium)의 처음 값은 `high` 다. [effort](https://antigravity.google/docs/cli/commands/effort)

**사용 한도와 잘림**

- 사용 한도: `AGY_ERROR` 의 `error_code` 가 429 이거나 `result.error` 에 `RESOURCE_EXHAUSTED` 가 있다 (이슈 1018).
- 잘림: 전용 표시가 문서에 없다. 실행 파일 안에 `response exceeded the output token limit` 이라는 글이 있어 `output token limit` 으로 가른다.
- **한 번에 받는 답이 생각을 합쳐 65,535 토큰까지다** (변경 기록 1.5.6, 1.5.23). 아주 긴 HTML 은 이 연결에서 잘릴 수 있다.

**멈추는 방법**: 프로세스 그룹에 SIGTERM 을 보낸다. 0.5초 안에 1 로 끝난다 (1.6.3, 직접 돌림. 문서에는 없다). 몇 초 안에 끝나지 않으면 그룹 전체에 SIGKILL. SIGINT 를 보내면 `finished_reason` 이 `interrupted` 인 `result` 를 낸다는 [보고](https://github.com/google-antigravity/antigravity-cli/issues/1458)가 있다.

**설치와 로그인 안내** ([설치](https://antigravity.google/docs/install?tab=cli))

- 설치 (macOS, Linux): `curl -fsSL https://antigravity.google/cli/install.sh | bash`. `~/.local/bin` 에 놓이므로 qara 서버의 `PATH` 에 이 폴더가 있어야 한다.
- 로그인: `agy login`. 브라우저가 없으면 `agy login --no-browser`.

## 2. API

셋 모두 요청 하나에 글 하나를 보내고 도구를 넣지 않는다. 멈출 때는 연결을 닫는다.

### 2.1 Anthropic

**요청**: `POST https://api.anthropic.com/v1/messages`. 머리말은 `x-api-key: <키>`, `anthropic-version: 2026-10-21`, `content-type: application/json`. [스트리밍](https://platform.claude.com/docs/en/build-with-claude/streaming), [버전](https://platform.claude.com/docs/en/api/versioning)

```json
{
  "model": "claude-opus-5-6",
  "max_tokens": 128000,
  "stream": true,
  "output_config": {"effort": "medium"},
  "messages": [{"role": "user", "content": "<보낼 글>"}]
}
```

- `temperature`, `top_p`, `top_k` 를 넣지 않는다. 이 버전에서는 넣으면 모든 모델이 400 으로 거절한다.
- `thinking` 을 넣지 않는다. 기본 모델은 언제나 스스로 생각하고, 끄라고 하면 400 으로 거절한다. [흔한 오류](https://platform.claude.com/docs/en/api/errors#common-validation-errors)

**조각**: SSE 다. `message_start` → 블록마다 `content_block_start`, `content_block_delta`, `content_block_stop` → `message_delta` → `message_stop`. 사이에 `ping` 이 온다. `content_block_delta` 가운데 `delta.type` 이 `text_delta` 인 것의 `delta.text` 가 답의 조각이다. 모르는 이벤트는 넘긴다.

**끝과 잘림**: `message_delta` 의 `delta.stop_reason` 으로 안다. `message_stop` 없이 연결이 끝나면 온전한 답이 아니다. [멈춘 이유](https://platform.claude.com/docs/en/build-with-claude/handling-stop-reasons)

| `stop_reason` | 뜻 |
|---|---|
| `end_turn` | 끝 |
| `max_tokens`, `model_context_window_exceeded` | 잘림 |
| `refusal` | AI 가 답하기를 거절했다. HTTP 는 200 이다 |

**오류**: 본문은 `{"type":"error","error":{"type":"...","message":"..."},"request_id":"..."}` 다. 스트림 도중에는 `event: error` 로 온다. [오류](https://platform.claude.com/docs/en/api/errors)

| 경우 | HTTP | `error.type` | 가르는 방법 |
|---|---|---|---|
| 키가 거절됨 | 401 | `authentication_error` | 상태 코드 |
| 사용 한도 | 429 | `rate_limit_error` | 상태 코드. 월 한도면 `error.details.error_code` 가 `enforced_spend_limit_reached` |
| 사용자가 정한 지출 한도 | 400 | `invalid_request_error` | `message` 가 `You have reached your specified` 로 시작한다. [한도](https://platform.claude.com/docs/en/api/rate-limits) |
| 결제 문제 | 402 | `billing_error` | 상태 코드 |
| 모르는 모델 이름 | 404 | `not_found_error` | 상태 코드. 주소는 고정이므로 404 는 모델 이름 때문이다 |
| 보낸 글이 너무 김 | 400 | `invalid_request_error` | `message` 에 `prompt is too long`. [문맥 길이](https://platform.claude.com/docs/en/build-with-claude/context-windows) |
| 보낸 바이트가 너무 큼 (128MB) | 413 | `request_too_large` | 상태 코드 |
| 모델이 설정을 받지 않음 | 400 | `invalid_request_error` | `message` 에 `max_tokens`, `effort`, `thinking` 가운데 하나 |
| 서버 오류, 붐빔 | 500, 504, 529 | `api_error`, `timeout_error`, `overloaded_error` | 상태 코드 |

400 은 종류 이름이 같아 `message` 로 가를 수밖에 없다. 문구는 바뀔 수 있으므로, 맞는 것이 없으면 `provider_error` 로 보낸다.

**모델과 요금** (100만 토큰마다. [모델](https://platform.claude.com/docs/en/models/overview))

| 이름 | 입력 | 출력 | 답의 최대 길이 | 문맥 길이 |
|---|---|---|---|---|
| `claude-fable-5-2` | $8 | $40 | 128K | 1M |
| **`claude-opus-5-6`** (기본 모델) | $4 | $20 | 128K | 1M |
| `claude-sonnet-5-6` | $2 | $10 | 128K | 1M |
| `claude-haiku-5-5` | $0.10 (입력이 10만 토큰을 넘으면 $0.50) | $0.50 ($2.50) | 128K | 1M |

**답변 수준에 맞출 설정**: `output_config.effort`. 값은 `low`, `medium`, `high`, `xhigh`, `max` 다. 생각한 토큰도 `max_tokens` 와 출력 요금에 들어간다. [effort](https://platform.claude.com/docs/en/build-with-claude/effort)

**한도 시간**: 첫 신호까지 180초, 신호 사이 180초. 생각하는 동안에도 글이 없는 이벤트를 보내 연결을 유지한다고 하지만([생각하는 동안](https://platform.claude.com/docs/en/build-with-claude/thinking/reference/blocks#avoid-timeouts-while-claude-thinks)) 간격은 적혀 있지 않다. Anthropic 의 공식 프로그램인 Claude Code 가 같은 API 를 부를 때 쓰는 값이 둘 다 180초라 그 값을 따른다. [스트림 감시](https://code.claude.com/docs/en/network-config#streaming-idle-watchdogs)

**키의 길이**: 확인하지 못함. 공식 문서에는 `sk-ant-` 로 시작한다는 것만 있고 길이가 없다. [API 키](https://platform.claude.com/docs/en/manage-claude/api-keys)

### 2.2 OpenAI

**요청**: Responses API 를 쓴다. 새 프로젝트에 권하는 규격이다. `POST https://api.openai.com/v1/responses`, 머리말은 `Authorization: Bearer <키>`, `Content-Type: application/json`. [규격 고르기](https://developers.openai.com/api/docs/guides/migrate-to-responses), [요청](https://developers.openai.com/api/reference/resources/responses/methods/create)

```json
{
  "model": "gpt-6.2-sol",
  "input": "<보낼 글>",
  "stream": true,
  "store": false,
  "max_output_tokens": 128000,
  "reasoning": {"effort": "medium"}
}
```

- **`store: false` 를 꼭 넣는다.** 처음 값은 `true` 이고 답이 OpenAI 에 30일 이상 저장된다. 넣어도 악용 감시 기록은 따로 최대 30일 남는다. [데이터](https://developers.openai.com/api/docs/guides/your-data)

**조각**: SSE 다. `response.created` 로 시작하고, `response.output_text.delta` 의 `delta` 가 답의 조각이다. [스트림 이벤트](https://developers.openai.com/api/reference/resources/responses/streaming-events)

**끝과 잘림**

| 이벤트 | 뜻 |
|---|---|
| `response.completed` | 끝 |
| `response.incomplete` 이고 `incomplete_details.reason` 이 `max_output_tokens` | 잘림 |
| `response.failed`, `error` | 실패. 아래 표의 `code` 가 여기로 올 수도 있다 |

끝 이벤트 없이 연결이 닫히면 실패다.

**오류**: 본문은 `{"error":{"message","type","param","code"}}` 다. [오류 코드](https://developers.openai.com/api/docs/guides/error-codes)

| 경우 | HTTP | `code` | 가르는 방법 |
|---|---|---|---|
| 키가 거절됨 | 401 | `invalid_api_key` (직접 돌림. 문서에는 없음) | 상태 코드 |
| 사용 한도 | 429 | `rate_limit_exceeded`, `slow_down` | 상태 코드 |
| 잔액, 지출 한도 | 429 | `credit_balance_exhausted`, `insufficient_quota` 등 | 상태 코드 |
| 모르는 모델 이름 | 404 | `model_not_found` | `code` |
| 보낸 글이 너무 김 | 400 | `context_length_exceeded` | `code` |
| 모델이 설정을 받지 않음 | 400 | `unsupported_parameter`, `unsupported_value` | `code`, 또는 `param` 이 `max_output_tokens` 나 `reasoning` 으로 시작 |
| 붐빔 | 503 | `server_is_overloaded` | 상태 코드 |

`max_output_tokens` 가 모델의 최대보다 클 때의 `code` 는 확인하지 못함: 문서에 없다. 그래서 `param` 도 본다.

**모델과 요금** (100만 토큰마다. [요금](https://developers.openai.com/api/docs/pricing), [모델](https://developers.openai.com/api/docs/models))

| 이름 | 입력 | 출력 | 답의 최대 길이 | 문맥 길이 |
|---|---|---|---|---|
| `gpt-6.3-astra` | $8 | $40 | 128K | 1.05M |
| **`gpt-6.2-sol`** (기본 모델) | $2 | $10 | 128K | 1.05M |
| `gpt-6.1-terra` | $1 | $5 | 128K | 1.05M |
| `gpt-6-luna` | $0.10 | $0.50 | 128K | 1.05M |

입력이 272,000 토큰을 넘으면 그 요청 전체의 입력은 2배, 출력은 1.5배다.

**답변 수준에 맞출 설정**: `reasoning.effort`. 생각한 토큰도 `max_output_tokens` 와 출력 요금에 들어간다. [생각](https://developers.openai.com/api/docs/guides/reasoning)

**한도 시간**: 첫 신호까지 120초, 신호 사이 300초. 생각하는 동안 이벤트가 온다는 약속이 문서에 없다. OpenAI 의 Codex 가 같은 API 에 쓰는 값이 300초다. [설정 참고](https://learn.chatgpt.com/docs/config-file/config-reference)

**키의 길이**: 확인하지 못함. 문서에 없다.

### 2.3 Google

**요청**: Interactions API 를 쓴다. 새 프로젝트에 권하는 규격이다. `POST https://generativelanguage.googleapis.com/v1beta/interactions`, 머리말은 `x-goog-api-key: <키>`, `Content-Type: application/json`. [개요](https://aistudio.google.com/docs/interactions-overview)

```json
{
  "model": "gemini-helium",
  "input": "<보낼 글>",
  "stream": true,
  "store": false,
  "generation_config": {"max_output_tokens": 196608, "thinking_level": "medium", "thinking_summaries": "auto"}
}
```

- **`store: false` 를 꼭 넣는다.** 처음 값은 `true` 이고 글과 답이 Google 에 저장된다(유료 55일, 무료 1일).
- **무료 등급의 키로 보낸 글은 Google 의 제품 개선에 쓰인다.** 유료는 쓰이지 않는다. 설정 화면의 안내에 적는다. [요금](https://aistudio.google.com/docs/pricing)
- `temperature`, `top_p`, `top_k` 를 넣지 않는다.

**조각**: SSE 다. `interaction.created` 로 시작하고, `step.delta` 가운데 `delta.type` 이 `text` 인 것의 `delta.text` 가 답의 조각이다. `thought_summary` 와 `thought_signature` 는 답에 넣지 않고 신호로만 센다. [스트리밍](https://aistudio.google.com/docs/streaming)

**끝과 잘림**: `interaction.completed` 의 `interaction.status` 로 안다. [긴 답](https://aistudio.google.com/docs/long-decode)

| `status` | 뜻 |
|---|---|
| `completed` | 끝 |
| `requires_continuation` | 한 요청의 상한(생각과 답을 합쳐 65,536 토큰)에 닿았다. 이어 받는다 |
| `incomplete` | 잘림 |
| `failed`, `cancelled`, `requires_action` | 실패 |

**이어 받기**: `requires_continuation` 이 오면 같은 설정과 같은 `input` 에 `continuation_token` 을 더해 다시 부르고, 조각을 이어 붙인다. `max_output_tokens` 를 다 쓸 때까지다. 실패한 요청을 다시 보내는 것이 아니라 한 답의 나머지를 받는 것이라, 스스로 다시 시도하지 않는다는 에픽 #2 의 결정과 부딪히지 않는다고 보았다 (정함). 그때까지 만든 글이 다음 요청의 입력으로 다시 세어져 요금이 든다.

**오류**: 본문은 `{"error":{"code":"...","message":"..."}}` 다. [오류](https://aistudio.google.com/docs/api-errors) 가짜 키로 보내 보니 옛 규격(숫자 `code`)이 배열에 담겨 왔다. 두 모양을 모두 읽는다 (직접 돌림).

| 경우 | HTTP | `code` | 가르는 방법 |
|---|---|---|---|
| 키가 거절됨 | 400, 401, 403 | `authentication`, `permission_denied`, 옛 규격의 `API_KEY_INVALID` | 401 과 403 은 상태 코드. 400 은 `details` 의 `reason` 이 `API_KEY_INVALID` |
| 사용 한도 | 429 | `rate_limit_exceeded`, `quota_exceeded`, `too_many_requests` | 상태 코드 |
| 선불 잔액 없음 | 402 | `payment_required` | 상태 코드 |
| 모르는 모델 이름 | 404 | `model_not_found` | `code` |
| 보낸 글이 너무 김 | 확인하지 못함: 새 규격의 문서에 정해진 코드가 없다 | | 본보기가 없어 `provider_error` 로 간다 |
| 모델이 설정을 받지 않음 | 400 | `invalid_request`, `parameter_unknown` | `message` 에 `max_output_tokens` 나 `thinking_level` |
| 서버 오류 | 500, 503, 504 | `api_error` 등 | 상태 코드 |

**모델과 요금** (100만 토큰마다. 출력에 생각이 들어간다. [요금](https://aistudio.google.com/docs/pricing), [모델 고르기](https://aistudio.google.com/docs/choosing-a-model))

| 이름 | 입력 | 출력 | 무료 등급 | 문맥 길이 |
|---|---|---|---|---|
| `gemini-4-carbon` | $4 | $20 | 안 됨 | 1M (입력, 생각, 답이 함께 씀) |
| `gemini-4-neon` | $3 | $15 | 안 됨 | 같음 |
| **`gemini-helium`** (기본 모델) | $1.50 | $7.50 | 됨 | 같음 |

**답변 수준에 맞출 설정**: `generation_config.thinking_level`. Helium 과 Neon 의 처음 값은 `high` 다. 생각한 토큰도 `max_output_tokens` 에 들어간다. [생각](https://aistudio.google.com/docs/thinking)

**한도 시간**: 첫 신호까지 120초, 신호 사이 900초. 첫 65,536 토큰 뒤에는 약 5,000 토큰씩 묶여 오고 그 사이의 멈춤이 정상이라고 문서가 적었다. 문서는 읽기 제한 시간을 15~20분으로 두라고 한다. [긴 답](https://aistudio.google.com/docs/long-decode)

**키의 길이**: 확인하지 못함. 문서에 없다. [API 키](https://aistudio.google.com/docs/api-key)

## 3. 로컬 모델

Ollama v0.40.25 의 문서와 소스를 읽었다. 이 컴퓨터에 Ollama 가 없어 돌려 보지 않았다.

**쓸 규격**: Ollama 의 `POST {주소}/api/chat` 하나 (정함). 서버들이 공통으로 쓰는 규격은 OpenAI 호환(`/v1/chat/completions`)이지만 쓰지 않는다.

- OpenAI 호환 규격으로는 문맥 길이를 요청에 넣을 수 없다. [OpenAI 호환](https://docs.ollama.com/api/openai-compatibility)
- 그대로 두면 Ollama 는 넘는 글의 앞부분을 **아무 표시 없이 버린다** (소스: [llama_server.go](https://github.com/ollama/ollama/blob/v0.40.25/llm/llama_server.go#L340)). VRAM 이 24GiB 보다 작으면 처음 문맥이 4천 토큰이라 qara 의 글은 쉽게 넘친다. [문맥 길이](https://docs.ollama.com/context-length) `/api/chat` 만 이것을 오류로 바꿀 수 있다.

| 서버 | 이 규격으로 되는가 |
|---|---|
| Ollama 0.12.6 이상 | 됨 |
| LocalAI | 보장하지 않음. 주소는 있으나 서버 설정보다 큰 문맥 길이를 말없이 낮춘다 (소스) |
| SGLang | 쓰지 않음. 주소는 있으나 잘린 답에도 끝이라고만 알려 준다 (소스) |
| LM Studio, llama.cpp, vLLM | 안 됨. OpenAI 호환만 있다 |
| Jan | 확인하지 못함: 문서가 `/v1` 만 말한다 |

**요청**

```json
{
  "model": "<사용자가 적은 이름>",
  "messages": [{"role": "user", "content": "<보낼 글>"}],
  "stream": true,
  "truncate": false,
  "shift": false,
  "think": false,
  "options": {"num_ctx": 32768}
}
```

- `"truncate": false, "shift": false` 를 **둘 다** 넣는다. 그러면 넘는 글은 400 으로 거절되고, 답을 쓰다 문맥이 차면 잘림으로 끝난다. 두 칸은 문서 사이트에 없고 소스에만 있다 ([types.go](https://github.com/ollama/ollama/blob/v0.40.25/api/types.go#L170)). `shift` 는 0.12.6 부터 있고 옛 버전은 모르는 칸을 무시하므로, `GET /api/version` 이 더 낮으면 보내지 않고 올리라고 안내한다.
- 보내기 전에 `POST /api/show` 에 모델 이름만 보내 최대 문맥, 생각을 지원하는지, 클라우드 모델인지를 안다. [모델 정보](https://docs.ollama.com/api-reference/show-model-details)

**문맥 길이**: 요청의 `options.num_ctx` 로 넣는다. 사용자가 서버에서 할 설정은 없다. 값은 4절에 있다.

**조각과 끝**: 한 줄에 JSON 하나다. `message.content` 가 답의 조각이고, `message.thinking` 은 답에 넣지 않고 신호로만 센다. `"done": true` 가 끝이고 `done_reason` 이 `length` 면 잘림이다. `done` 없이 끝나면 HTTP 200 이어도 실패다. [스트리밍](https://docs.ollama.com/api/streaming), [오류](https://docs.ollama.com/api/errors)

**모델 목록**: `GET /api/tags` 의 `models[].name`. [목록](https://docs.ollama.com/api/tags)

**처음 주소**: `http://127.0.0.1:11434`. [FAQ](https://docs.ollama.com/faq)

**오류** (소스: [routes.go](https://github.com/ollama/ollama/blob/v0.40.25/server/routes.go))

| 경우 | 응답 |
|---|---|
| 서버가 꺼져 있음 | HTTP 응답 없이 연결이 거절된다 |
| 모델이 없음 | 404 `{"error":"model '...' not found"}` |
| 글이 문맥을 넘음 | 400. 글에 `context length` 나 `context size` 가 있다 |
| 생각을 지원하지 않는 모델에 `think: true` | 400 `"..." does not support thinking` |
| 줄이 가득 참 | 503 `server busy, please try again.  maximum pending requests exceeded` |
| 답 도중의 오류 | 200 안에 `{"error":"..."}` 한 줄 |

**글이 밖으로 나가지 않게**: PRD 는 로컬 모델이면 설정한 서버로만 보낸다고 약속한다. 그런데 로그인한 Ollama 는 클라우드 모델의 요청을 로컬 주소로 받아 ollama.com 으로 넘긴다. [클라우드](https://docs.ollama.com/cloud/faq)

- 이름의 꼬리표가 `cloud` 이거나 `-cloud` 로 끝나거나, `/api/show` 의 `remote_host` 가 비어 있지 않으면 글을 보내지 않고 막는다 (정함).
- `reqwest` 는 처음부터 리다이렉트를 따라가고 시스템 프록시를 쓴다. 이 연결에서는 둘 다 끈다. [reqwest](https://docs.rs/reqwest/latest/reqwest/)

**한도 시간**: 첫 신호까지 600초, 신호 사이 120초. 모델을 메모리에 올리고 글을 다 읽을 때까지 HTTP 머리말도 오지 않는다. Ollama 가 모델 올리기를 멈춘 것으로 보는 값이 5분이고(소스), 긴 글을 읽는 시간으로 5분을 더했다. 뒤의 5분은 어림값이다.

## 4. 조사가 정한 것

### 4.1 답변 수준

답변 수준 없이 부르는 요청은 "기본"과 같다. 일곱 연결 모두에 맞출 설정이 있다.

| 연결 | 기본 | 깊게 |
|---|---|---|
| Claude Code | `--effort medium` | `--effort high` |
| Codex CLI | `-c model_reasoning_effort="medium"` | `-c model_reasoning_effort="high"` |
| Antigravity CLI | `--effort medium` | `--effort high` |
| Anthropic API | `output_config.effort: "medium"` | `"high"` |
| OpenAI API | `reasoning.effort: "medium"` | `"high"` |
| Google API | `generation_config.thinking_level: "medium"` | `"high"` |
| 로컬 모델 | `think: false` | `/api/show` 의 `thinking.values` 에 이름이 있으면 마지막 이름, 없으면 `true` |

- 여섯 연결을 `medium` 과 `high` 로 맞춘 이유: 세 회사의 지금 모델이 모두 받는 값이고, 회사를 바꿔도 뜻이 같다. 더 높은 값은 받지 않는 모델이 있고, 생각이 답의 길이 한도를 먹어 긴 HTML 이 잘리기 쉽다.
- Google 의 두 연결은 처음 값이 `high` 라 "기본"이 Google 의 처음 값보다 한 단계 낮다.
- **로컬 모델은 생각을 지원하는 모델에서만 통한다.** 지원하지 않는 모델이면 `think` 를 넣지 않고, 답변 수준이 통하지 않는다. 화면에 그렇게 적는다.

### 4.2 기본 모델과 답의 길이 한도

| 회사 | 기본 모델 | 답의 길이 한도 | 출력 요금의 위쪽 한도 (요청 하나) |
|---|---|---|---|
| Anthropic | `claude-opus-5-6` | `max_tokens` 128,000 | $2.56 |
| OpenAI | `gpt-6.2-sol` | `max_output_tokens` 128,000 | $1.28 (입력이 272,000 토큰을 넘으면 $1.92) |
| Google | `gemini-helium` | `max_output_tokens` 196,608 | $1.47 (이어 받으며 다시 세는 입력까지 약 $1.77) |

보낸 글의 입력 요금은 따로다. 위쪽 한도는 한도를 다 썼을 때의 값이고, 보통의 답은 훨씬 적게 든다.

기본 모델을 고른 이유:

- **Anthropic**: 문서가 대부분의 일에 Opus 5.6 으로 시작하라고 권한다. Fable 5.2 는 값이 두 배다. Sonnet 5.6 은 절반 값, Haiku 5.5 는 40분의 1 값이지만, qara 는 PRD 와 디자인처럼 긴 문서를 한 번에 써야 해서 권하는 모델을 따랐다. [모델](https://platform.claude.com/docs/en/models/overview)
- **OpenAI**: 문서가 대부분의 API 작업에 GPT-6.2 Sol 을 `medium` 으로 시작하라고 권한다. Astra 는 값이 네 배다. Terra(절반 값)와 Luna(20분의 1 값)는 같은 문서의 코드와 자료 만들기 순위에서 Sol 아래다. [모델 고르기](https://developers.openai.com/api/docs/guides/model-selection)
- **Google**: 견준 셋 가운데 가장 싸고, 무료 등급의 키로도 연결을 확인할 수 있으며, 긴 답을 이어 받을 수 있다. Neon 은 두 배, Carbon 은 2.7배 값이고 둘 다 유료 키만 된다.

답의 길이 한도의 이유:

- 디자인과 프로토타입 단계의 답은 수백 KB 의 HTML 이고, 10만 토큰쯤 될 수 있다. 생각한 토큰도 한도에 들어간다.
- Anthropic 과 OpenAI 는 모델의 최대가 128,000 이라 그 값으로 한다. 10만 토큰의 답이면 생각에 28,000 이 남는다. "깊게"에서는 잘릴 수 있다.
- Google 은 요청 하나가 65,536 에서 끊겨 이어 받기를 셋까지 한다(65,536 × 3).

사용자가 모델 이름을 직접 적어도 회사마다 이 값을 보낸다.

구독 CLI 의 한도: Claude Code 는 `CLAUDE_CODE_MAX_OUTPUT_TOKENS=128000` 으로 맞춘다. Codex 는 정하는 설정이 없고 모델의 최대에서 잘린다. Antigravity 는 65,535 이고 늘리는 방법을 찾지 못했다.

### 4.3 로컬 모델

- 규격: Ollama 의 `/api/chat`. 되는 서버는 Ollama 0.12.6 이상.
- 답의 길이 한도는 넣지 않는다. 문맥에서 보낸 글을 뺀 나머지가 한도다.
- 문맥 길이 `num_ctx`:

  ```text
  필요    = 올림(보낼 글의 UTF-8 바이트 수 / 3) + 16384
  num_ctx = min(모델의 최대, max(32768, 필요를 32768 의 배수로 올림))
  ```

  - 바이트를 3 으로 나누는 것과 답의 몫 16384 는 어림값이고 공식 근거가 없다. 모자라도 오류나 잘림으로 드러난다.
  - 32768 은 Ollama 가 VRAM 24~48GiB 에서 스스로 고르는 값이다. 배수로 올리는 것은 값이 바뀔 때마다 모델을 다시 올리기 때문이다.
  - 문맥이 길수록 메모리를 더 쓴다. 80억 파라미터 모델이면 32768 에서 약 4.5GiB 가 더 든다(소스의 식으로 계산).

### 4.4 한도 시간

처음 값은 둘 다 120초다. 굵은 값이 다른 것이고, 이유는 연결마다의 절에 있다.

| 연결 | 첫 신호까지 | 신호 사이 |
|---|---|---|
| Claude Code | 120초 | **330초** |
| Codex CLI | 120초 | **1,800초** |
| Antigravity CLI | 120초 | **300초** |
| Anthropic API | **180초** | **180초** |
| OpenAI API | 120초 | **300초** |
| Google API | 120초 | **900초** |
| 로컬 모델 | **600초** | 120초 |

"신호"는 답의 조각만이 아니라 AI 쪽에서 온 모든 줄과 이벤트다. Codex 의 `Reconnecting...` 만 뺀다.

### 4.5 CLI 에 넘기는 환경 변수

| CLI | 사용자의 환경에서 넘길 것 | qara 가 값을 넣을 것 |
|---|---|---|
| 셋 모두 | `PATH`, `HOME`, `USER`, `LANG`, `LC_ALL`, `TMPDIR` | |
| Claude Code | `CLAUDE_CONFIG_DIR` | `CLAUDE_CODE_MAX_OUTPUT_TOKENS=128000`, `DISABLE_AUTO_COMPACT=1`, `DISABLE_AUTOUPDATER=1` |
| Codex CLI | `CODEX_HOME` | |
| Antigravity CLI | `DBUS_SESSION_BUS_ADDRESS` (Linux) | `AGY_CLI_DISABLE_AUTO_UPDATE=true` |

여기에 없는 것은 넘기지 않는다. 그래서 회사 프록시(`HTTPS_PROXY` 등) 뒤에서는 CLI 가 연결되지 않을 수 있다.

## 5. 본보기 출력

키, 토큰, 계정 이름은 없다. 번호는 문서와 소스의 예에 있는 가짜 값이다. 출처를 셋으로 적는다.

- **문서**: 공식 문서나 공개된 시험 자료의 것을 옮겼다.
- **재구성**: 문서나 소스에 적힌 칸과 문구로 만들었다. 실제 출력과 다를 수 있다.
- **본보기 없음**: 얻지 못했다. 이 실패는 `other` 로 보내고, 실제 출력을 얻으면 고친다. 다만 문서에 상태 코드나 `code` 가 적혀 있으면 그것으로 가른다.

### 5.1 Claude Code

성공 (직접 돌림. 번호를 가짜로 바꾸고 칸을 줄임):

```jsonl
{"type":"system","subtype":"init","session_id":"00000000-0000-0000-0000-000000000000","tools":[],"mcp_servers":[],"model":"claude-opus-5-6"}
{"type":"stream_event","event":{"type":"message_start","message":{"id":"msg_1","role":"assistant","content":[]}},"parent_tool_use_id":null}
{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"OK"}},"parent_tool_use_id":null}
{"type":"rate_limit_event","rate_limit_info":{"status":"allowed_warning","resetsAt":1798030800,"rateLimitType":"seven_day","utilization":0.94}}
{"type":"result","subtype":"success","is_error":false,"num_turns":1,"result":"OK","stop_reason":"end_turn","permission_denials":[]}
```

로그인되지 않음, `claude auth status` (직접 돌림. 종료 코드 1. 경로 칸을 뺌):

```json
{"loggedIn":false,"authMethod":"none","apiProvider":"firstParty","analyticsDisabled":false,"loginExpiresAt":null,"consoleProfileSignInOffered":true}
```

로그인되지 않음, `claude -p` (재구성):

```jsonl
{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Not logged in · Please run /login"}]},"error":"authentication_failed"}
{"type":"result","subtype":"success","is_error":true,"result":"Not logged in · Please run /login"}
```

사용 한도 (재구성):

```jsonl
{"type":"rate_limit_event","rate_limit_info":{"status":"rejected","resetsAt":1798000000}}
{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"You've hit your session limit · resets 3:45pm"}]},"error":"rate_limit"}
{"type":"result","subtype":"success","is_error":true,"api_error_status":429,"result":"You've hit your session limit · resets 3:45pm"}
```

잘림 (재구성. `...` 은 문서의 것):

```jsonl
{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"API Error: Claude's response exceeded the ... output token maximum. To configure this behavior, set the CLAUDE_CODE_MAX_OUTPUT_TOKENS environment variable."}]},"error":"max_output_tokens"}
{"type":"result","subtype":"success","is_error":true,"result":"API Error: Claude's response exceeded the ... output token maximum. To configure this behavior, set the CLAUDE_CODE_MAX_OUTPUT_TOKENS environment variable."}
```

### 5.2 Codex CLI

성공 ([문서](https://learn.chatgpt.com/docs/non-interactive-mode). 명령 실행 줄을 뺌):

```jsonl
{"type":"thread.started","thread_id":"0199a213-81c0-7800-8aa1-bbab2a035a53"}
{"type":"turn.started"}
{"type":"item.completed","item":{"id":"item_3","type":"agent_message","text":"Repo contains docs, sdk, and examples directories."}}
{"type":"turn.completed","usage":{"input_tokens":24763,"cached_input_tokens":24448,"output_tokens":122,"reasoning_output_tokens":0}}
```

로그인되지 않음, `codex login status` (직접 돌림. 표준 오류, 종료 코드 1): `Not logged in`

로그인되지 않음, `codex exec` (0.178.0-alpha.5 로 직접 돌림. 표준 오류, 종료 코드 1): ``Error: Not logged in. Run `codex login` or set CODEX_API_KEY.`` 표준 오류의 글은 앞에 `Error: ` 가 붙으므로 떼고 가른다.

사용 한도 (재구성. 문구는 소스의 시험 자료. 작은따옴표가 `’` 다):

```json
{"type":"turn.failed","error":{"message":"You’ve hit your usage limit. Upgrade to Pro (https://chatgpt.com/explore/pro), visit https://chatgpt.com/settings/usage to purchase more credits or try again later."}}
```

잘림 (재구성. 문구는 소스의 시험 자료):

```json
{"type":"turn.failed","error":{"message":"Incomplete response returned, reason: max_output_tokens"}}
```

### 5.3 Antigravity CLI

성공 ([문서](https://antigravity.google/docs/cli/headless). 번호, 사용량, `init` 의 칸을 줄임):

```jsonl
{"event":"init","conversation_id":"9ec58bfd-4d67-4f5e-83a5-9d907e9c6b1f","init":{"cwd":"/home/user/project","tools":["ask_permission","..."],"permission_mode":"request-review"}}
{"event":"step_update","step_update":{"step_index":2,"state":"ACTIVE","step_type":"agent_response","text_delta":"apple"}}
{"event":"step_update","step_update":{"step_index":2,"state":"DONE","step_type":"agent_response","text_delta":"\n"}}
{"event":"result","result":{"conversation_id":"9ec58bfd-4d67-4f5e-83a5-9d907e9c6b1f","status":"SUCCESS","response":"apple\n","num_turns":1}}
```

로그인되지 않음: 전체 출력은 본보기 없음. 실행 파일 안의 문구는 `Error: authentication required. Run '%s' to log in, then retry.` 다.

사용 한도 ([사용자의 보고](https://github.com/google-antigravity/antigravity-cli/issues/1018). 1.2.x 의 것. 첫 줄은 표준 출력, 둘째 줄은 표준 오류):

```text
{"event":"result","result":{"status":"ERROR","response":"","error":"API error (attempt 3): RESOURCE_EXHAUSTED (code 429): Individual quota reached. Please upgrade your subscription to increase your limits. Resets in 2h39m52s.","num_turns":1}}
AGY_ERROR: {"short_error":"RESOURCE_EXHAUSTED (code 429): Individual quota reached. ... Resets in 1h1m35s.","status":"RESOURCE_EXHAUSTED","error_code":429,"code_kind":"http","retryable":true}
```

잘림: 본보기 없음.

### 5.4 Anthropic API

성공 ([문서](https://platform.claude.com/docs/en/build-with-claude/streaming)):

```text
event: message_start
data: {"type": "message_start", "message": {"id": "msg_1nZdL29xx5MUA1yADyHTEsnR8uuvGzszyY", "type": "message", "role": "assistant", "content": [], "model": "claude-opus-5-6", "stop_reason": null, "stop_sequence": null, "usage": {"input_tokens": 25, "output_tokens": 1}}}

event: content_block_delta
data: {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "Hello"}}

event: message_delta
data: {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence":null}, "usage": {"output_tokens": 15}}

event: message_stop
data: {"type": "message_stop"}
```

키가 거절됨 (직접 돌림. 401. 요청 번호를 뺌):

```json
{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}
```

모르는 모델 ([문서](https://platform.claude.com/docs/en/api/errors)의 404 본보기. 모델 이름 때문에 난 404 의 문구는 다를 수 있음):

```json
{"type":"error","error":{"type":"not_found_error","message":"The requested resource could not be found."},"request_id":"req_011CSHoEeqs5C35K2UUqR7Fy"}
```

설정을 받지 않음 (문서의 문구로 재구성. `effort` 와 `max_tokens` 를 거절하는 문구는 확인하지 못함: 문서에 없다):

```json
{"type":"error","error":{"type":"invalid_request_error","message":"adaptive thinking is not supported on this model"}}
```

사용 한도 ([문서](https://platform.claude.com/docs/en/api/rate-limits)의 월 한도 본보기):

```json
{"type":"error","error":{"type":"rate_limit_error","message":"You have reached your API usage limits: ...","details":{"error_code":"enforced_spend_limit_reached"}},"request_id":"req_018EeWyXxfu5pfWkrYcMdjWG"}
```

잘림 (재구성):

```text
event: message_delta
data: {"type": "message_delta", "delta": {"stop_reason": "max_tokens", "stop_sequence": null}, "usage": {"output_tokens": 128000}}
```

### 5.5 OpenAI API

성공 ([문서](https://developers.openai.com/api/reference/resources/responses/streaming-events). 끝의 칸을 줄임):

```jsonl
{"type":"response.output_text.delta","item_id":"msg_123","output_index":0,"content_index":0,"delta":"In","sequence_number":1,"logprobs":[]}
{"type":"response.completed","response":{"id":"resp_123","object":"response","status":"completed","error":null,"incomplete_details":null},"sequence_number":1}
```

키가 거절됨 (직접 돌림. 401. 보낸 키를 `<키>` 로 바꿈). **글에 보낸 키가 들어 있으므로 `message` 를 로그나 화면에 그대로 내보내지 않는다:**

```json
{"error":{"message":"Incorrect API key provided: <키>. You can find your API key at https://platform.openai.com/account/api-keys.","type":"invalid_request_error","code":"invalid_api_key","param":null},"status":401}
```

모르는 모델: 본문의 본보기 없음. 404 와 `model_not_found` 로 가른다.

설정을 받지 않음 (공개된 Codex 소스의 시험 자료):

```json
{"error":{"type":"invalid_request_error","code":"unsupported_value","param":"reasoning.effort","message":"Unsupported value for reasoning.effort"}}
```

사용 한도 (같은 시험 자료. 스트림 안. 칸을 줄임). HTTP 429 의 본문은 본보기 없음:

```json
{"type":"response.failed","sequence_number":3,"response":{"id":"resp_fatal_quota","object":"response","status":"failed","error":{"code":"insufficient_quota","message":"You exceeded your current quota, please check your plan and billing details."},"incomplete_details":null}}
```

잘림 (문서. 칸을 줄임):

```json
{"type":"response.incomplete","response":{"id":"resp_123","object":"response","status":"incomplete","error":null,"incomplete_details":{"reason":"max_output_tokens"},"output":[]},"sequence_number":1}
```

### 5.6 Google API

성공 ([문서](https://aistudio.google.com/docs/streaming). 사이의 이벤트와 사용량을 줄임):

```text
event: interaction.created
data: {"interaction":{"id":"v1_...","status":"in_progress","object":"interaction","model":"gemini-helium"},"event_type":"interaction.created"}

event: step.delta
data: {"index":1,"delta":{"text":"1, 2, 3, 4, 5, 6, ","type":"text"},"event_type":"step.delta"}

event: interaction.completed
data: {"interaction":{"id":"v1_...","status":"completed","object":"interaction","model":"gemini-helium"},"event_type":"interaction.completed"}

event: done
data: [DONE]
```

키가 거절됨 (직접 돌림. **401 이 아니라 400 이고, 본문이 배열이다.** 칸을 줄임):

```json
[{"error":{"code":400,"message":"API key not valid. Please pass a valid API key.","status":"INVALID_ARGUMENT","details":[{"@type":"type.googleapis.com/google.rpc.ErrorInfo","reason":"API_KEY_INVALID","domain":"googleapis.com"}]}}]
```

모르는 모델: 본문의 본보기 없음. 404 와 `model_not_found` 로 가른다.

설정을 받지 않음 (문서. 다른 칸을 거절한 예. `thinking_level` 의 것은 본보기 없음):

```json
{"error":{"code":"invalid_request","message":"The value 'invalid_tool_type_xyz' is not supported for 'type' at 'tools[0]'. Supported values: ..."}}
```

사용 한도: 본문의 본보기 없음. 429 로 가른다.

잘림 (재구성):

```text
event: interaction.completed
data: {"interaction":{"id":"v1_...","status":"incomplete","object":"interaction","model":"gemini-helium"},"event_type":"interaction.completed"}
```

### 5.7 로컬 모델 (Ollama)

성공 (재구성. 칸은 [문서](https://docs.ollama.com/api/chat)):

```jsonl
{"model":"gemma4","created_at":"2025-10-17T23:14:07.414671Z","message":{"role":"assistant","content":"Hello"},"done":false}
{"model":"gemma4","created_at":"2025-10-17T23:14:07.514671Z","message":{"role":"assistant","content":""},"done":true,"done_reason":"stop"}
```

잘림 (재구성): 위의 마지막 줄에서 `"done_reason":"length"`.

아래는 소스의 문구로 재구성한 것이다.

```text
모르는 모델        404  {"error":"model 'no-such-model' not found"}
설정을 받지 않음   400  {"error":"\"llama3.2\" does not support thinking"}
글이 문맥을 넘음   400  {"error":"the prompt is longer than the context length currently available to the model; shorten the prompt, adjust the context length in settings, or use a model with a longer context length"}
```

서버가 꺼져 있음: 본보기 없음. HTTP 응답이 없는 연결 거절이다. 키가 거절됨과 사용 한도: 해당 없음.

## 6. 응답과 실패 종류

세부 원인의 이름은 에픽 #2 의 표와 같다. **새 이름은 둘이다.**

| 새 이름 | 종류 | 뜻 | 더한 이유 |
|---|---|---|---|
| `input_too_long` | `other` | 보낸 글이 모델이 받는 길이를 넘는다 | 다시 보내도 풀리지 않는다. 글을 줄이거나 다른 모델을 고르라고 안내해야 한다 |
| `cloud_model` | `not_configured` | 로컬 모델에 적은 이름이 클라우드 모델이다 | 글이 밖으로 나가는 것을 막고, 다른 모델을 고르라고 안내해야 한다 |

위에서부터 맞춰 보고 처음 맞는 줄을 쓴다.

### 6.1 구독 CLI

| 보이는 것 | 종류 | 세부 원인 |
|---|---|---|
| 셋 모두: 실행 파일을 찾지 못함 | `cli_unavailable` | `cli_missing` |
| 셋 모두: 한도 시간 동안 신호가 없음 | `other` | `timeout` |
| Claude Code: `auth status` 가 1 이거나 `authMethod` 가 `claude.ai` 가 아님 | `cli_unavailable` | `cli_logged_out` |
| Claude Code: `error` 가 `authentication_failed`, `oauth_org_not_allowed` | `cli_unavailable` | `cli_logged_out` |
| Claude Code: `error` 가 `rate_limit`, `billing_error` | `rate_limited` | 비움 |
| Claude Code: `error` 가 `max_output_tokens`, 또는 `result.stop_reason` 이 `max_tokens`, `model_context_window_exceeded` | `truncated` | 비움 |
| Claude Code: `is_error` 이고 글에 `Prompt is too long` | `other` | `input_too_long` |
| Codex: `login status` 가 `Logged in using ChatGPT` 가 아님 | `cli_unavailable` | `cli_logged_out` |
| Codex: 글이 `Not logged in`, `Your access token could not be refreshed`, `unexpected status 401` 로 시작 | `cli_unavailable` | `cli_logged_out` |
| Codex: 글이 `You’ve hit your usage limit`, `Your workspace is out of credits`, `You hit your spend cap`, `Quota exceeded`, `To use Codex with your ChatGPT plan`, `exceeded retry limit, last status: 429`, `rate limit exceeded` 로 시작 | `rate_limited` | 비움 |
| Codex: 글에 `reason: max_output_tokens` | `truncated` | 비움 |
| Codex: 글이 `Codex ran out of room in the model's context window`, 또는 `Input exceeds the maximum length` 가 있음 | `other` | `input_too_long` |
| Antigravity: `login --status` 가 1, 또는 표준 오류에 `authentication required` | `cli_unavailable` | `cli_logged_out` |
| Antigravity: `error_code` 가 429, 또는 `RESOURCE_EXHAUSTED` | `rate_limited` | 비움 |
| Antigravity: 글에 `output token limit` | `truncated` | 비움 |
| 셋 모두: 그 밖의 실패. 끝을 알리는 줄 없이 끝남, 답이 비었음, 거절 | `other` | `cli_failed` |

사용자가 멈춘 것은 실패가 아니므로 이 표로 가르지 않는다.

### 6.2 API

| 보이는 것 | 종류 | 세부 원인 |
|---|---|---|
| 셋 모두: 연결하지 못함 | `other` | `unreachable` |
| 셋 모두: 한도 시간 동안 신호가 없음 | `other` | `timeout` |
| Anthropic 401, OpenAI 401, Google 401·403·`API_KEY_INVALID` | `not_configured` | `api_key_rejected` |
| Anthropic 404 `not_found_error`, OpenAI 와 Google 의 `model_not_found` | `not_configured` | `unknown_model` |
| Anthropic 429·402, 400 이고 `You have reached your specified` 로 시작 | `rate_limited` | 비움 |
| OpenAI 429, 스트림 안의 `rate_limit_exceeded`·`insufficient_quota` | `rate_limited` | 비움 |
| Google 429·402 | `rate_limited` | 비움 |
| Anthropic 400 이고 `prompt is too long`, 413. OpenAI `context_length_exceeded` | `other` | `input_too_long` |
| Anthropic 400 이고 글에 `max_tokens`·`effort`·`thinking` | `not_configured` | `model_rejects_settings` |
| OpenAI 400 이고 `unsupported_parameter`·`unsupported_value`, 또는 `param` 이 `max_output_tokens`·`reasoning` 으로 시작 | `not_configured` | `model_rejects_settings` |
| Google 400 이고 글에 `max_output_tokens`·`thinking_level` | `not_configured` | `model_rejects_settings` |
| Anthropic `stop_reason` 이 `max_tokens`·`model_context_window_exceeded`. OpenAI `response.incomplete` 이고 이유가 `max_output_tokens`. Google `incomplete` | `truncated` | 비움 |
| 그 밖의 모든 오류 응답, 끝 이벤트 없이 끊김, AI 가 답을 거절함 | `other` | `provider_error` |

잔액이 없는 것(402 등)도 `rate_limited` 로 둔 것은 정함이다. AI 쪽이 더 써도 된다고 할 때까지 막힌다는 점이 같다.

### 6.3 로컬 모델

| 보이는 것 | 종류 | 세부 원인 |
|---|---|---|
| 연결 거절 | `other` | `unreachable` |
| 한도 시간 동안 신호가 없음 | `other` | `timeout` |
| 클라우드 모델 (보내기 전에 막음) | `not_configured` | `cloud_model` |
| 404 이고 `model '...' not found`, 400 `invalid model name`, 400 `does not support chat` | `not_configured` | `unknown_model` |
| 400 `does not support thinking` | `not_configured` | `model_rejects_settings` |
| 400 이고 글에 `context length` 나 `context size` | `other` | `input_too_long` |
| `done_reason` 이 `length` | `truncated` | 비움 |
| 그 밖의 모든 오류, `done` 없이 끝남, Ollama 가 0.12.6 보다 낮음 | `other` | `provider_error` |

연결 부품이 없는 줄(`other`, `adapter_missing`)은 AI 쪽의 응답이 아니라 qara 안에서 정해진다.

## 7. 확인하지 못한 것

본문에 적은 것 가운데 연결을 만들 때 중요한 것만 모았다. 1~4 는 실제 AI 에 더 요청을 보내야 안다.

1. 사용자의 전역 지시, 규칙, 훅이 실제로 답에 끼어드는지. 이유: 도구가 남았는지만 AI 에게 물어 보았다. AI 의 답이라 완전한 증거도 아니다.
2. 긴 답을 만드는 동안 신호가 끊기는 가장 긴 시간. 이유: 어느 회사의 문서에도 수치가 없다.
3. "본보기 없음"과 "재구성"의 실제 출력. 이유: 문서에 없다. 사용 한도와 잘림은 일부러 만들기도 어렵다.
4. Google 의 `store: false` 로 이어 받을 때 이음매에 글이 빠지거나 겹치지 않는지. 이유: 문서는 된다고만 적었다.
5. Ollama 가 `truncate: false, shift: false` 에 정말 400 을 주는지. 이유: 소스로만 확인했다. 요금은 들지 않지만 Ollama 를 설치해야 한다. 로컬 모델 연결 이슈에서 가장 먼저 확인한다.
6. Linux 에서의 로그인 확인과 환경 변수. 이유: macOS 에서만 돌려 봤다.
7. 세 회사 API 키의 최대 길이. 이유: 문서에 없다. 300자를 넘는다는 근거도 찾지 못했으므로 이슈에서 정한 300자 한도는 그대로 둔다.
