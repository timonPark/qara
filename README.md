# qara

앱 하나의 여섯 단계(문제인식, 문제정의, 프로토타입, PRD, TRD, 디자인)를 관리하는 로컬 웹앱이다. 무엇을 만드는지는 [docs/qara-PRD.md](docs/qara-PRD.md) 에 있다.

**이름의 뜻:** 히브리어 동사 קָרָא(카라), '부르다, 이름을 붙이다'. 창세기 2장 19~20절에서 아담이 동물의 이름을 부르는 장면에서 가져왔다.

## 필요한 것

켜져 있는 Docker, Node.js 24, [Rust](https://rustup.rs). macOS 와 Linux 에서 쓴다.

## 켜기

```bash
cp .env.example .env
scripts/setup.sh              # 처음 한 번: 패키지를 설치하고 DB 를 만든다
scripts/dev-servers.sh start  # DB, 서버, 화면을 켠다
```

브라우저로 http://127.0.0.1:8301 을 연다. "서버와 DB 가 연결됐어요"가 보이면 된다. 이 컴퓨터에서만 열린다.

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

## DB 바꾸기

마이그레이션은 `server/migrations/<YYYYMMDDHHMMSS>_<영문 이름>.sql` 에 둔다. `scripts/dev-servers.sh start` 가 서버를 켤 때 적용한다. 따로 적용하려면:

```bash
cd server && cargo run -- migrate
```

## 작업 폴더(worktree)

worktree 에서는 `.env` 를 복사하지 않고 `scripts/setup.sh` 만 돌린다. 비어 있는 포트 한 쌍(8310부터)과 그 폴더만의 개발 DB, 테스트 DB 를 정해 `.env` 에 적는다. 다시 돌려도 `.env` 는 그대로다. 화면 주소는 `scripts/dev-servers.sh start` 가 알려 준다. PostgreSQL 컨테이너는 모든 폴더가 하나를 함께 쓴다. worktree 를 지우기 전에 `scripts/dev-servers.sh stop` 을 돌린다. worktree 를 지워도 그 DB 는 컨테이너에 남는다.

## ERD

표 15개의 칸과 관계다. 칸의 뜻은 [docs/qara-data-model.md](docs/qara-data-model.md) 에 있다.

<details>
<summary>ERD 열기</summary>

<!-- ERD:시작 -->

```mermaid
erDiagram
  accounts ||--o{ sessions : "로그인"
  accounts ||--|| ai_settings : "계정마다 하나"
  accounts ||--o{ ai_connections : "AI 종류마다 하나"
  accounts ||--o{ instances : "가진다"
  instances ||--|{ stages : "여섯 개"
  stages ||--o{ versions : "버전"
  stages ||--o{ agreements : "합의"
  stages ||--o{ messages : "대화"
  messages ||--o{ agreements : "제안에서 나온 합의"
  instances ||--o{ trd_analyses : "분석"
  versions ||--o{ trd_analyses : "기준 PRD 버전"
  trd_analyses ||--|{ trd_options : "3개"
  instances ||--o{ design_imports : "가져온다"
  instances ||--o{ design_rounds : "회차"
  design_imports |o--o{ design_rounds : "쓴 디자인 시스템"
  design_rounds ||--|{ design_options : "3개"
  design_options ||--|{ design_screens : "화면"
  accounts {
    bigint id PK
    varchar(254) email
    varchar(255) password_hash
    varchar(255) recovery_code_hash
    timestamptz created_at
  }
  sessions {
    bigint id PK
    bigint account_id FK
    char(64) token_hash
    timestamptz expires_at
    timestamptz created_at
  }
  ai_settings {
    bigint account_id PK, FK
    varchar(16) provider
    varchar(16) level_prototype
    varchar(16) level_prd
    varchar(16) level_trd
    varchar(16) level_design
  }
  ai_connections {
    bigint id PK
    bigint account_id FK
    varchar(16) provider
    varchar(16) method
    varchar(512) api_key
    varchar(100) model
    varchar(255) base_url
    timestamptz updated_at
  }
  instances {
    bigint id PK
    bigint account_id FK
    varchar(100) name
    timestamptz created_at
  }
  stages {
    bigint id PK
    bigint instance_id FK
    varchar(16) kind
    timestamptz confirmed_at
    boolean needs_recheck
    varchar(40) recheck_reason
    timestamptz skipped_at
  }
  versions {
    bigint id PK
    bigint stage_id FK
    integer number
    text body
    text feedback
    timestamptz created_at
  }
  agreements {
    bigint id PK
    bigint stage_id FK
    varchar(500) body
    varchar(16) state
    bigint message_id FK
    smallint proposal_no
    timestamptz created_at
    timestamptz updated_at
  }
  messages {
    bigint id PK
    bigint stage_id FK
    varchar(8) speaker
    text body
    timestamptz created_at
  }
  trd_analyses {
    bigint id PK
    bigint instance_id FK
    bigint prd_version_id FK
    varchar(8) target
    varchar(16) builder
    varchar(16) scale
    varchar(16) priority
    varchar(200) required_tech
    jsonb weights
    smallint recommended_position
    varchar(1000) reason
    smallint confirmed_position
    timestamptz created_at
  }
  trd_options {
    bigint id PK
    bigint analysis_id FK
    smallint position
    varchar(40) name
    jsonb composition
    jsonb scores
    numeric total
    varchar(1000) missing
    text body
    timestamptz updated_at
  }
  design_imports {
    bigint id PK
    bigint instance_id FK
    varchar(100) name
    jsonb role_colors
    varchar(100) font
    smallint radius
    timestamptz created_at
  }
  design_rounds {
    bigint id PK
    bigint instance_id FK
    integer number
    bigint import_id FK
    smallint picked_position
    timestamptz created_at
  }
  design_options {
    bigint id PK
    bigint round_id FK
    smallint position
    varchar(40) name
    varchar(200) mood
    jsonb theme
    jsonb component_values
    timestamptz updated_at
  }
  design_screens {
    bigint id PK
    bigint option_id FK
    smallint position
    varchar(40) name
    integer width
    text body
  }
```

<!-- ERD:끝 -->

</details>

## 이슈 순서

에픽마다 하위 이슈를 어떤 순서로 하는지 보여 준다. 화살표는 먼저 할 이슈에서 그다음 이슈로 간다. 이슈가 열렸는지 닫혔는지는 그림을 만든 때의 상태다. 그림의 "지금 시작할 수 있음"은 에픽 안에서만 본 것이고, 앞 에픽의 마일스톤을 닫은 뒤에 다음 에픽을 시작한다.

<!-- 이슈 순서:시작 -->

<details>
<summary>#1 뼈대와 계정</summary>

![#1 뼈대와 계정의 하위 이슈 순서](docs/issue-order/epic-1.svg)

[HTML 로 보기](docs/issue-order/epic-1.html) (내려받아 브라우저로 연다)

</details>

<details>
<summary>#2 AI 연결</summary>

![#2 AI 연결의 하위 이슈 순서](docs/issue-order/epic-2.svg)

[HTML 로 보기](docs/issue-order/epic-2.html) (내려받아 브라우저로 연다)

</details>

<details>
<summary>#3 인스턴스와 대화 단계</summary>

![#3 인스턴스와 대화 단계의 하위 이슈 순서](docs/issue-order/epic-3.svg)

[HTML 로 보기](docs/issue-order/epic-3.html) (내려받아 브라우저로 연다)

</details>

<details>
<summary>#4 프로토타입과 PRD 단계</summary>

![#4 프로토타입과 PRD 단계의 하위 이슈 순서](docs/issue-order/epic-4.svg)

[HTML 로 보기](docs/issue-order/epic-4.html) (내려받아 브라우저로 연다)

</details>

<details>
<summary>#5 TRD 단계</summary>

![#5 TRD 단계의 하위 이슈 순서](docs/issue-order/epic-5.svg)

[HTML 로 보기](docs/issue-order/epic-5.html) (내려받아 브라우저로 연다)

</details>

<details>
<summary>#6 디자인 단계</summary>

![#6 디자인 단계의 하위 이슈 순서](docs/issue-order/epic-6.svg)

[HTML 로 보기](docs/issue-order/epic-6.html) (내려받아 브라우저로 연다)

</details>

<!-- 이슈 순서:끝 -->

ERD 와 이슈 순서는 `scripts/readme-diagrams.mjs` 로 다시 만든다.
