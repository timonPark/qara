# #72 화면 테스트의 알림 확인을 한 곳으로 모으기

| 항목 | 값 |
|---|---|
| 이슈 | https://github.com/timonPark/qara/issues/72 |
| 브랜치 | issue/72-expect-alert |
| 이슈 카테고리 | REFACTOR |
| 시작 시간 | 2026-12-23 14:42 |
| 완료 시간 | |
| PR | https://github.com/timonPark/qara/pull/75 |

## 중단

| 중단 시간 | 중단 사유 | 재개 시간 |
|---|---|---|
| 2026-12-23 14:47 | PR 확인 대기 | 2026-12-23 14:48 |

## 이력

### 2026-12-23 14:43 before 5. 이슈 기록 생성 · 진행 표시

- 이슈 #72, 라벨 REFACTOR, 마일스톤 없음, 막는 이슈와 댓글 없음. 부모는 에픽 #70. `origin/main`(b56de94)에서 worktree 를 만들고 `scripts/setup.sh` 를 돌렸다. `git status --short` 는 비어 있었다.
- 프로젝트에서 #72 와 에픽 #70 을 In Progress 로 바꿨다.

### 2026-12-23 14:43 before 6. 브레인스토밍

- 지금: `getByRole("alert")` 로 알림을 찾는 곳이 일곱 파일 11곳이다 (`grep -rn "alert" web/e2e` 로 세었다). 이슈의 수와 같다.
- 이슈가 놓친 경우: 알림의 제목을 `getByText("로그인하지 못했어요")` 로 보는 곳이 3곳 더 있다 (`login-refusals.spec.ts`, `reset.spec.ts`, `secrets.spec.ts`). 이슈의 11곳에는 들지 않지만, "알림 확인이 모두 그것을 쓴다"에 맞춰 함께 바꾼다. 제목은 그대로이고, 그 글이 알림 안에 있는지까지 보게 된다. 고치는 파일은 일곱에서 아홉이 된다. PR 확인에서 알린다.
- 만들 것(내놓는 것): `expectAlert(page, title, todo?)`.
- 만들지 않을 것: 제품 코드, 칸 오류 확인, 새 테스트, 알림이 없는지 보는 것, 알림 안의 버튼을 누르는 것.
- 구현 방법: `web/e2e/signup-steps.ts` 의 `expectFieldError` 옆에 둔다. 화면마다 함께 쓰는 `heading` 도 거기 있고, 에픽이 이 이슈의 범위를 지금 있는 파일과 도우미로 정했다. 새 파일을 만드는 것은 버렸다.
- 결정 기록으로 남길 것과 새 용어는 없다. ADR 0001 과는 닿지 않는다.
- 완료 기준과 확인 수단:
  - 알림을 찾는 코드가 한 곳: `grep -rnE 'getByRole\("alert"|getByText\("[^"]*(못했어요|없어요)' web/e2e` 가 도우미 한 줄만 낸다
  - 화면 테스트 수와 확인하던 글이 그대로: 바꾸기 전과 바꾼 뒤의 테스트 목록과 변경의 차이를 비교한다
  - 모두 통과: `scripts/check.sh`
  - 알림의 제목과 할 일을 따로 바꾸면 실패: 화면 코드의 글을 하나씩 바꾸고 테스트를 돌린 뒤 되돌린다
- 사용자에게 여쭐 것 없음. 카테고리: REFACTOR. 테스트 코드의 구조만 바뀐다.

### 2026-12-23 14:43 before 7. 이슈 카테고리 확정

- REFACTOR. 이슈의 라벨과 같다.

### 2026-12-23 14:43 before 8. 과거 기록 확인

- `0009-login-logout.md`, `0010-reset-password.md` 가 고칠 화면 테스트를 만들었다. REFACTOR 기록은 없다. `mistakes.md` 의 항목 8(따로 깨뜨리기), 12(결과를 본 뒤 적기), 14(결과 줄을 모두 더하기)를 따른다.

### 2026-12-23 14:43 before 9. 플랜 작성

1. 바꾸기 전 `scripts/check.sh` 결과를 적는다 → 모두 통과
2. `expectAlert` 를 더하고 알림 확인을 모두 바꾼다 → 위의 grep, lint, typecheck
3. 제목 하나, 할 일 하나를 따로 바꿔 실패를 본다 → 실패 줄, 되돌린 뒤 `cmp`
4. `scripts/check.sh` → 테스트 수가 1번과 같음
- 적절함: 함수 하나를 더하고 부르는 곳만 바꾼다. 따로 모듈을 만들거나 선택 항목을 더하지 않는다.

### 2026-12-23 14:45 REFACTOR 1. 리팩토링

- 바꾸기 전 `scripts/check.sh` → 통과. 서버 테스트 45개(1 + 44), 화면 테스트 65개, 실패 0개, 건너뛴 테스트 0개.
- `web/e2e/signup-steps.ts` 에 `expectAlert` 를 더하고, `getByRole("alert")` 11곳(일곱 파일)과 `getByText` 3곳(세 파일)을 바꿨다. 고친 테스트 파일은 아홉이고 도우미 파일이 하나다. 제목과 할 일의 글은 모두 그대로 옮겼다.
- 알림을 찾는 grep 은 `signup-steps.ts` 의 한 줄만 낸다. `playwright test --list` 는 바꾸기 전과 뒤 모두 65개이고, 줄 번호를 빼면 목록이 같다.
- 일부러 깨뜨리기 (`login-form.tsx`, 하나씩 따로, 빌드 뒤 `login-refusals` 의 "같은 안내가 보인다"):
  - 제목을 "로그인이 안 됐어요"로 → `signup-steps.ts:29` 에서 실패. `toBeVisible() failed`, `element(s) not found`
  - 할 일을 "다시 확인해 주세요."로 → `signup-steps.ts:30` 에서 실패. `toContainText(expected) failed`, Expected substring "이메일이나 비밀번호가 맞지 않습니다."
  - 두 번 모두 복사해 둔 파일로 되돌리고 `cmp` 로 같은 것을 봤다.

### 2026-12-23 14:45 REFACTOR 2. 테스트·검사 통과

- 바꾼 뒤 `scripts/check.sh` → 통과. 서버 테스트 45개(1 + 44), 화면 테스트 65개, 실패 0개, 건너뛴 테스트 0개. 바꾸기 전과 같다.

### 2026-12-23 14:46 REFACTOR 3. 코드 리뷰

| 도구 | 모델 | 걸린 시간 |
|---|---|---|
| Claude Code 서브에이전트 | claude-opus-5-6 | 2분 이내 |

### 2026-12-23 14:46 REFACTOR 4. 리뷰 검증

| 지적한 도구 | 파일:줄 | 내용 | 판정 | 확인한 것 / 부적합 이유 |
|---|---|---|---|---|
| 서브에이전트 | 없음 | 지적 없음 | | |

### 2026-12-23 14:46 REFACTOR 5. 반영

- 반영할 지적 없음.

### 2026-12-23 14:46 after 1. 테스트·검사 통과

- 리뷰 뒤 다시 `scripts/check.sh` → 통과. 서버 테스트 45개(1 + 44), 화면 테스트 65개, 실패 0개, 건너뛴 테스트 0개. 바꾸기 전과 같다.
- 내놓는 것: `expectAlert` 가 `web/e2e/signup-steps.ts` 에 있다. 지우거나 이름을 바꾼 파일과 함수, 더한 결정 기록은 없다. 화면은 바뀌지 않았다. 워크플로우 문서를 고치지 않아 채점과 문서만 읽기는 하지 않는다.

### 2026-12-23 14:47 after 2. 커밋 · 푸시 · PR

- 커밋하고 푸시한 뒤 PR 을 만들었다: https://github.com/timonPark/qara/pull/75

### 2026-12-23 14:48 after 3. PR 확인

- 이슈가 세지 않은 3곳도 바꾼 것을 알렸다. 사용자: 네 머지해주세요
