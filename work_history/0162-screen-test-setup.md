# #162 화면 테스트의 만들기 준비와 AI 실패 안내 표를 한 곳으로 모으기

| 항목 | 값 |
|---|---|
| 이슈 | https://github.com/timonPark/qara/issues/162 |
| 브랜치 | issue/162-screen-test-setup |
| 이슈 카테고리 | REFACTOR |
| 시작 시간 | 2027-01-02 21:42 |
| 완료 시간 | |
| PR | https://github.com/timonPark/qara/pull/163 |

## 중단

| 중단 시간 | 중단 사유 | 재개 시간 |
|---|---|---|
| 2027-01-02 21:53 | PR 확인을 기다림 | 2027-01-02 22:16 |

## 이력

### 2027-01-02 21:42 before 1. 이슈 식별자 받기

번호 162 하나로 정해졌다. 에픽은 #160.

### 2027-01-02 21:42 before 2. 이슈 읽기

이슈와 에픽 #160 의 본문을 끝까지 읽었다. 라벨 REFACTOR, 마일스톤 없음, 댓글 없음.

### 2027-01-02 21:42 before 3. 브랜치 생성

`origin/main`(eb4951d)에서 worktree 와 `issue/162-screen-test-setup` 을 만들었다.

### 2027-01-02 21:42 before 4. worktree 로 들어가기

`scripts/setup.sh` 성공. `git status --short` 비어 있음. DB: `qara_162_screen_test_setup_1016951178` 과 그 `_test`.

### 2027-01-02 21:42 before 5. 이슈 기록 생성 · 진행 표시

`scripts/work_history.sh new` 로 이 기록을 만들었다. #162 와 에픽 #160 을 In Progress 로 표시했다.

### 2027-01-02 21:42 before 6. 브레인스토밍

- 되짚기: 화면 테스트 세 파일이 "문제정의를 확정해 프로토타입 버전 1 이 저절로 생긴 데까지" 를, 다른 세 파일이 AI 실패 다섯 종류의 제목 표를 똑같이 적는다. M5 가 또 베끼기 전에 모은다. 앱은 바뀌지 않는다
- 어긋남: `prototype-confirm` 은 버전 수 대신 확정 버튼을 기다린다. 모은 준비가 버전 수를 기다리고, 버튼을 보는 줄은 그 테스트에 남긴다. 보는 것이 줄지 않는다. 사용자에게 여쭐 것 없음
- 방법: 준비는 `prototype-steps.ts` 의 `openMadeByConfirming` (있던 이름 그대로). 표는 `ai-steps.ts` 의 `failureNotices(truncated)` 가 종류, 제목, "AI 설정 열기"가 보이는지를 돌려준다. `truncated` 의 제목을 반드시 받게 해 단계마다 다른 문구가 합쳐지지 않는다. 버린 대안: 새 파일(작은 것 둘이라 있는 파일로 충분하다), 알림을 보는 단언까지 모으기(대화만 할 일의 글이 "다시 해 주세요." 로 다르고, 보는 것이 가려진다)
- 만들 것(내놓는 것): 프로토타입 버전 1 까지 가는 준비, 실패 종류마다의 안내 표
- 만들지 않을 것: `ai-check` 의 표, 실패 하나의 제목만 보는 테스트, 확정 자체나 만드는 도중을 보는 테스트의 준비, 제품 코드
- 완료 기준과 확인 수단: 이슈의 네 가지. `grep` 으로 한 곳뿐인지, 바꾸기 전후의 테스트 수와 이름, `git diff` 로 단언, `scripts/check.sh`
- 판단한 카테고리: REFACTOR. 동작을 바꾸지 않고 테스트 코드의 구조만 고친다

### 2027-01-02 21:42 before 7. 이슈 카테고리 확정

REFACTOR. 이슈에 붙은 것과 같다.

### 2027-01-02 21:43 before 8. 과거 기록 확인

#129 (화면 테스트의 준비 모으기), #90, #72 를 찾았다. 같은 절차로 단언은 그대로 두고 준비만 모은다.

### 2027-01-02 21:43 before 9. 플랜 작성

1. 바꾸기 전 `scripts/check.sh` 의 결과를 적는다. 확인: 모두 통과
2. `openMadeByConfirming` 을 `prototype-steps.ts` 로 옮기고 세 파일이 부른다. 확인: `grep`, 세 파일의 테스트
3. `failureNotices` 를 `ai-steps.ts` 에 두고 세 파일이 쓴다. 확인: `grep`, 세 파일의 테스트
4. 제목 하나를 잠시 틀리게 적어 세 파일의 테스트가 실패하는지 본다
5. 전체 검사로 테스트의 수와 이름을 비교하고, 코드 리뷰를 받는다

판단: 적절. 함수 둘만 더하고 새 파일은 없다.

### 2027-01-02 21:49 REFACTOR 1. 리팩토링

바꾸기 전 `scripts/check.sh` (eb4951d): 모두 통과. 서버 367 통과, 0 실패, 5 건너뜀(ignored). 화면 432 통과.

- `openMadeByConfirming` 을 `making-after-confirm` 에서 `prototype-steps.ts` 로 옮겨 세 파일이 부른다. `prototype-confirm` 은 그 뒤에 확정 버튼을 누를 수 있는지 보는 줄이 남았다
- `failureNotices(truncatedTitle)` 를 `ai-steps.ts` 에 두고 세 파일이 쓴다. `truncated` 의 제목은 세 파일이 전과 같은 글자로 준다
- `playwright test --list` 의 파일과 이름이 바꾸기 전후 같다 (432개). lint, typecheck 통과

### 2027-01-02 21:50 REFACTOR 1. 리팩토링

플랜 4번: `failureNotices` 의 `rate_limited` 제목을 잠시 "틀린 제목"으로 바꾸니 `conversation-failures`, `prototype-failures`, `prd-failures` 에서 하나씩 3개가 실패했다(함께 고른 나머지 4개는 통과). 되돌리고 `cmp` 로 같은 것을 확인했다.

### 2027-01-02 21:53 REFACTOR 2. 테스트·검사 통과

`scripts/check.sh` 모두 통과: 서버 367 통과, 0 실패, 5 건너뜀. 화면 432 통과. 바꾸기 전과 같다. 코드 리뷰와 동시에 돌렸다.

### 2027-01-02 21:53 REFACTOR 3. 코드 리뷰

| 도구 | 모델 | 걸린 시간 |
|---|---|---|
| Claude Code 서브에이전트 | 이 세션과 같은 모델 | 35초 |

### 2027-01-02 21:53 REFACTOR 4. 리뷰 검증

지적 없음. 참고로 일부러 깨뜨려 본 결과가 기록에 없다고 해, 리뷰 뒤 "REFACTOR 1" 에 덧붙였다.

### 2027-01-02 21:53 REFACTOR 5. 반영

반영할 지적 없음.

### 2027-01-02 21:53 after 1. 테스트·검사 통과

REFACTOR 2 의 결과를 그대로 쓴다. 그 뒤 바뀐 것은 이 기록뿐이라 다시 돌리지 않았다. 건너뛴 5개는 서버의 ignored 테스트로 바꾸기 전과 같고, 이번 변경을 다루지 않는다.

- 내놓는 것: `openMadeByConfirming`, `failureNotices` 가 있다. 순서와 제목 표는 `grep` 으로 한 곳뿐이다
- 지운 이름 `KIND_TITLES` 는 `web/e2e`, `CLAUDE.md`, `docs/*.md` 에 남아 있지 않다
- 화면 변경 없음. 결정 기록과 규칙의 변경 없음

### 2027-01-02 21:53 after 2. 커밋 · 푸시 · PR

https://github.com/timonPark/qara/pull/163

### 2027-01-02 22:16 after 4. 추가 작업 또는 머지

수정 요청 없이 머지를 승인받았다("네, 머지해 주세요"). 그 전에 "시연 필요한가요?"라고 물어, 화면이 바뀌지 않아 필요 없다고 답했다.
