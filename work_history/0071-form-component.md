# #71 입력 폼을 부품 하나로 모으기

| 항목 | 값 |
|---|---|
| 이슈 | https://github.com/timonPark/qara/issues/71 |
| 브랜치 | issue/71-form-component |
| 이슈 카테고리 | REFACTOR |
| 시작 시간 | 2026-12-23 14:42 |
| 완료 시간 | |
| PR | https://github.com/timonPark/qara/pull/76 |

## 중단

| 중단 시간 | 중단 사유 | 재개 시간 |
|---|---|---|

## 이력

### 2026-12-23 14:44 before 1. 이슈 식별자 받기

#71. 부모 에픽 #70.

### 2026-12-23 14:44 before 2. 이슈 읽기

라벨 REFACTOR, 마일스톤 없음, 막는 이슈 없음(`blockedBy` 0개), 댓글 없음. 에픽 #70 의 결정과 전체 제약도 읽었다.

### 2026-12-23 14:44 before 3. 브랜치 생성

`origin/main`(b56de94)에서 `issue/71-form-component` 를 worktree `../qara-71-form-component` 에 만들었다.

### 2026-12-23 14:44 before 4. worktree 로 들어가기

`scripts/setup.sh` 가 성공했다 (서버 8314, 화면 8315). `git status --short` 출력 없음.

### 2026-12-23 14:44 before 5. 이슈 기록 생성 · 진행 표시

이 기록을 만들고 프로젝트에서 #71 과 #70 을 In Progress 로 바꿨다.

### 2026-12-23 14:44 before 6. 브레인스토밍

되짚기: 폼 다섯 개(로그인, 회원가입, 초기화의 이메일·코드·새 비밀번호)가 입력창 늘어놓기, 보내기, 고칠 칸으로 초점 옮기기, 칸 오류와 알림 나누기를 저마다 잇는다. 이것을 부품 하나로 모은다. 사용자가 보는 것은 그대로다. 사용자만 정할 수 있는 것은 없어 멈추지 않는다.

만들 것
- 내놓는 것: 폼 부품 `InputForm` (`web/app/ui/input-form.tsx`). #13, #20 의 폼이 쓴다
- 폼 다섯 개가 그것을 쓰게 바꾸기
- 지금 테스트가 확인하지 않는 완료 기준과 제약의 화면 테스트 (`web/e2e/` 의 새 파일)

구현 방법
- 받는 것: `fields`, `errors`(`FieldErrors`), `send`, `submitLabel`, `busyLabel`, `failureTitle`, `retry`. 필요할 때만: `note`, `initialProblem`, `ownAlert`(그 화면만의 알림: 문제, 초점이 갈 칸, 알림)
- `send` 는 막힌 이유만 돌려준다. 초점은 부품이 옮긴다. 보내는 상태는 `useSubmit` 을 그대로 쓴다
- 폼의 모양(`.form`, `.note`)은 `web/app/ui/` 로 옮긴다. #13, #20 은 `(auth)` 밖에 있기 때문이다. "코드 다시 보내기"는 같은 모양을 쓰므로 옮긴 것을 가리킨다
- 버린 대안: 훅만 뽑기. 알림을 나누고 입력창을 늘어놓는 일이 폼마다 남는다. 부품이 children 을 받기: 오류를 칸에 잇는 일이 쓰는 쪽에 남는다
- 결정 기록과 용어집에 더할 것은 없다 (되돌리기 쉽고, 도메인의 말이 아니다)

만들지 않을 것: 이슈의 "범위 밖" 그대로. #13, #20 에 필요한 새 입력창 종류도 만들지 않는다.

완료 기준과 확인 수단
- 칸 오류와 알림을 나누는 코드, 초점을 옮기는 코드가 한 곳: `grep` 으로 부르는 곳을 센다
- 다섯 폼이 모두 부품을 쓴다: `grep`
- 틀린 로그인에서 비밀번호 칸 초점, 오류 칸 0개: 지금 있는 `login-refusals.spec.ts`
- 다섯 폼이 `method="post"`: 지금 테스트에 없다. 새 파일에 더한다
- 기존 테스트가 그대로 통과: `scripts/check.sh`, `git diff --stat` 으로 지금 있는 테스트 파일이 그대로인지 본다
- 화면이 그대로: 바꾸기 전과 뒤에 같은 상황을 캡처해 그림과 DOM 을 비교한다

이슈 카테고리: REFACTOR. 동작이 바뀌지 않는다.

### 2026-12-23 14:44 before 7. 이슈 카테고리 확정

REFACTOR. 이슈의 라벨과 같다.

### 2026-12-23 14:44 before 8. 과거 기록 확인

REFACTOR 기록은 없다. 관련 기록: `0009-login-logout.md` (`useSubmit` 을 함께 쓰게 된 까닭), `0008-signup-recovery.md`, `0010-reset-password.md`.

### 2026-12-23 14:44 before 9. 플랜 작성

1. 바꾸기 전에 `scripts/check.sh` 의 결과를 적고, 다섯 폼의 화면을 캡처한다
2. 새 화면 테스트를 먼저 더한다. 바꾸기 전 코드에서 통과하는지, 깨뜨리면 실패하는지 본다
3. `InputForm` 을 만들고 폼을 하나씩 옮긴다. 확인: lint, typecheck
4. `scripts/check.sh` 를 돌려 바꾸기 전 결과와 비교하고, 다시 캡처해 비교한다
5. 코드 리뷰, 리뷰 검증, 반영

판단: 적절하다. 새 부품은 하나이고 이미 있는 `useSubmit`, `FieldErrors` 를 안에서 쓴다.

### 2026-12-23 14:47 REFACTOR 1. 리팩토링

바꾸기 전 결과 (`scripts/check.sh`, 종료 코드 0): 화면 테스트 65 passed, 서버 테스트 45 passed (1 + 44), 건너뛴 테스트 0.

한 일
- 새 화면 테스트 `web/e2e/input-forms.spec.ts` 6개를 바꾸기 전 코드에서 먼저 돌려 통과하는 것을 봤다: 폼 다섯 개의 `method="post"`, 보내는 중에 다시 눌러도 한 번만 보냄(에픽의 "빠지기 쉬운 경우" 3. 로그아웃만 테스트가 있었다). 처음 한 번은 `aria-disabled` 버튼을 `force` 없이 눌러 실패해, 로그아웃 테스트처럼 고쳤다
- `web/app/ui/input-form.tsx` 의 `InputForm` 을 만들고 폼 다섯 개를 옮겼다. `.form` 과 `.note` 를 `(auth)/auth.module.css` 에서 `ui/input-form.module.css` 로 옮겼다. `.note` 의 바깥 여백은 `.form > p` 가 늘 0 으로 덮던 것이라 뺐다
- 보내는 함수들은 막힌 이유만 돌려주고 초점을 옮기지 않는다. 밖에서 쓰지 않게 된 타입 셋의 `export` 를 뺐다

### 2026-12-23 14:47 REFACTOR 2. 테스트·검사 통과

바꾼 뒤 결과 (`scripts/check.sh`, 종료 코드 0): 화면 테스트 71 passed (65 + 새 테스트 6), 서버 테스트 45 passed (1 + 44), 건너뛴 테스트 0. 줄어든 테스트 없음. 지금 있던 테스트 파일은 고치지 않았다.

### 2026-12-23 14:47 REFACTOR 2. 테스트·검사 통과

새 테스트가 실패할 수 있는지: 저장소 밖의 사본 둘을 따로 깨뜨려 봤다.
- `InputForm` 의 `method="post"` 를 지움: `… 폼은 post 로 보낸다` 5개가 실패 (`Expected: "post" Received: ""`), 나머지 1개 통과
- `useSubmit` 의 `if (busy) return;` 을 지움: `폼을 보내는 중에는 …` 1개가 실패 (`Expected length: 1 Received length: 2`), 나머지 5개 통과
- 처음 한 번은 사본에 `docs/tokens.css` 가 없어 빌드부터 실패했다. 노린 실패가 아니라서 넣고 다시 돌렸다

화면이 그대로인지: 다섯 폼의 24장면(처음, 칸 오류, 알림, 보내는 중, 코드로 돌아온 때)을 너비 1280 과 390 에서 바꾸기 전과 뒤에 캡처했다 (서버의 답은 가짜로 줬다).
- DOM 과 초점이 있는 곳: 48개 모두 같다. 다른 것은 React 가 자동으로 붙이는 `id` 뿐이다
- 그림: 48장 가운데 43장이 같고 5장은 색 값이 최대 4/255 다르다. 바꾸기 전 코드를 두 번 캡처해도 4장이 최대 4/255 달랐다

### 2026-12-23 14:49 REFACTOR 3. 코드 리뷰

| 도구 | 모델 | 걸린 시간 |
|---|---|---|
| Claude Code 서브에이전트 | Claude Opus 5.6 (이 세션과 같음) | 1분 1초 |

### 2026-12-23 14:49 REFACTOR 4. 리뷰 검증

| 지적한 도구 | 파일:줄 | 내용 | 판정 | 확인한 것 / 부적합 이유 |
|---|---|---|---|---|
| 서브에이전트 | `web/app/ui/input-form.tsx:46` | 성공하면 화면을 떠난다고 보고 보내는 중으로 남는데, `send` 의 주석에 없다. 화면에 머무는 #13 의 저장이 그대로 쓰면 버튼이 멈춘다 | 적합 (주석) | `use-submit.ts` 의 `setBusy(found === null)`. 동작은 전과 같아 바꾸지 않고 주석에 적는다 |
| 서브에이전트 | `web/app/ui/input-form.tsx:11` | 한 줄 입력창만 받는다. #13, #20 은 고르는 칸, 처음 값, 여러 줄 칸이 필요할 수 있다 | 사실, 범위 밖 | 이슈의 "범위 밖"에 새 입력창 종류가 있다. PR 확인에서 알린다 |
| 서브에이전트 | `web/e2e/input-forms.spec.ts` | 이메일 단계와 새 비밀번호 단계의 안내 글을 보는 테스트가 없다 | 적합 | `reset.spec.ts` 는 코드 단계의 글만 본다 |

### 2026-12-23 14:49 REFACTOR 5. 반영

- `send` 의 주석에 `null` 이면 보내는 중인 채로 남는다고 적었다
- 세 단계의 폼이 안내 글로 시작하는지 보는 테스트 3개를 더했다. 저장소 밖의 사본에서 `InputForm` 의 안내 글 줄을 지우니 이 3개만 실패했다 (예: `Expected pattern: /^가입한 이메일로 …/ Received string: "이메일코드 보내기"`). 나머지 6개는 통과

### 2026-12-23 14:49 after 1. 테스트·검사 통과

`scripts/check.sh` 종료 코드 0: 화면 테스트 74 passed, 서버 테스트 45 passed (1 + 44), 건너뛴 테스트 0. 바꾸기 전은 화면 65, 서버 45 였고, 늘어난 9개는 새 파일 `web/e2e/input-forms.spec.ts` 의 것이다.

- 내놓는 것: `InputForm` (`web/app/ui/input-form.tsx`) 있음. 폼 다섯 개가 쓴다
- 칸 오류와 알림을 나누는 `errors.includes`, 초점을 옮기는 `focusField`·`errors.focus` 를 부르는 화면 코드는 `input-form.tsx` 뿐이다 (`web/app` grep. 정의는 `form-fields.ts`)
- 화면 변경 없음. 결정 기록과 규칙을 고치지 않아 채점과 문서만 읽기는 하지 않는다
- 이 검사 뒤에 #72 가 기본 브랜치에 머지된 것을 봤다. 커밋한 뒤 합치고 다시 검사한다

### 2026-12-23 14:50 after 1. 테스트·검사 통과

커밋한 뒤 `origin/main` 의 #72 를 합쳤다 (충돌 없음). 합친 코드에서 `scripts/check.sh` 종료 코드 0: 화면 테스트 74 passed, 서버 테스트 45 passed (1 + 44), 건너뛴 테스트 0.

### 2026-12-23 14:50 after 2. 커밋 · 푸시 · PR

PR: https://github.com/timonPark/qara/pull/76
