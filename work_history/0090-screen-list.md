# #90 화면 목록 하나로 공통 테스트 돌리기

| 항목 | 값 |
|---|---|
| 이슈 | https://github.com/timonPark/qara/issues/90 |
| 브랜치 | issue/90-screen-list |
| 이슈 카테고리 | REFACTOR |
| 시작 시간 | 2026-12-24 16:37 |
| 완료 시간 | |
| PR | https://github.com/timonPark/qara/pull/92 |

## 중단

| 중단 시간 | 중단 사유 | 재개 시간 |
|---|---|---|
| 2026-12-24 16:49 | PR 확인 | |

## 이력

### 2026-12-24 16:37 before 5. 이슈 기록 생성 · 진행 표시

- 1~2: 이슈 #90, 라벨 REFACTOR, 마일스톤 M2, 막는 이슈와 댓글 없음.
- 3~4: `origin/main`(eb5300e)에서 worktree 와 브랜치를 만들고 `scripts/setup.sh` 를 돌렸다(종료 코드 0). 서버 8312, 화면 8313. `git status --short` 는 비어 있었다.
- 5: 프로젝트에서 #90 과 에픽 #88 을 In Progress 로 표시했다.

### 2026-12-24 16:37 before 6. 브레인스토밍

읽은 것: 이슈와 에픽 #88, `docs/qara-TRD.md` 의 "화면" 표, `connection.spec.ts`, `fake-axum.spec.ts`, `login.spec.ts`, `ai-settings.spec.ts`, `fixtures.ts`. 여쭐 것이 없다.

만들 것(내놓는 것): `web/e2e/screens.ts` 의 `SCREENS`. 한 줄은 `{ path, visitor }`, `visitor` 는 `"logged-in"` 또는 `"logged-out"`.

방법: 있던 세 파일의 반복문이 이 목록을 돌게 한다. 로그인하지 않은 채 여는 두 테스트(`/`, `/settings/ai`)는 `login.spec.ts` 의 반복문 하나로 모은다. 공통 테스트를 새 파일 하나로 모두 옮기는 방법은 버렸다. 파일마다 필요한 준비(꺼진 서버, 가짜 Axum)가 달라 옮길 까닭이 없다.

만들지 않을 것: 이슈의 "범위 밖" 그대로.

완료 기준: 이슈 그대로. 확인 수단: 화면 테스트, 화면 코드를 잠시 깨뜨려 보기, 확인용 서버. 모두 직접 할 수 있다. 화면 변경 없음.

이슈 카테고리: REFACTOR. 제품의 동작을 바꾸지 않고 테스트의 되풀이를 모은다.

### 2026-12-24 16:37 before 7. 이슈 카테고리 확정

- REFACTOR. 이슈의 라벨과 같다.

### 2026-12-24 16:37 before 8. 과거 기록 확인

- `0013-ai-settings.md`(AI 설정 화면을 만들며 두 목록을 고치지 않음), `0008`~`0010` 의 기록(화면을 더할 때마다 목록을 고침).

### 2026-12-24 16:37 before 9. 플랜 작성

1. 바꾸기 전 결과를 적는다. #89 의 worktree 와 같은 커밋(eb5300e)이라 거기서 돌린 것을 쓴다.
2. `SCREENS` 를 만들고 `connection.spec.ts`, `fake-axum.spec.ts`, `login.spec.ts` 가 돌게 한다. `ai-settings.spec.ts` 의 같은 테스트를 지운다.
3. `/settings/ai` 의 새 테스트마다 화면 코드를 깨뜨려 실패를 보고 되돌린다.
4. 확인용 서버로 이슈의 확인 방법을 본다.
- 판단: 적절. 목록 하나와 반복문뿐이다.

### 2026-12-24 16:45 REFACTOR 1. 리팩토링

- 바꾸기 전(eb5300e, #89 의 worktree 에서 돌린 같은 커밋) `scripts/check.sh`: 종료 코드 0. 서버 164 통과(단위 1, HTTP 163), 5 ignored(진짜 CLI 용), 화면 142 통과.
- `web/e2e/screens.ts` 의 `SCREENS` 를 만들고 `connection.spec.ts`, `fake-axum.spec.ts`, `login.spec.ts` 가 돌게 했다. 로그인하지 않은 채 여는 두 테스트는 `login.spec.ts` 의 반복문 하나가 됐다.
- `/settings/ai` 의 새 테스트 셋은 처음부터 통과했다. 화면은 규칙대로 동작하고 있었다.
- 깨뜨려 보기(되돌린 뒤 `cmp` 같음): 그 화면이 알 수 없을 때 로그인 화면으로 보내게 하자 서버 꺼짐, DB 꺼짐, 알 수 없음의 `/settings/ai` 셋만 실패했다(`Received: .../login`). 로그인하지 않아도 화면을 보이게 하자 `/settings/ai` 하나만 실패했다.

### 2026-12-24 16:45 REFACTOR 2. 테스트·검사 통과

`scripts/check.sh` 종료 코드 0. 바꾸기 전과 견주면 서버 164 → 164 통과, 5 → 5 ignored, 화면 142 → 145 통과(`/settings/ai` 의 새 테스트 셋). ignored 는 진짜 CLI 를 부르는 서버 테스트이고 이번 변경은 화면 테스트뿐이라 돌리지 않았다.

### 2026-12-24 16:48 REFACTOR 3. 코드 리뷰

| 도구 | 모델 | 걸린 시간 |
|---|---|---|
| Claude Code 서브에이전트 | Claude Opus 5.6 (세션의 모델을 물려받음) | 36초 |

지적 없음.

### 2026-12-24 16:48 REFACTOR 4. 리뷰 검증

지적이 없어 검증할 것이 없다.

### 2026-12-24 16:48 REFACTOR 5. 반영

없음.

### 2026-12-24 16:48 after 1. 테스트·검사 통과

- 리뷰 뒤에 바뀐 코드가 없어 REFACTOR 2 의 결과 그대로다: `scripts/check.sh` 종료 코드 0, 서버 164 → 164 통과, 5 ignored(진짜 CLI 용, 이번 변경과 닿지 않음), 화면 142 → 145 통과.
- 내놓는 것: `SCREENS` 가 있고 모양은 이슈와 같다.
- 확인 방법: 확인용 서버에서 새 계정으로 AI 설정을 열고 서버만 끈 뒤 새로 고쳤다. `/settings/ai` 에 머물며 "서버에 연결하지 못했어요"와 켜는 방법이 보였다. 확인용 계정은 지웠다.
- 화면 변경 없음. 워크플로우 문서나 규칙을 고치지 않아 채점과 문서만 읽기는 하지 않는다.

### 2026-12-24 16:49 after 2. 커밋 · 푸시 · PR

PR: https://github.com/timonPark/qara/pull/92
