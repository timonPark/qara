# qara

앱 하나의 여섯 단계(문제인식, 문제정의, 프로토타입, PRD, TRD, 디자인)를 인스턴스 하나로 묶어 관리하는 로컬 웹앱이다. 무엇을 만드는지는 [docs/qara-PRD.md](docs/qara-PRD.md) 에 있다.

## 문서의 역할

문서마다 맡은 것이 다르다. 문구가 서로 다르다는 것만으로 어긋났다고 보지 않는다.

- `README.md`: 처음 보는 사람을 위한 소개다.
  - 소개, 이름의 뜻, 프로젝트 진행상황, 기술, ERD, 이슈 순서만 둔다. 사용자가 새 절을 넣어 달라고 하면 넣고, 이 목록도 고친다.
  - 기술, ERD, 이슈 순서처럼 긴 절은 `<details>` 로 접는다.
  - 문장은 "~습니다"로 쓴다. 다른 문서의 말투("~다")를 따르지 않는다.
  - 필요한 것, 켜기, 검사, DB 바꾸기, 작업 폴더의 설명은 README 가 아니라 `docs/development.md` 에 둔다.
- `docs/qara-PRD.md`: 무엇을 만드는지의 기준이다.
- `docs/qara-TRD.md`: 쓸 기술만 정한다. 설계는 여기에 없다.
- `docs/qara-data-model.md`: 데이터 설계의 기준이다. 표와 칸은 이 문서를 따른다.
- `GLOSSARY.md`: 용어의 기준이다.
- `docs/qara-design-system.md`, `docs/tokens.css`: 색, 글자, 부품의 모양의 기준이다. 여백과 크기도 여기에 값이 있으면 그 값을 쓴다.
- `docs/qara-prototype.html`: 화면의 배치(무엇이 어디에 놓이는가)의 기준이다. 디자인 시스템에 없는 여백과 크기도 따른다. 문구와 흐름은 참고한다. PRD 와 이슈가 위다: 여기에만 있는 기능은 만들지 않는다.
- 설계는 문서로 미리 써 두지 않는다. 이슈 등록과 이슈 처리에서 정하고, 에픽, 결정 기록, 용어집에 남긴다.

## 하네스 규칙

이슈 처리, 이슈 등록, 구조 점검의 규칙은 스니펫을 그대로 따른다.

@CLAUDE-snippet.md

### 이슈 워크플로우 설정

워크플로우 문서는 프로젝트마다 다른 값을 이 표에서 읽는다. 가져온 스니펫의 같은 표는 자리표시다.

| 항목 | 값 |
|---|---|
| 기본 브랜치 | `main` |
| 먼저 읽을 문서 | `docs/qara-PRD.md`, `docs/qara-TRD.md`, `docs/qara-data-model.md`, `docs/qara-design-system.md`, `docs/tokens.css`. 화면이 있는 이슈면 `docs/qara-prototype.html` 의 같은 화면도 |
| 용어집 | `GLOSSARY.md` |
| 결정 기록 | `docs/adr/` |
| 확인하지 못한 사실 | `docs/qara-PRD.md` 의 "8. 확인이 필요한 것" |
| worktree 준비 | `scripts/setup.sh` (비어 있는 포트와 자기 DB 를 정해 `.env` 에 적는다) |
| 실행과 검사 | `scripts/check.sh` |
| 확인용 서버 | `scripts/dev-servers.sh start` / `scripts/dev-servers.sh stop` (주소는 켤 때 나온다). worktree 는 가짜 AI 로 켜진다. 시연이나 확인에서 진짜 AI 로 켜려면 `.env` 의 `QARA_AI=fake` 줄을 빼고 `stop` 뒤 `start` 한다 (켜 둔 채 `start` 만 하면 그대로다). 가짜로 되돌릴 때는 줄을 넣고 똑같이 한다 |
| 코드 규칙 | 이 문서의 "코드 규칙" 절 |
| 사용자만 정하는 것 | PRD 의 요구사항을 넓히거나 좁히는 것, TRD 의 확정된 구성을 바꾸는 것, 화면의 흐름과 문구, 요금이 드는 것 |
| 가장 위험한 실패 | 데이터나 API 키가 내 컴퓨터 밖으로 나가는 것, CLI 의 로그인 정보를 저장하는 것, 다른 계정의 인스턴스가 보이는 것, 합의나 확정한 내용이 사라지는 것 |
| 되돌릴 수 없는 동작 | 요금이 따로 드는 API 로 실제 AI 를 호출하는 것. 구독 CLI(`claude`, `codex`, `agy`)로 호출하는 것은 여기에 들지 않는다: 시연이든 확인이든 여쭙지 않고 바로 한다 (사용자, 2026-12-28). 로그인이 풀렸거나 한도에 걸려 못 하면, 가짜 AI 로 바꿔 확인한 것으로 치지 않고 이유를 알린 뒤 어떻게 할지 여쭌다 |
| 구조 점검 범위 | `server/src/`, `server/tests/`, `server/migrations/`, `web/app/`, `web/e2e/`, `scripts/` (제외: `server/target/`, `web/.next/`, `web/node_modules/`). 모듈의 경계는 `docs/qara-TRD.md` 의 "시스템 구조" |
| GitHub 프로젝트 | https://github.com/users/timonPark/projects/16 |
| 마일스톤 | M1 뼈대와 계정, M2 AI 연결, M3 인스턴스와 대화 단계, M4 프로토타입과 PRD 단계, M5 TRD 단계, M6 디자인 단계 |
| 관문 | M2 는 M1 을 닫은 뒤, M3 은 M2 를 닫은 뒤, M4 는 M3 을 닫은 뒤, M5 는 M4 를 닫은 뒤, M6 은 M5 를 닫은 뒤 |
| 코드 리뷰 도구 | Claude Code 서브에이전트 |
| 그림 도구 | 없음 |

## 뒷정리

테스트, 확인, 시연을 하면서 내가 열거나 만든 것은 내가 정리한다. 사용자가 말하기 전에 하고, 정리할지 여쭙지 않는다.

- 대상: 터미널 창, 브라우저, 서버, 테스트 계정과 데이터, 이슈의 로컬 DB(`.env` 의 `DATABASE_URL` 과 `TEST_DATABASE_URL`), 임시 파일.
- 창, 브라우저, 서버는 다 쓰면 바로 닫는다. 시연의 마지막 창은 사용자가 답하면 닫는다.
- 이슈의 로컬 DB 둘은 worktree 를 지울 때 함께 지운다. DB 이름은 worktree 를 지우기 전에 `.env` 에서 적어 둔다. 원래 폴더의 DB 는 지우지 않는다.
- "끝났다"고 말하기 전에 남은 것이 없는지 확인한다. 작업 중인 다른 세션의 것과 사용자가 만든 계정, 데이터는 지우지 않는다.

## 코드 규칙

- 코드를 쓰거나 리뷰하기 전에 `docs/coding-rules.md` 를 읽고 그대로 따른다. TDD, 함수 20줄 이하, 타입 명시 같은 아홉 가지 원칙이 있다.
- 기술은 `docs/qara-TRD.md` 의 "확정된 구성"을 따른다.
- 화면은 `docs/qara-design-system.md` 와 `docs/tokens.css` 를, 배치는 `docs/qara-prototype.html` 을 따른다. 디자인 시스템에 없는 색과 글자 크기를 새로 만들지 않는다.
