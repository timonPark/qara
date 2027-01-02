# #37 기술별 점수표 매기기

| 항목 | 값 |
|---|---|
| 이슈 | https://github.com/timonPark/qara/issues/37 |
| 브랜치 | issue/37-tech-scores |
| 이슈 카테고리 | FEAT |
| 시작 시간 | 2027-01-02 22:49 |
| 완료 시간 | |
| PR | https://github.com/timonPark/qara/pull/166 |

## 중단

| 중단 시간 | 중단 사유 | 재개 시간 |
|---|---|---|

## 이력

### 2027-01-02 22:49 before 1. 이슈 식별자 받기

사용자가 #37 을 주었다.

### 2027-01-02 22:49 before 2. 이슈 읽기

본문과 에픽 #5 를 읽었다. 라벨 FEAT, 마일스톤 M5. 막는 이슈 #35 는 CLOSED, 이슈의 댓글은 없다(`gh issue view 37 --json blockedBy,labels,comments,milestone`). 관문인 M4 는 닫혀 있다고 시작 글이 전했다.

### 2027-01-02 22:49 before 3. 브랜치 생성

`origin/main`(8f78ed3)에서 `../qara-37-tech-scores` 에 `issue/37-tech-scores` 를 만들었다. 원래 폴더는 `/Users/2309-n0018/Project/qara`(main).

### 2027-01-02 22:49 before 4. worktree 로 들어가기

`scripts/setup.sh` 가 성공했고 `git status --short` 에 아무것도 나오지 않았다. DB 는 `qara_37_tech_scores_804484434` 와 `qara_37_tech_scores_804484434_test`.

### 2027-01-02 22:49 before 5. 이슈 기록 생성 · 진행 표시

이 기록을 만들고 #37 과 에픽 #5 를 In Progress 로 표시했다.

### 2027-01-02 22:49 before 6. 브레인스토밍

되짚음: TRD 3종을 견줄 때 쓸 기술별 점수가 아직 어디에도 없다. PRD 5장의 사실만으로 후보 43종에 네 기준의 점수를 매겨 근거와 함께 문서로 남기고, 같은 값을 서버의 `trd` 모듈에 둔다. 화면은 바뀌지 않는다. #38 이 이 표로 계산한다.

어긋남:
- 계열의 "서로 호환되는 저장소"를 댈 사실이 PRD 5장에 거의 없다. Redis 와 Valkey, Elasticsearch 와 OpenSearch, Kafka 와 Redpanda, MySQL 과 MariaDB, PostgreSQL 과 TimescaleDB 의 호환은 5장에 적혀 있지 않다. 근거는 5장의 사실만 쓰기로 했으므로 묶지 않고, 문서에 그렇게 적는다. PostgreSQL 과 pgvector 만 5.3 에 근거가 있다. PR 확인에서 알린다.
- 확장성, 보안과 비용은 5장에 사실이 적어 3점(근거 없음)이 많다. 이슈가 정한 규칙의 결과이므로 그대로 둔다.
- "계열", "기본 점수표"가 용어집에 없다. 더한다.

여쭌 것: 없음.

정한 방법:
- 문서는 `docs/qara-tech-scores.md`. 코드는 `server/src/trd/base_scores.rs`(기본 점수표)와 `server/src/trd/families.rs`(계열의 표). #36 과 파일이 겹치지 않는다.
- 문서와 코드는 테스트가 문서의 표를 읽어 견준다. 버린 대안: 빌드 때 문서에서 코드를 만들기. 문서의 글을 다듬다 서버 빌드가 깨질 수 있고, 한쪽만 바꾸면 실패해야 한다는 기준과 맞지 않는다.
- 표는 값을 받아 만드는 타입으로 둔다. #38 의 테스트가 테스트용 표를 넣기 때문이다.
- 결정 기록은 남기지 않는다. 모두 쉽게 되돌릴 수 있다.

- 만들 것: 점수표 문서(잣대, 후보마다 네 기준의 점수와 근거, 계열의 표와 근거), 코드의 기본 점수표(후보의 이름과 기준의 키로 점수를 찾는다), 코드의 계열의 표(후보의 이름으로 계열을 찾는다), 문서와 코드가 같다는 테스트
- 만들지 않을 것: 점수 계산, 무게, 합산, 추천, 화면, 익숙함의 계산, 후보를 더하거나 빼는 것, PRD 를 고치는 것
- 완료 기준: 이슈의 완료 기준 그대로
- 확인 수단: 후보의 빠짐, 1~5 의 정수, "근거 없음"이면 3, 문서와 코드가 같음, 찾기는 서버 테스트로 본다. 근거가 5장과 맞는지는 코드 리뷰가 하나씩 견준다. PRD 8장의 줄은 `git diff` 로 본다. 모자란 것 없음
- 카테고리: FEAT. 서버에 새 표와 찾는 기능이 생긴다

### 2027-01-02 22:50 before 7. 이슈 카테고리 확정

FEAT. 붙어 있던 라벨과 같다.

### 2027-01-02 22:50 before 8. 과거 기록 확인

`grep -rln "점수표\|계열\|익숙함\|PySpark" --include='*.md' work_history` 로 0035-tech-candidates.md 를 찾았다. 점수의 근거인 PRD 5장을 고친 기록이다. 문서와 코드를 견주는 테스트를 만든 기록은 없다(`grep -lE 'include_str|문서와 코드가 같' work_history/*.md`).

### 2027-01-02 22:50 before 9. 플랜 작성

DB 를 쓰지 않는 새 테스트 대상 `server/tests/trd_tables/` 에서 동작 하나씩 실패를 보고 만든다.

1. 점수표 문서: 잣대, 43종의 점수와 근거. 확인: 문서의 후보가 PRD 5.4 표의 후보와 같고, 점수가 1~5 이고, 근거가 비어 있지 않고, "근거 없음"이면 3 이라는 테스트
2. 후보의 이름과 기준으로 점수를 찾는다. 확인: 테스트
3. 후보에 없는 이름이면 점수가 없다. 확인: 테스트
4. 코드의 기본 점수표가 문서와 같다. 확인: 테스트. 한쪽의 점수 하나를 바꿔 실패를 본다
5. 계열의 표 문서와, 후보의 이름으로 계열 찾기. 확인: 테스트
6. 계열이 없는 후보와 없는 이름이면 계열이 없다. 확인: 테스트
7. 코드의 계열의 표가 문서와 같다. 확인: 테스트. 한쪽의 묶음을 바꿔 실패를 본다
8. 용어집에 "기본 점수표", "계열"을 더한다. 확인: 읽어 본다
9. 전체 검사, 코드 리뷰, 반영

판단: 적절하다. 이슈가 내놓으라는 표 둘과 찾기, 견주는 테스트만 만든다.

### 2027-01-02 22:53 FEAT 1. TDD

`cargo test --test trd_tables` 로 동작 하나씩 보았다. 처음부터 통과한 테스트는 문서나 구현을 잠깐 깨뜨려 실패를 보고, 복사해 둔 파일로 되돌렸다.

| 동작 | 본 실패 |
|---|---|
| 문서에 PRD 의 후보 43종이 빠짐없이 있다 | `qara-tech-scores.md: No such file or directory` |
| 점수는 1~5 이고 근거가 있고, "근거 없음"이면 3 이다 | Redis 의 점수를 6 으로, 근거 없는 점수를 4 로, 근거를 비워 세 번 실패 |
| 후보의 이름과 기준으로 점수를 찾는다 | `unresolved import qara_server::trd` |
| 후보에 없는 이름이면 점수가 없다 | 이름 일부만 맞아도 찾게 바꿔 `left: Some(1) right: None` |
| 기준의 키가 `speed`, `maintenance`, `scalability`, `security_cost` 다 | 이름 규칙을 바꿔 `securityCost` 로 실패 |
| 코드의 기본 점수표가 문서와 같다 | `unresolved import BASE_SCORES`. 만든 뒤 코드의 점수 하나, 문서의 점수 하나를 각각 바꿔 두 번 실패 |
| 후보의 이름으로 계열을 찾는다 | `unresolved imports Family, FamilyTable` |
| 계열이 없는 후보와 없는 이름이면 계열이 없다 | 계열의 이름으로도 찾게 바꿔 `left: [None, Some("Kotlin")]` |
| 코드의 계열의 표가 문서와 같다 | `unresolved import FAMILIES`. 만든 뒤 코드의 묶음 하나, 문서의 묶음 하나를 각각 바꿔 두 번 실패 |
| 계열에 든 이름은 후보이고 한 계열에만 든다 | 문서에서 이름을 `PySpark` 로, Next.js 를 두 계열에 넣어 두 번 실패 |

용어집에 "기본 점수표"와 "계열"을 더했다.

### 2027-01-02 22:57 FEAT 2. 테스트·검사 통과

`scripts/check.sh` → 종료 코드 0. 서버 377 passed(라이브러리 2, api 356, function_length 9, trd_tables 10), 화면 432 passed. 건너뜀 5: 진짜 구독 CLI 를 부르는 api 테스트이고 이번 변경을 다루지 않는다.

### 2027-01-02 22:57 FEAT 3. 실제 확인

바깥 의존 없음.

### 2027-01-02 22:59 FEAT 4. 코드 리뷰

| 도구 | 모델 | 걸린 시간 |
|---|---|---|
| Claude Code 서브에이전트 | 이 세션과 같은 모델(claude-opus-5-6) | 84초 |

지적 9건(중간 4, 낮음 5).

### 2027-01-02 22:59 FEAT 5. 리뷰 검증

| 지적한 도구 | 파일:줄 | 내용 | 판정 | 확인한 것 / 부적합 이유 |
|---|---|---|---|---|
| 서브에이전트 | docs/qara-tech-scores.md:126, 127, 120, 121 | 확장성 4점의 잣대가 열려 있어 같은 성격의 쓰임에 다른 점수가 나왔다 | 적합 | 4점으로 보는 일을 목록으로 적고 모두에 적용했다. TimescaleDB, InfluxDB, Kafka, Redpanda 가 3 에서 4 가 됐다 |
| 서브에이전트 | docs/qara-tech-scores.md:85 | Next.js 의 확장성 2 는 5장의 사실이 아니라 추론이다 | 적합 | 5.2 에 규모에 대한 말이 없다. 3(근거 없음)으로 바꿨다 |
| 서브에이전트 | docs/qara-tech-scores.md:103, 116~118 | 보안과 비용의 2점은 5장에 없는 사실에 기댔다 | 적합 | 5장에 보안 장치와 요금이 없다. Firestore, BigQuery, Snowflake, Redshift(2점)와 Pinecone(1점)을 3(근거 없음)으로 바꿨다. 43종이 모두 3점이라 이 기준으로는 안이 갈리지 않는다. PR 확인에서 알린다 |
| 서브에이전트 | docs/qara-tech-scores.md:135 | Next.js 와 React Native 의 언어가 5장에 바로 적혀 있지 않다 | 적합 | 묶음은 두고, 미루어 묶었다고 근거에 밝혔다. 같은 경우인 Jetpack Compose 도 그렇게 적었다. PR 확인에서 알린다 |
| 서브에이전트 | docs/qara-tech-scores.md:18 | 1점을 더하는 범위가 모호하다 | 적합 | 두 경우뿐이라고 적었다 |
| 서브에이전트 | server/tests/trd_tables/document.rs:66 | 머리 줄을 견주지 않아 기준의 이름이 바뀌어도 통과한다 | 적합 | 머리 줄을 견준다. 두 기준의 이름을 바꿔 `머리 줄이 다른 표` 로 실패하는 것을 보았다 |
| 서브에이전트 | server/tests/trd_tables/main.rs:111 | 계열의 근거가 비어도 통과한다 | 적합 | `every_family_has_a_reason` 을 더했다. Python 의 근거를 비워 실패하는 것을 보았다 |
| 서브에이전트 | server/tests/trd_tables/main.rs:25 | "근거 없음."처럼 쓰면 알아보지 못한다 | 적합 | 앞부분만 견준다. `**4** 근거 없음.` 으로 바꿔 실패하는 것을 보았다 |
| 서브에이전트 | server/src/trd/mod.rs:1 | "기술의 안"이 용어집의 "안"과 다르게 읽힌다 | 적합 | "안을 견주는"으로 고쳤다 |

### 2027-01-02 22:59 FEAT 6. 반영

적합 9건을 모두 반영했다. 깨뜨려 본 문서는 복사본으로 되돌리고 `cmp` 로 같은 것을 확인했다. `cargo test --test trd_tables` → 11 passed.

### 2027-01-02 23:03 after 1. 테스트·검사 통과

`scripts/check.sh` → 종료 코드 0. 서버 378 passed(라이브러리 2, api 356, function_length 9, trd_tables 11), 화면 432 passed. 건너뜀 5: 진짜 구독 CLI 를 부르는 api 테스트이고 이번 변경을 다루지 않는다.

내놓는 것 확인: 점수표 문서 `docs/qara-tech-scores.md`, 기본 점수표 `BASE_SCORES`, 계열의 표 `FAMILIES`, 견주는 테스트 `trd_tables` 가 모두 있다. `git diff --stat origin/main -- docs/qara-PRD.md` 에 아무것도 나오지 않아 PRD 8장의 줄은 그대로다. 화면 변경 없음. 결정 기록과 워크플로우 문서는 바꾸지 않았다.

### 2027-01-02 23:03 after 2. 커밋 · 푸시 · PR

e1c40e5 를 푸시하고 PR 을 만들었다: https://github.com/timonPark/qara/pull/166
