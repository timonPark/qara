# qara PRD

- 버전: 1.3 (검토 중)
- 작성일: 2026-12-22
- 1.2에서 바뀐 것: 터미널 명령으로 하는 비밀번호 초기화(ACC-5)를 뺐다. 번호는 다시 쓰지 않는다 (2026-12-23)
- 1.1에서 바뀐 것: 복구 코드를 없애고, 메일로 받은 초기화 코드로 비밀번호를 초기화한다 (2026-12-23)
- 1.0에서 바뀐 것: 모바일 앱 포함, TRD 추천 기준, 6단계 디자인

**이름의 뜻:** 히브리어 동사 קָרָא(카라), '부르다, 이름을 붙이다'. 창세기 2장 19~20절에서 아담이 동물의 이름을 부르는 장면에서 가져왔다.

**제품 원칙:** AI는 제안하고, 사람이 정한다.

## 1. 배경과 문제

- 애플리케이션을 만들려면 누구나 개발 전에 문제인식, 문제정의, 프로토타입, PRD, TRD, 디자인을 거친다.
- 이 과정은 주로 AI와 대화하며 정리되지만, 내용과 합의가 여러 대화와 문서에 흩어진다.
- 그래서 무엇을 왜 정했는지 찾기 어렵고, 앞에서 정한 내용이 바뀌어도 뒤 문서에 반영되지 않는다.

## 2. 대상과 목표

- **대상:** 애플리케이션을 만드는 모든 사람
- **목표:** 앱 하나(웹, 모바일 또는 둘 다)의 1~6단계를 인스턴스 하나로 묶어 관리한다.

## 3. 사용 환경

- 내 컴퓨터에서 실행하고 브라우저로 쓰는 로컬 웹앱이다.
- 데이터와 API 키는 내 컴퓨터에만 보관한다.
- 비밀번호 초기화 코드는 `.env` 에 넣은 메일 계정으로 보낸다. 받을 이메일 주소와 코드가 그 메일 회사로 전송된다.
- AI에 보내는 대화와 문서 내용은 선택한 AI 회사로 전송된다. 로컬 모델을 쓰면 설정한 서버로만 전송된다.

## 4. 기능 요구사항

### 4.1 계정

- **ACC-1** 이메일을 아이디로 써서 회원가입하고 로그인한다.
- **ACC-2** 가입하면 바로 로그인된다.
- **ACC-3** 비밀번호를 잊으면 이메일로 초기화 코드를 받아, 코드를 넣고 새 비밀번호를 정한다. 바꾸면 바로 로그인되고, 다른 브라우저는 모두 로그아웃된다.
- **ACC-4** 초기화 코드는 숫자 6자리이고, 10분 동안 한 번만 쓸 수 있다. 5번 틀리면 새로 받아야 한다. 못 받았으면 다시 보낸다. 가입하지 않은 이메일이어도 화면은 똑같다.
- **ACC-6** 인스턴스는 계정별로 분리한다.

### 4.2 인스턴스

- **INS-1** 인스턴스 하나는 앱 하나(웹, 모바일 또는 둘 다)이며, 여섯 단계를 모두 담는다.
- **INS-2** 목록에서 이름과 진행 단계를 확인하고 새로 만든다.
- **INS-3** AI가 대화에서 합의 내용을 정리하고, 사람이 확인하면 기록한다.
- **INS-4** 앞 단계를 확정해야 다음 단계를 확정할 수 있다.
- **INS-5** 확정한 앞 단계가 바뀌면 뒤 단계에 '다시 확인'을 표시한다.

### 4.3 단계별 동작

| 단계 | 동작 | 결과물 |
|---|---|---|
| 1. 문제인식 | AI와 대화하며 불편한 점을 정리한다 | 합의 내용 |
| 2. 문제정의 | AI와 대화하며 대상과 해결 기준을 정리한다 | 합의 내용 |
| 3. 프로토타입 | 문제정의로 HTML을 만들고, 브라우저에서 확인한 뒤 대화로 피드백한다 | 버전별 HTML |
| 4. PRD | 앞 단계 내용으로 전체를 출력하고, 피드백에 맞춰 고친다 | PRD(.md) |
| 5. TRD | 확정된 PRD와 몇 가지 조건으로 3종을 추천하고, 하나를 확정한다 | TRD(.md) |
| 6. 디자인 | 실제 화면을 3종으로 그려 보여 주고, 고르고 다듬어 확정한다 | 안내서(.html), 컴포넌트(.html), 규칙(.md) |

**프로토타입**

- **PRO-1** 문제정의에서 합의한 내용으로 HTML을 만든다.
- **PRO-2** 만들어진 HTML을 브라우저에서 연다.
- **PRO-3** 대화창에 피드백을 주면 반영한 새 버전을 만든다. 이전 버전도 볼 수 있다.

**PRD**

- **PRD-1** 프로토타입까지 정한 내용으로 PRD 전체를 화면에 출력하고 검토를 요청한다.
- **PRD-2** 피드백을 주면 PRD 전체를 고쳐서 다시 출력한다.
- **PRD-3** 확정하면 프로토타입(.html)과 PRD(.md)를 내려받는 버튼을 보여 준다.

**TRD**

- **TRD-1** PRD를 확정해야 'PRD 분석 시작' 버튼이 켜진다.
- **TRD-2** 분석 전에 다섯 가지를 묻는다. 모르면 그대로 넘어갈 수 있다.
  - 무엇을 만드는지(웹, 모바일 앱, 둘 다)
  - 누가 만드는지
  - 얼마나 많이 쓰는지
  - 무엇이 가장 중요한지
  - 꼭 써야 하거나 익숙한 기술
- **TRD-3** 버튼을 누르면 분석이 끝날 때까지 프로그래스바를 보여 준다.
- **TRD-4** 분석이 끝나면 구성이 서로 다른 TRD 3종과 점수표를 보여 준다. 기술은 5장의 후보에서 고른다.
- **TRD-5** 사용자가 적은 기술은 후보에 없어도 3종 모두에 반드시 쓴다.
- **TRD-6** 점수표는 여섯 가지 기준을 5점 만점으로 비교한다: 요구사항 충족, 만드는 속도, 익숙함, 관리 부담, 확장성, 보안과 비용.
- **TRD-7** 요구사항 충족은 AI가 PRD를 읽고 매기고, 나머지는 정해진 표로 계산한다. 사용자가 가장 중요하다고 고른 기준은 세 배로 계산한다.
- **TRD-8** 합산 점수가 가장 높은 안을 이유와 함께 추천한다. 요구사항 충족이 3점 미만인 안은 추천하지 않는다.
- **TRD-9** 하나씩 누르면 해당 스펙 전체를 화면에 보여 준다.
- **TRD-10** 대화로 스펙을 고치거나, 조건을 바꿔 다시 분석할 수 있다.
- **TRD-11** 하나를 선택해 확정하면 TRD(.md)를 내려받을 수 있다.
- **TRD-12** TRD는 로컬 개발까지만 다룬다. 실행 방법은 문서 끝에 짧게 적는다.

**디자인**

- **DES-1** TRD를 확정하면 시작할 수 있다. 원하지 않으면 건너뛰고, 나중에 다시 할 수 있다.
- **DES-2** 확정한 내용으로 실제 화면을 서로 다른 느낌 3종으로 그려 보여 준다. 색 코드나 글자 크기를 묻지 않는다.
- **DES-3** 모두 마음에 들지 않으면 다른 3종을 다시 그린다. 이전 상태로 되돌릴 수 있다.
- **DES-4** 고른 디자인을 "더 밝게", "글자를 크게"처럼 말로 고친다.
- **DES-5** 편집기에서 요소를 눌러 글자, 색, 크기, 여백, 모서리, 순서를 직접 고친다. 같은 종류를 한꺼번에 고칠 수도 있다.
- **DES-6** 컴포넌트 38종을 고른 디자인으로 보여 준다. 컴포넌트마다 모양, 상태, 쓸 때와 쓰지 않을 때를 함께 적는다.
- **DES-7** 컴포넌트를 고치면 그 컴포넌트를 쓴 모든 화면에 반영한다.
- **DES-8** 기존 디자인 시스템의 폴더나 파일(CSS, JSON, MD)을 가져온다. 읽은 색, 글꼴, 모서리를 사용자가 확인하면 그 값으로 3종을 그린다.
- **DES-9** 확정하면 디자인 안내서(.html), 컴포넌트 38종(.html), AI 코딩 도구용 규칙(.md)을 내려받을 수 있다.

### 4.4 AI 연결

| AI | 구독 | API | 비고 |
|---|---|---|---|
| **Claude** | Claude Code(`claude`) | API 키 | **기본값** |
| OpenAI | Codex(`codex`) | API 키 | 선택 가능 |
| Gemini | Antigravity CLI(`agy`) | API 키 | 선택 가능 |

- **AI-1** 처음 설치하면 Claude가 선택되어 있다. 설정에서 OpenAI나 Gemini로 바꿀 수 있다.
- **AI-2** 구독은 내 컴퓨터에 설치하고 직접 로그인한 공식 CLI를 qara가 실행하는 방식이다. qara는 로그인 정보를 저장하지 않는다.
- **AI-3** CLI가 없거나 로그인되어 있지 않으면 설치와 로그인 방법을 안내한다.
- **AI-4** 설정에서 연결 상태를 확인한다.
- **AI-5** 프로토타입, PRD, TRD, 디자인 단계마다 답변 수준을 고른다.
- **AI-6** 로컬 모델(Ollama 등)을 연결한다.

## 5. TRD 추천 후보

### 5.1 서버

| 기술 | 어울리는 서비스 |
|---|---|
| Java / Spring Boot | 결재, 정산, 재고, 인사, 금융 |
| Kotlin / Spring Boot | 새로 만드는 쇼핑몰, 예약과 결제, Android 앱의 서버 |
| TypeScript / NestJS | 스타트업 서비스, 구독형 도구, 커뮤니티, 관리자 |
| Python / FastAPI | AI 챗봇, 문서 검색과 요약, 추천, 이미지 분석 |
| Go / Gin | 중계 서버, 알림 발송, 로그 수집, 인프라 도구 |
| C# / ASP.NET Core | Microsoft 365 연동, 사내 포털, 공장 설비 |
| Rust / Axum | 시세, 광고 입찰, 검색 엔진 |
| Elixir / Phoenix | 메신저, 공동 편집, 실시간 현황판, 경매 |
| Python / PySpark | 대량 집계, AI 학습 데이터. 위 기술에 더해서만 쓴다 |

### 5.2 화면과 모바일

| 기술 | 고르는 때 |
|---|---|
| React + Vite | 로그인해서 쓰는 업무 도구, 관리자, 대시보드 |
| Next.js | 검색에 나와야 하거나 화면과 서버를 한 번에 만들 때. 작은 서비스는 서버를 따로 두지 않는다. 다만 서버를 완전히 대신하지는 못한다 |
| React Native | 웹도 React로 만들 때 |
| Flutter | 모바일 앱이 중심일 때 |
| SwiftUI, Jetpack Compose | 위젯, 워치, 백그라운드 동작, 블루투스 기기, 실시간 영상, 새 OS 기능이 앱의 핵심일 때 |

- 네이티브 기능이 일부에만 필요하면 React Native나 Flutter로 만들고 그 부분만 네이티브로 붙인다.
- 네이티브를 고르면 TRD에 준비물, 로그 남기는 방법, 실제 기기에서 확인할 목록을 넣는다.

### 5.3 저장소

기본 저장소는 하나만 고른다.

| 기본 저장소 | 고르는 때 |
|---|---|
| PostgreSQL | 특별한 이유가 없을 때 |
| MySQL, MariaDB | 이미 쓰고 있거나 익숙할 때 |
| SQLite | 내 컴퓨터나 모바일 안에서 쓰거나, 방문이 많지 않은 웹사이트일 때 |
| SQL Server | Microsoft 환경일 때 |
| Oracle | 회사에서 이미 쓰고 있을 때 |
| MongoDB | 데이터 모양이 제각각일 때 |
| Supabase, Firestore | 서버를 따로 만들지 않을 때 |

추가 저장소는 기본 저장소로 해결되지 않을 때만 더하고, 그 이유를 TRD에 적는다.

| 필요한 것 | 추가 저장소 |
|---|---|
| 빠른 임시 저장 | Redis, Valkey |
| 본문 검색 | Elasticsearch, OpenSearch |
| 대량 집계 | ClickHouse |
| 사진과 파일 | S3 호환 저장소 |
| 관계 탐색 | Neo4j |
| 데이터 창고 | BigQuery, Snowflake, Redshift (로컬에서는 DuckDB) |
| 서비스 사이의 데이터 전달 | Kafka, Redpanda |
| AI 문서 검색 | Qdrant, Milvus, Pinecone (다른 데이터와 함께 PostgreSQL에 두려면 PostgreSQL의 pgvector) |
| 시간순 측정값 | TimescaleDB, InfluxDB |

### 5.4 로컬 실행 환경

- **Docker Compose:** 저장소를 한 번에 켠다. 내 컴퓨터에는 Docker Desktop 을 설치한다. SQLite 나 DuckDB 만 쓰면 넣지 않는다.
- **.env 파일:** 접속 주소와 API 키를 코드와 분리한다. Docker Compose 는 프로젝트 폴더의 `.env` 를 읽는다.
- **DB 변경 관리:** 서버 기술에 맞는 도구를 쓴다. 아래 표에 있다.

**서버**

| 기술 | 준비물 | 만들기 | 개발용 실행 | DB 변경 관리 |
|---|---|---|---|---|
| Java / Spring Boot | JDK 17 이상 | start.spring.io | `./gradlew bootRun` 또는 `mvn spring-boot:run` | Flyway |
| Kotlin / Spring Boot | JDK 17 이상 | start.spring.io 에서 언어를 Kotlin 으로 | `./gradlew bootRun` | Flyway |
| TypeScript / NestJS | Node.js 22.22.3, 24.15, 26 이상 가운데 하나 | `npm i -g @nestjs/cli`, `nest new <이름>` | `npm run start:dev` | Prisma Migrate (Prisma 7) |
| Python / FastAPI | uv | `uv add "fastapi[standard]"` | `uv run fastapi dev` | Alembic |
| Go / Gin | Go 1.26 이상 | `go mod init <이름>`, `go get -u github.com/gin-gonic/gin` | `go run main.go` | golang-migrate |
| C# / ASP.NET Core | .NET SDK | `dotnet new webapi -o <이름>` | `dotnet watch` | EF Core 마이그레이션(`dotnet ef`) |
| Rust / Axum | rustup (Cargo 포함) | `cargo new <이름>`, `cargo add axum`, `cargo add tokio --features full` | `cargo run` | SQLx CLI(`sqlx migrate`) |
| Elixir / Phoenix | Elixir 1.17 이상, Erlang 25 이상, PostgreSQL | `mix archive.install hex phx_new`, `mix phx.new <이름>` | `mix phx.server` | Ecto(`mix ecto.migrate`) |
| Python / PySpark | Python 3.11 이상, Java 17 이상(`JAVA_HOME`) | `pip install pyspark` | `python <파일>.py` | 따로 두지 않는다. 함께 쓰는 서버 기술의 도구를 쓴다 |

**화면과 모바일**

| 기술 | 준비물 | 만들기 | 개발용 실행 |
|---|---|---|---|
| React + Vite | Node.js 20.19, 22.12 이상 | `npm create vite@latest <이름> -- --template react-ts` | `npm run dev` |
| Next.js | Node.js 20.9 이상 | `npx create-next-app@latest` | `npm run dev` |
| React Native | Node.js LTS. 기기에서는 Expo Go 앱, 네이티브 코드를 직접 빌드하면 Xcode(Mac)와 Android Studio | `npx create-expo-app@latest` | `npx expo start` |
| Flutter | Flutter SDK. iOS 는 Xcode(Mac), Android 는 Android Studio | `flutter create <이름>` | `flutter run` |
| SwiftUI | Mac 과 Xcode | Xcode 에서 새 프로젝트의 App | Xcode 의 Run |
| Jetpack Compose | Android Studio | Android Studio 에서 Empty Activity | Android Studio 의 Run. 명령으로는 `./gradlew installDebug` |

**네이티브를 골랐을 때**

| 기술 | 로그 남기는 방법 | 실제 기기에서만 확인할 수 있는 것 |
|---|---|---|
| SwiftUI | `Logger` 로 남기고 Xcode 의 디버그 콘솔이나 콘솔 앱에서 본다 | 시뮬레이터에 없는 하드웨어 기능, 실제 성능, 백그라운드 작업을 억지로 시작하고 끝내 보는 것. iPhone 은 개발자 모드를 켠다 |
| Jetpack Compose | `Log.d()`, `Log.e()` 들로 남기고 Android Studio 의 Logcat 에서 본다 | 블루투스, NFC, USB, 기기에 꽂은 헤드폰(에뮬레이터에 없다), 실제 성능. USB 디버깅을 켠다 |

**네이티브를 일부만 붙이는 방법**

- React Native: Expo Modules API 로 그 부분만 Swift 와 Kotlin 으로 쓴다(`npx create-expo-module`). Expo 없이 쓰면 화면이 없는 기능은 Turbo Native Module, 화면 부품은 Fabric Native Component 로 쓴다.
- Flutter: 기능은 Pigeon 으로 Swift, Kotlin 코드를 부르고, 화면 부품은 플랫폼 뷰(Platform View)로 넣는다. iOS 위젯처럼 앱 밖에 나오는 것은 Xcode 에서 앱 확장으로 더한다.

**저장소**

| 저장소 | Docker Compose | 이미지, 또는 로컬에서 대신하는 것 |
|---|---|---|
| PostgreSQL | 켠다 | `postgres` |
| MySQL | 켠다 | `mysql` |
| MariaDB | 켠다 | `mariadb` |
| SQLite | 필요 없다 | 앱 안에서 파일로 연다 |
| SQL Server | 켠다. Intel, AMD 컴퓨터만 지원한다 | `mcr.microsoft.com/mssql/server`. Apple 실리콘 Mac 은 지원하지 않으므로 다른 컴퓨터의 SQL Server 에 접속한다 |
| Oracle | 켠다 | `container-registry.oracle.com/database/free` |
| MongoDB | 켠다 | `mongodb/mongodb-community-server` |
| Supabase | Compose 대신 Supabase CLI 로 켠다(Docker 필요) | `supabase init`, `supabase start` |
| Firestore | 켤 수 없다 | Firebase 에뮬레이터(`firebase init emulators`, `firebase emulators:start`). Node.js 22 이상과 JDK 25 이상이 필요하다 |
| Redis | 켠다 | `redis` |
| Valkey | 켠다 | `valkey/valkey` |
| Elasticsearch | 켠다 | `docker.elastic.co/elasticsearch/elasticsearch` |
| OpenSearch | 켠다 | `opensearchproject/opensearch` |
| ClickHouse | 켠다 | `clickhouse/clickhouse-server` |
| S3 호환 저장소 | Amazon S3 는 켤 수 없다. 호환 저장소를 켠다 | `chrislusf/seaweedfs` 또는 `rustfs/rustfs`. MinIO 커뮤니티판은 관리가 끝나 쓰지 않는다 |
| Neo4j | 켠다 | `neo4j` |
| BigQuery | 켤 수 없다 | DuckDB |
| Snowflake | 켤 수 없다 | DuckDB |
| Redshift | 켤 수 없다 | DuckDB |
| DuckDB | 필요 없다 | 앱 안에서 파일로 연다 |
| Kafka | 켠다 | `apache/kafka` |
| Redpanda | 켠다 | `docker.redpanda.com/redpandadata/redpanda` |
| Qdrant | 켠다 | `qdrant/qdrant` |
| Milvus | 켠다 | Milvus 가 릴리스마다 내주는 Compose 파일 |
| Pinecone | 켤 수 없다 | 검색은 개발용 Pinecone 프로젝트를 따로 만들어 확인한다. 로컬 에뮬레이터는 2026-10-07 에 끝났고, 공식 모의 서버는 정해진 답만 준다 |
| PostgreSQL의 pgvector | 켠다 | `pgvector/pgvector` |
| TimescaleDB | 켠다 | `timescale/timescaledb-ha` |
| InfluxDB | 켠다 | `influxdb:3-core` |

## 6. 이번에 하지 않는 것

- 서버에 올려 여러 명이 쓰는 기능
- 디자인 확정 이후의 작업 관리, 개발, 테스트
- 배포, 서버 구성, 모니터링에 대한 추천 (추후 추가)
- 인스턴스마다 다른 AI 설정

## 7. 완료 조건

- 새 인스턴스를 만들어 1단계부터 디자인 확정까지 끊김 없이 진행된다.
- 앱을 껐다 켜도 멈춘 곳에서 이어진다.
- 피드백을 주면 프로토타입과 PRD가 실제로 바뀐 새 버전으로 나온다.
- 꼭 써야 하는 기술을 적으면 추천 3종에 모두 들어간다.
- 색이나 글꼴 용어를 몰라도 디자인을 고르고 확정할 수 있다.
- 내려받은 PRD, TRD, 디자인 규칙만 읽고도 다른 개발자나 AI 코딩 도구가 개발을 시작할 수 있다.
- 처음 설치하면 Claude가 선택되어 있고, OpenAI와 Gemini로 바꿔도 같은 과정이 진행된다.

## 8. 확인이 필요한 것

- **구독 연결의 허용 범위:** 다른 사람에게 배포하기 전에 각 회사의 약관을 확인한다. 2026-12-23 에 공개된 약관으로 한 번 확인한 결과는 아래와 같다. 약관은 바뀌므로 배포하기 전에 다시 본다. 구독 연결은 결과와 상관없이 세 회사 모두 만든다.

  | 회사 | 결과 | 본인만 쓸 때 | 다른 사람에게 배포할 때 | qara 계정 여럿이 CLI 로그인 하나를 쓸 때 |
  |---|---|---|---|---|
  | Anthropic | 약관만으로는 알 수 없음. 배포 전에 문의 | 허용. `claude -p` 를 구독으로 쓰는 것을 공식 문서가 안내한다 [A1] | 알 수 없음. 막는 조항 [A2]과 여는 조항 [A3]이 함께 있다 | 계정의 주인이 서로 다른 사람이면 금지 [A4]. 한 사람이 여러 계정을 쓰는 것은 다룬 조항이 없다 |
  | OpenAI | 약관만으로는 알 수 없음. 배포 전에 문의 | 알 수 없음. `codex exec` 는 공식 기능이지만 자동으로 답을 뽑는 것을 막는 조항이 있고 [O1], 프로그램에서 쓸 때는 API 키를 권한다 [O2] | 알 수 없음. `codex exec` 를 다룬 조항이 없다. 비슷한 app-server 의 로그인은 상업용이나 호스팅 서비스에는 허용한 적이 없다고 적혀 있다 [O3] | 주인이 서로 다른 사람이면 금지 [O4]. 한 사람이 여러 계정을 쓰는 것은 다룬 조항이 없다 |
  | Google | 허용. 조건이 있다 | 허용 [G1] | 허용. 고치지 않은 CLI 를 헤드리스로 부르는 것이면 된다 [G1]. 다만 모델만 대신 불러 주는 통로로 쓰는 것은 금지라 [G2], 기능을 모두 끄고 글만 받는 qara 가 여기에 드는지 배포 전에 문의한다 | 주인이 서로 다른 사람이면 금지 [G3]. 한 사람이 여러 계정을 쓰는 것은 다룬 조항이 없다 |

  근거 조항 (원문 그대로. 모두 2026-12-23 에 확인):

  - [A1] "when you’re signed in with your Claude plan, the Claude Agent SDK and claude -p still draw from your subscription limits." [Claude 도움말](https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan)
  - [A2] "Anthropic does not permit third-party developers to offer Claude.ai login into their own applications, or to route requests through Free, Pro, Max, or Ultra plan credentials on behalf of their users." [Claude Code 법률 안내](https://code.claude.com/docs/en/legal-and-compliance)
  - [A3] "Nor does it prevent an end user from signing in to the unmodified Claude Code binary with their own Claude subscription, including where a platform hosts Claude Code as described under *Can customers offer Claude Code in their products?* above." 같은 문서. 그 절은 제품에서 Claude Code 를 실행하려면 상업 약관에 동의하고, 로그인 방법을 막거나 없애지 않아야 한다고 정한다: "customers may not remove, disable, or restrict any authentication method built into it"
  - [A4] "You may not share your Account login information, Anthropic API key, or Account credentials with anyone else. You also may not make your Account available to anyone else." [소비자 약관](https://www.anthropic.com/legal/consumer-terms) (2025-10-08 시행)
  - [O1] 하면 안 되는 것: "Automatically or programmatically extract data or Output" [이용 약관](https://openai.com/policies/terms-of-use/) (2026-01-01 시행)
  - [O2] "Use API key authentication for programmatic Codex CLI workflows, such as CI/CD jobs." [Codex 인증](https://learn.chatgpt.com/docs/auth)
  - [O3] "App-server authentication has never been permitted for commercial or hosted services." [Codex app-server](https://learn.chatgpt.com/docs/app-server). 다른 앱이 ChatGPT 구독을 쓰는 공식 방법으로는 [Sign in with ChatGPT](https://developers.openai.com/siwc/token-sharing-open-source) 가 따로 있다
  - [O4] "You may not share your account credentials or make your account available to anyone else" [이용 약관](https://openai.com/policies/terms-of-use/)
  - [G1] "running the unmodified Antigravity harness through its supported interfaces—such as wrapping it with a third-party user interface (e.g., via agent client protocol), calling it as a tool or subagent from another harness, using the Antigravity CLI in headless mode, [...]—is permitted." [Antigravity 추가 약관](https://antigravity.google/terms)
  - [G2] 금지: "repurposing the Antigravity harness to act as a raw model proxy for an external agent loop or inference backend" 같은 약관
  - [G3] 금지: "sharing, pooling, or reselling individual entitlements across multiple users" 같은 약관
- **구독 연결에서 끌 수 없는 것:** qara 는 CLI 의 파일 읽기, 명령 실행, 웹 검색 같은 기능을 끄고 글만 받는다. 그래도 아래는 남는다. 방법과 근거는 [AI 연결 방법 조사](qara-ai-connection.md)에 있다 (2026-12-23 확인).
  - Claude Code: 회사가 관리하는 설정과 그 훅.
  - Codex CLI: 사용자가 적어 둔 전역 지시(`AGENTS.md`)가 답에 섞일 수 있다. 회사가 관리하는 설정과, 읽기 전용으로 막힌 파일 고치기 도구도 남는다.
  - Antigravity CLI: 기능을 한 번에 끄는 방법이 없어 여러 설정을 겹쳐 막는다. 사용자의 훅이 도는지는 확인하지 못했다. 보낸 글과 답이 사용자의 컴퓨터에 남아, qara 가 실행 뒤에 지운다. 지운 뒤에도 보낸 글의 앞부분은 CLI 의 대화 목록에 제목으로 남는다. 실행마다 `implicit/` 에 남는 작은 파일에 무엇이 들었는지는 확인하지 못했다.
- **기술별 점수:** 속도, 관리 부담, 확장성, 보안과 비용 점수는 초안이다. 실제로 써 보며 조정한다.
- **'누가 만드는지'의 반영:** 답을 AI에게만 전달할지, 점수에도 반영할지 정한다.
