# 켜기와 검사

명령은 모두 저장소의 맨 위 폴더에서 돌린다.

## 필요한 것

켜져 있는 Docker, Node.js 24, [Rust](https://rustup.rs) 1.94 이상. macOS 와 Linux 에서 쓴다.

## 켜기

```bash
cp .env.example .env
scripts/setup.sh              # 처음 한 번: 패키지를 설치하고 DB 를 만든다
scripts/dev-servers.sh start  # DB, 서버, 화면을 켠다
```

브라우저로 http://127.0.0.1:8301 을 연다. 로그인 화면이 나오면 된다. 처음이면 회원가입으로 가서 가입한다. 연결하지 못했으면 화면이 할 일을 알려 준다. 이 컴퓨터에서만 열린다.

비밀번호 초기화 코드를 메일로 보내려면 `.env` 에 `MAIL_ADDRESS`(Gmail 주소)와 `MAIL_APP_PASSWORD`(그 계정의 [앱 비밀번호](https://myaccount.google.com/apppasswords))를 넣는다. 앱 비밀번호는 빈칸을 빼고 넣는다. 계정 비밀번호로는 되지 않고, 앱 비밀번호는 2단계 인증을 켜야 만들 수 있다. 비워 두어도 나머지는 그대로 쓸 수 있다. 다른 메일 회사를 쓰려면 `MAIL_SERVER_URL` 에 `smtps://<서버>:465` 를 넣는다. 테스트는 이 계정을 쓰지 않는다.

AI 의 API 키를 저장하려면 `.env` 에 `QARA_SECRET_KEY` 를 넣는다. 저장한 키를 암호화하는 비밀 키이고, `openssl rand -base64 32` 로 만든다. 비워 두어도 나머지는 그대로 쓸 수 있다. 바꾸거나 잃어버리면 저장해 둔 API 키를 풀 수 없어 AI 설정에서 다시 넣어야 한다.

```bash
scripts/dev-servers.sh stop   # 이 폴더에서 켠 서버와 화면만 끈다
docker compose stop           # DB 도 끈다. 데이터는 남는다. 다른 작업 폴더의 DB 도 함께 꺼진다
```

`start` 는 꺼져 있는 것만 켜고, 주소를 알려 준다. 서버 코드를 고쳤으면 `stop` 한 뒤 `start` 한다. 로그는 `.dev/` 에 있다.

## 검사

```bash
scripts/check.sh              # 서버와 화면의 검사와 테스트를 모두 돌린다
```

DB 가 꺼져 있으면 켠다. 테스트는 그때 비어 있는 포트와 테스트 DB 를 쓴다. qara 를 켜 둔 채로 돌려도 된다. 테스트 DB 는 돌릴 때마다 비운다.

## 가짜 AI

`.env` 에 `QARA_AI=fake` 를 넣고 서버를 켜면 모든 AI 호출에 실제 AI 대신 가짜 AI 가 답한다. 밖으로 요청이 나가지 않는다. 화면 테스트는 늘 이렇게 켠다. 아무것도 정하지 않으면 짧은 기본 답을 하고, 대본을 넣으면 그대로 답한다. 이 주소들은 가짜 AI 로 켰을 때만 있다.

```bash
# 대본을 모두 바꾼다. 조건(stage, contains)에 맞는 첫 대본을 쓴다. 칸의 뜻은 server/src/ai/fake.rs 의 Script 에 있다
curl -X PUT http://127.0.0.1:8300/test/ai/scripts -H 'content-type: application/json' \
  -d '[{"stage": "prd", "chunks": ["하나", "둘"], "interval_ms": 500, "hold": true, "failure": {"kind": "rate_limited"}}]'
curl -X POST http://127.0.0.1:8300/test/ai/scripts/release   # hold 로 멈춰 있는 답을 이어 가게 한다. 호출이 기록에 보인 뒤에 부른다
curl http://127.0.0.1:8300/test/ai/calls                     # 받은 호출의 기록. API 키는 없다
```

## 구독 연결의 CLI

구독 연결은 이 컴퓨터에 설치하고 직접 로그인한 공식 CLI 를 실행한다. 서버를 켠 환경의 `PATH` 에서 찾고, `.env` 의 변수로 경로를 따로 정할 수 있다. 경로를 바꾸면 서버를 다시 켠다. AI 설정 화면의 설치와 로그인 상태는 가짜 AI 로 켜도 진짜 CLI 를 본다. AI 에 요청은 보내지 않는다.

| AI | CLI | 경로를 정하는 변수 |
|---|---|---|
| Claude | `claude` | `QARA_CLAUDE_BIN` |
| OpenAI | `codex` | `QARA_CODEX_BIN` |
| Gemini | `agy` | `QARA_AGY_BIN` |

`agy` 는 보낸 글과 답을 `~/.gemini/antigravity-cli` 에 남긴다. qara 는 실행이 끝나면 자기가 만든 대화를 지운다. 보낸 글의 앞부분은 대화 목록에 제목으로, 읽을 수 없는 작은 파일 하나는 `implicit/` 에 남고, 답하는 도중에 서버를 끄거나, `agy` 가 대화 번호를 알려 주기 전에 멈추면 그 대화도 남는다.

테스트는 세 CLI 를 흉내 내는 `server/tests/cli/fake-cli.sh` 를 쓴다. 옆에 둔 파일로 답을 정하고, 받은 인자와 환경이 남는다. 진짜 CLI 로 하는 테스트는 구독의 사용량이 들어 따로 부를 때만 돈다. `scripts/check.sh` 의 결과에는 `ignored` 로 나온다.

```bash
cd server && cargo test --test api real_claude -- --ignored --nocapture   # claude
cd server && cargo test --test api real_codex -- --ignored --nocapture    # codex 와 agy
```

## DB 바꾸기

마이그레이션은 `server/migrations/<YYYYMMDDHHMMSS>_<영문 이름>.sql` 에 둔다. `scripts/dev-servers.sh start` 가 서버를 켤 때 적용한다. 따로 적용하려면:

```bash
cd server && cargo run -- migrate
```

## 작업 폴더(worktree)

worktree 에서는 `.env` 를 복사하지 않고 `scripts/setup.sh` 만 돌린다. 메일 계정은 적지 않으니 필요하면 원래 폴더의 `.env` 에서 옮긴다. 비밀 키는 그 폴더만의 것을 새로 만들어 적고, AI 는 가짜 AI 로 둔다. 비어 있는 포트 한 쌍(8310부터)과 그 폴더만의 개발 DB, 테스트 DB 를 정해 `.env` 에 적는다. 두 DB 에 표도 만들므로, 준비를 마친 뒤 화면을 빌드하면(`cd web && npm run build`) 화면 테스트를 바로 돌릴 수 있다. 다시 돌려도 `.env` 와 DB 의 데이터는 그대로다. 화면 주소는 `scripts/dev-servers.sh start` 가 알려 준다. PostgreSQL 컨테이너는 모든 폴더가 하나를 함께 쓴다. worktree 를 지우기 전에 `scripts/dev-servers.sh stop` 을 돌린다. worktree 를 지워도 그 DB 는 컨테이너에 남는다.

worktree 의 라이브러리(`server/target`, `web/node_modules`)는 설치하거나 빌드하지 않고, 이 컴퓨터에 한 벌 있는 원본을 복제해 온다. 복제한 것은 디스크 공간을 함께 쓰므로, worktree 마다 새로 드는 용량은 우리 코드를 빌드한 것뿐이다. 여러 worktree 의 용량을 `du` 로 더하면 함께 쓰는 것도 거듭 센다.

- 원본은 원래 폴더의 `.git/qara-libs/` 에 있다. 돌볼 필요가 없다: 없거나 `origin/main` 의 라이브러리, Rust 의 버전과 다르면 `scripts/setup.sh` 가 새로 만든다. 그때는 준비가 1분쯤 더 걸린다.
- 지워도 된다. 이미 준비한 worktree 는 그대로 쓸 수 있고, 다음 worktree 를 준비할 때 다시 만든다. 준비하는 중에는 지우지 않는다.
- 이슈에서 라이브러리를 바꿨으면 `scripts/setup.sh` 를 다시 돌린다. 그 worktree 만 자기 버전을 쓰고 원본은 그대로다.
- 원래 폴더는 원본을 쓰지 않고 설치하고 빌드한다. 원본과 다른 디스크나 복제를 할 수 없는 파일 시스템에 있는 worktree 도 그렇다. macOS 의 APFS 와, `cp --reflink` 가 되는 Linux 의 파일 시스템에서 복제한다.
- 준비를 고쳤으면 `scripts/tests/setup.test.sh` 를 돌린다. 가짜 명령으로 임시 폴더에서 돌아 원본을 건드리지 않는다.
