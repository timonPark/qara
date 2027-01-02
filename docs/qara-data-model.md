# qara 데이터 설계

- 버전: 1.1 (2026-12-23 초기화 코드 표를 더하고 복구 코드 칸을 없앴다)
- 확인: 2026-12-22 (사용자)
- 기준: `docs/qara-PRD.md` 1.2

표 16개, 필드 108개다. 자료형은 PostgreSQL 기준이다. 용어는 `GLOSSARY.md` 를 따른다.

## 1. 정한 것

- 단계를 표로 따로 둔다. 대화, 합의, 버전이 모두 단계에 붙기 때문이다.
- 프로토타입과 PRD 의 버전을 한 표(`versions`)에 둔다. 칸과 규칙(피드백마다 새 판)이 같다.
- AI 설정은 계정마다 따로 둔다. AI 연결은 AI 종류마다 한 줄이라, AI 를 바꿨다가 돌아와도 넣어 둔 값이 남는다.
- 버린 합의는 지우지 않고 `agreements.state` 로 구분해 남긴다.
- 합의마다 그것이 나온 AI 의 말과 제안 번호를 둔다. 합의한 문장을 고쳐도 원래 제안이 합의된 것으로 남는다.
- TRD 추천 후보(PRD 5장)와 기본 점수, 컴포넌트 38종의 정의는 DB 가 아니라 코드에 둔다. 사용자가 만든 데이터가 아니라 제품에 딸린 내용이다.
- 확정한 디자인의 결과물(안내서, 컴포넌트, 규칙)은 저장하지 않고 내려받을 때 만든다.
- 진행 중인 AI 작업의 상태는 저장하지 않는다. 도중에 끄면 그 작업만 다시 시작하고, 그 전까지의 결과는 남는다.

## 2. 관계

```mermaid
erDiagram
  accounts ||--o{ sessions : "로그인"
  accounts ||--o| password_reset_codes : "초기화 코드"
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
```

## 3. 표

### 계정

#### accounts (계정)

이메일로 가입해 로그인하는 사용자 하나. PRD ACC-1~4.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | 계정 번호. 자동으로 매긴다 |
| `email` | `varchar(254)` | 최대 254자 | - | 불가 | 로그인 아이디로 쓰는 이메일. 소문자로 바꿔 저장한다. 중복 없음 |
| `password_hash` | `varchar(255)` | 최대 255자 | - | 불가 | 비밀번호의 해시. 비밀번호 원문은 저장하지 않는다 |
| `created_at` | `timestamptz` | 8바이트 | - | 불가 | 가입한 시각 |

#### sessions (로그인 상태)

로그인할 때마다 한 줄 생긴다. 로그아웃하면 지운다. PRD ACC-1.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | 로그인 상태 번호. 자동으로 매긴다 |
| `account_id` | `bigint` | 8바이트 | - | 불가 | 로그인한 계정. → accounts.id |
| `token_hash` | `char(64)` | 64자 고정 | - | 불가 | 브라우저 쿠키에 넣어 둔 토큰의 해시. 중복 없음 |
| `expires_at` | `timestamptz` | 8바이트 | - | 불가 | 이 시각이 지나면 다시 로그인해야 한다 |
| `created_at` | `timestamptz` | 8바이트 | - | 불가 | 로그인한 시각 |

#### password_reset_codes (초기화 코드)

메일로 보낸 초기화 코드. 계정마다 많아야 한 줄이다. 다시 보내면 새 코드로 바뀌고, 쓰면 지운다. PRD ACC-3, ACC-4.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `account_id` | `bigint` | 8바이트 | PK | 불가 | 코드를 받은 계정. → accounts.id |
| `code_hash` | `varchar(255)` | 최대 255자 | - | 불가 | 코드의 해시. 코드 원문은 저장하지 않는다 |
| `failed_attempts` | `smallint` | 2바이트 | - | 불가 | 틀린 횟수. 5번이 되면 새 코드를 받아야 한다 |
| `expires_at` | `timestamptz` | 8바이트 | - | 불가 | 이 시각이 지나면 쓸 수 없다. 보낸 지 10분 뒤 |
| `created_at` | `timestamptz` | 8바이트 | - | 불가 | 보낸 시각 |

### AI

#### ai_settings (AI 설정)

계정마다 한 줄. 고른 AI 와 단계별 답변 수준. PRD AI-1, AI-5.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `account_id` | `bigint` | 8바이트 | PK | 불가 | 설정의 주인 계정. → accounts.id |
| `provider` | `varchar(16)` | 최대 16자 | - | 불가 | 지금 고른 AI: claude, openai, gemini, local. 처음 값은 claude |
| `level_prototype` | `varchar(16)` | 최대 16자 | - | 불가 | 프로토타입 단계의 답변 수준: default(기본), deep(깊게). 처음 값은 default |
| `level_prd` | `varchar(16)` | 최대 16자 | - | 불가 | PRD 단계의 답변 수준: default(기본), deep(깊게). 처음 값은 default |
| `level_trd` | `varchar(16)` | 최대 16자 | - | 불가 | TRD 단계의 답변 수준: default(기본), deep(깊게). 처음 값은 deep |
| `level_design` | `varchar(16)` | 최대 16자 | - | 불가 | 디자인 단계의 답변 수준: default(기본), deep(깊게). 처음 값은 default |

#### ai_connections (AI 연결)

계정과 AI 종류마다 한 줄. AI 를 바꿨다가 돌아와도 넣어 둔 값이 남는다. PRD AI-2~4, AI-6.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | AI 연결 번호. 자동으로 매긴다 |
| `account_id` | `bigint` | 8바이트 | - | 불가 | 연결의 주인 계정. → accounts.id. provider 와 묶어 중복 없음 |
| `provider` | `varchar(16)` | 최대 16자 | - | 불가 | AI 종류: claude, openai, gemini, local |
| `method` | `varchar(16)` | 최대 16자 | - | 불가 | 연결 방식: subscription(구독, 공식 CLI 실행), api(API 키), local(로컬 모델) |
| `api_key` | `varchar(512)` | 최대 512자 | - | 허용 | API 방식일 때의 키. 암호화해서 저장한다. 넣은 적이 없거나 지웠으면 비어 있다. 연결 방식을 바꿔도 지워지지 않는다 |
| `model` | `varchar(100)` | 최대 100자 | - | 허용 | 쓸 모델 이름. 연결 방식이 API 와 로컬일 때만 쓴다(구독은 CLI 의 기본 모델). 비어 있으면 기본 모델 |
| `base_url` | `varchar(255)` | 최대 255자 | - | 허용 | 로컬 모델의 서버 주소. 로컬일 때만 쓴다 |
| `updated_at` | `timestamptz` | 8바이트 | - | 불가 | 마지막으로 바꾼 시각 |

### 인스턴스와 단계

#### instances (인스턴스)

앱 하나의 여섯 단계를 묶은 것. 계정에 속한다. PRD INS-1, INS-2, ACC-6.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | 인스턴스 번호. 자동으로 매긴다 |
| `account_id` | `bigint` | 8바이트 | - | 불가 | 주인 계정. 다른 계정에는 보이지 않는다. → accounts.id |
| `name` | `varchar(100)` | 최대 100자 | - | 불가 | 인스턴스 이름 (만들려는 앱의 이름) |
| `created_at` | `timestamptz` | 8바이트 | - | 불가 | 만든 시각 |

#### stages (단계)

인스턴스를 만들 때 여섯 줄이 함께 생긴다. PRD INS-4, INS-5, DES-1.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | 단계 번호. 자동으로 매긴다 |
| `instance_id` | `bigint` | 8바이트 | - | 불가 | 이 단계가 속한 인스턴스. → instances.id. kind 와 묶어 중복 없음 |
| `kind` | `varchar(16)` | 최대 16자 | - | 불가 | 단계 종류: problem(문제인식), definition(문제정의), prototype(프로토타입), prd(PRD), trd(TRD), design(디자인) |
| `confirmed_at` | `timestamptz` | 8바이트 | - | 허용 | 확정한 시각. 비어 있으면 아직 확정하지 않은 것 |
| `needs_recheck` | `boolean` | 1바이트 | - | 불가 | 다시 확인 표시. 확정한 앞 단계가 바뀌면 참이 된다. 처음 값은 거짓 |
| `recheck_reason` | `varchar(40)` | 최대 40자 | - | 허용 | 다시 확인을 일으킨 앞 단계와 바뀐 것. 예: definition:agreement(문제정의의 합의가 바뀜), prd:version(PRD 의 새 버전). 다시 확인 표시가 없으면 비어 있다 |
| `skipped_at` | `timestamptz` | 8바이트 | - | 허용 | 건너뛴 시각. 디자인 단계만 쓴다 |

#### versions (버전)

프로토타입 단계와 PRD 단계에서 피드백을 반영할 때마다 한 줄 생긴다. PRD PRO-1~3, PRD-1~3.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | 버전의 고유 번호. 자동으로 매긴다 |
| `stage_id` | `bigint` | 8바이트 | - | 불가 | 프로토타입 단계 또는 PRD 단계. → stages.id. number 와 묶어 중복 없음 |
| `number` | `integer` | 4바이트 | - | 불가 | 버전 번호. 단계 안에서 1부터 센다 |
| `body` | `text` | 제한 없음 (HTML 은 수백 KB 까지 예상) | - | 불가 | 프로토타입이면 HTML 전체, PRD 면 마크다운 전체 |
| `feedback` | `text` | 제한 없음 | - | 허용 | 이 버전을 만들게 한 피드백. 피드백 없이 만든 버전(첫 버전, 다시 만든 버전)이면 비어 있다 |
| `created_at` | `timestamptz` | 8바이트 | - | 불가 | 만든 시각 |

#### agreements (합의)

한 단계에서 AI 가 정리하고 사람이 확인해 기록한 문장. 버린 것도 지우지 않는다. PRD INS-3.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | 합의 번호. 자동으로 매긴다 |
| `stage_id` | `bigint` | 8바이트 | - | 불가 | 합의한 단계. → stages.id |
| `body` | `varchar(500)` | 최대 500자 | - | 불가 | 합의한 문장 하나 |
| `state` | `varchar(16)` | 최대 16자 | - | 불가 | 상태: agreed(합의), discarded(버림) |
| `message_id` | `bigint` | 8바이트 | - | 불가 | 이 합의가 나온 AI 의 말. → messages.id. 문장을 고쳐도 바뀌지 않는다 |
| `proposal_no` | `smallint` | 2바이트 | - | 불가 | 그 말 안에서 몇 번째 제안인지(1부터) |
| `created_at` | `timestamptz` | 8바이트 | - | 불가 | 합의로 기록한 시각 |
| `updated_at` | `timestamptz` | 8바이트 | - | 불가 | 문장을 고치거나, 버리거나, 되살린 마지막 시각 |

#### messages (대화)

단계마다 사람과 AI 가 주고받은 말. PRD INS-3, PRO-3, TRD-10.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | 대화 번호. 자동으로 매긴다 |
| `stage_id` | `bigint` | 8바이트 | - | 불가 | 대화한 단계. → stages.id |
| `speaker` | `varchar(8)` | 최대 8자 | - | 불가 | 말한 쪽: person(사람), ai(AI) |
| `body` | `text` | 제한 없음 | - | 불가 | 말한 내용 |
| `created_at` | `timestamptz` | 8바이트 | - | 불가 | 말한 시각. 이 순서로 보여 준다 |

### TRD

#### trd_analyses (TRD 분석)

'PRD 분석 시작'을 누를 때마다 한 줄 생긴다. 가장 최근 줄이 지금의 분석이다. PRD TRD-2, 7, 8, 11.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | 분석 번호. 자동으로 매긴다 |
| `instance_id` | `bigint` | 8바이트 | - | 불가 | 분석한 인스턴스. → instances.id |
| `prd_version_id` | `bigint` | 8바이트 | - | 불가 | 분석의 기준이 된 PRD 버전. → versions.id |
| `target` | `varchar(8)` | 최대 8자 | - | 허용 | 무엇을 만드는지: web, mobile, both. 답하지 않았으면 비어 있다 |
| `builder` | `varchar(16)` | 최대 16자 | - | 허용 | 누가 만드는지: solo, team. 답하지 않았으면 비어 있다 |
| `scale` | `varchar(16)` | 최대 16자 | - | 허용 | 얼마나 많이 쓰는지: small, medium, large. 답하지 않았으면 비어 있다 |
| `priority` | `varchar(16)` | 최대 16자 | - | 허용 | 가장 중요한 기준. 세 배로 계산한다. 답하지 않았으면 비어 있다 |
| `required_tech` | `varchar(200)` | 최대 200자 | - | 허용 | 꼭 써야 하거나 익숙한 기술. 적은 그대로 둔다 |
| `weights` | `jsonb` | 1KB 이하 예상 | - | 불가 | 기준별 무게. 계산에 쓴 값 |
| `recommended_position` | `smallint` | 2바이트 | - | 허용 | 추천한 안의 순서(1~3). 추천할 안이 없으면 비어 있다 |
| `reason` | `varchar(1000)` | 최대 1000자 | - | 허용 | 추천한 이유 |
| `confirmed_position` | `smallint` | 2바이트 | - | 허용 | 확정한 안의 순서(1~3). 비어 있으면 아직 확정하지 않은 것 |
| `created_at` | `timestamptz` | 8바이트 | - | 불가 | 분석한 시각 |

#### trd_options (TRD 안)

분석마다 세 줄. PRD TRD-4~6, 9, 10.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | TRD 안 번호. 자동으로 매긴다 |
| `analysis_id` | `bigint` | 8바이트 | - | 불가 | 이 안이 속한 분석. → trd_analyses.id. position 과 묶어 중복 없음 |
| `position` | `smallint` | 2바이트 | - | 불가 | 안의 순서(1~3) |
| `name` | `varchar(40)` | 최대 40자 | - | 불가 | 안의 이름 |
| `composition` | `jsonb` | 2KB 이하 예상 | - | 불가 | 구성: 화면, 모바일, 서버, 기본 저장소, 추가 저장소와 더한 이유 |
| `scores` | `jsonb` | 1KB 이하 예상 | - | 불가 | 여섯 기준의 점수(1~5). 요구사항 충족을 매기지 못했으면 그 기준만 비어 있다 |
| `total` | `numeric(3,1)` | 0.0 ~ 99.9 | - | 불가 | 무게를 반영한 합산 점수 |
| `missing` | `varchar(1000)` | 최대 1000자 | - | 허용 | 만들기 어려운 요구사항. 없으면 비어 있다 |
| `body` | `text` | 제한 없음 (수십 KB 예상) | - | 불가 | TRD 본문(마크다운). 대화로 고치면 이 값이 바뀐다 |
| `updated_at` | `timestamptz` | 8바이트 | - | 불가 | 본문을 마지막으로 고친 시각 |

### 디자인

#### design_imports (가져온 디자인 시스템)

사용자가 확인을 마친 기존 디자인 시스템의 값. PRD DES-8.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | 가져온 디자인 시스템 번호. 자동으로 매긴다 |
| `instance_id` | `bigint` | 8바이트 | - | 불가 | 가져온 인스턴스. → instances.id |
| `name` | `varchar(100)` | 최대 100자 | - | 불가 | 디자인 시스템의 이름 |
| `role_colors` | `jsonb` | 2KB 이하 예상 | - | 불가 | 사용자가 확인한 역할별 색 (대표 색, 바탕, 글자 등) |
| `font` | `varchar(100)` | 최대 100자 | - | 허용 | 읽은 글꼴 이름. 찾지 못했으면 비어 있다 |
| `radius` | `smallint` | 2바이트 | - | 불가 | 모서리 값(px) |
| `created_at` | `timestamptz` | 8바이트 | - | 불가 | 가져온 시각 |

#### design_rounds (디자인 회차)

3종을 그릴 때마다 한 줄 생긴다. 가장 최근 줄이 지금의 회차다. PRD DES-2, DES-3.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | 회차의 고유 번호. 자동으로 매긴다 |
| `instance_id` | `bigint` | 8바이트 | - | 불가 | 그린 인스턴스. → instances.id. number 와 묶어 중복 없음 |
| `number` | `integer` | 4바이트 | - | 불가 | 회차 번호. 다시 그릴 때마다 1씩 늘어난다 |
| `import_id` | `bigint` | 8바이트 | - | 허용 | 이 회차가 쓴 가져온 디자인 시스템. → design_imports.id. 쓰지 않았으면 비어 있다 |
| `picked_position` | `smallint` | 2바이트 | - | 허용 | 고른 안의 순서(1~3). 디자인 단계를 확정하면 이 안이 확정된 디자인이다 |
| `created_at` | `timestamptz` | 8바이트 | - | 불가 | 그린 시각 |

#### design_options (디자인 안)

회차마다 세 줄. PRD DES-2, 4, 6, 7.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | 디자인 안 번호. 자동으로 매긴다 |
| `round_id` | `bigint` | 8바이트 | - | 불가 | 이 안이 속한 회차. → design_rounds.id. position 과 묶어 중복 없음 |
| `position` | `smallint` | 2바이트 | - | 불가 | 안의 순서(1~3) |
| `name` | `varchar(40)` | 최대 40자 | - | 불가 | 안의 이름 |
| `mood` | `varchar(200)` | 최대 200자 | - | 불가 | 느낌을 적은 한 줄 |
| `theme` | `jsonb` | 2KB 이하 예상 | - | 불가 | 색, 글꼴, 모서리 값 |
| `component_values` | `jsonb` | 10KB 이하 예상 | - | 불가 | 컴포넌트별로 바꾼 값. 바꾼 것이 없으면 빈 값 |
| `updated_at` | `timestamptz` | 8바이트 | - | 불가 | 마지막으로 고친 시각 |

#### design_screens (디자인 화면)

안마다 그린 화면들. PRD DES-2, DES-5.

| 필드 | 자료형 | 크기 | PK | NULL | 설명 |
|---|---|---|---|---|---|
| `id` | `bigint` | 8바이트 | PK | 불가 | 디자인 화면 번호. 자동으로 매긴다 |
| `option_id` | `bigint` | 8바이트 | - | 불가 | 이 화면이 속한 안. → design_options.id. position 과 묶어 중복 없음 |
| `position` | `smallint` | 2바이트 | - | 불가 | 화면의 순서 |
| `name` | `varchar(40)` | 최대 40자 | - | 불가 | 화면 이름 |
| `width` | `integer` | 4바이트 | - | 불가 | 기준 너비(px) |
| `body` | `text` | 제한 없음 (화면마다 수십 KB 예상) | - | 불가 | 화면의 HTML. 말로 고치거나 편집기에서 고치면 바뀐다 |
