# #84 저장소 설정에서 pkill 과 killall 을 거부하기

| 항목 | 값 |
|---|---|
| 이슈 | https://github.com/timonPark/qara/issues/84 |
| 브랜치 | issue/84-deny-pkill |
| 이슈 카테고리 | CHORE |
| 시작 시간 | 2026-12-24 06:24 |
| 완료 시간 | |
| PR | https://github.com/timonPark/qara/pull/85 |

## 중단

| 중단 시간 | 중단 사유 | 재개 시간 |
|---|---|---|
| 2026-12-24 06:33 | PR 확인 대기 (#85) | 2026-12-24 07:53 |

## 이력

### 2026-12-24 06:24 before 1. 이슈 식별자 받기

84. 회고(#16) 제안 셋 가운데 사용자가 적절한 것만 등록해 바로 진행하라고 했다.

### 2026-12-24 06:24 before 2. 이슈 읽기

CHORE, 에픽 #83, 마일스톤 없음, 막는 이슈 없음, 댓글 없음.

### 2026-12-24 06:24 before 3. 브랜치 생성

issue/84-deny-pkill

### 2026-12-24 06:24 before 4. worktree 로 들어가기

`scripts/setup.sh` 성공(서버 8312, 화면 8313). `git status --short` 비어 있음.

### 2026-12-24 06:24 before 5. 이슈 기록 생성 · 진행 표시

#84 와 에픽 #83 을 In Progress 로 표시했다.

### 2026-12-24 06:24 before 6. 브레인스토밍

- 만들 것(내놓는 것): 저장소의 프로젝트 설정 `.claude/settings.json`. `permissions.deny` 에 `Bash(pkill *)`, `Bash(killall *)`.
- 만들지 않을 것: 훅, 사용자의 개인 설정, 워크플로우 문서. 절대 경로나 `bash -c` 로 부른 것은 막지 못한다(공식 문서).
- 완료 기준: 이슈의 다섯 가지 그대로.
- 확인 수단: 이 세션을 worktree 로 옮겨 설정이 걸린 상태에서 직접 명령을 돌린다. 이름은 없는 프로세스(`qara-no-such-process`)만 쓰고, `kill` 은 직접 띄운 `sleep` 의 번호로 본다.
- 저장소가 `pkill`, `killall` 을 쓰는 곳은 없다(`git grep`, scripts, web/e2e, server/tests, docs).
- 여쭐 것, 결정 기록, 용어: 없음.

### 2026-12-24 06:24 before 7. 이슈 카테고리 확정

CHORE. 설정 파일 하나다.

### 2026-12-24 06:24 before 8. 과거 기록 확인

0016-claude-code-subscription.md (사고와 제안). `settings.json` 을 다룬 다른 기록은 0013 의 제안뿐이고 만들지는 않았다.

### 2026-12-24 06:24 before 9. 플랜 작성

1. 설정이 없을 때 없는 이름으로 `pkill`, `killall` 이 도는 것을 본다
2. `.claude/settings.json` 을 만든다
3. 같은 명령과 이어 쓴 명령이 거부되고 `kill` 은 되는 것을 본다
- 판단: 적절. 규칙 두 줄이고, 훅이나 자동 테스트를 더하지 않는다.

### 2026-12-24 06:32 CHORE 1. 환경설정

`.claude/settings.json` 을 만들었다. Claude Code 2.1.354 로 확인했다.

- 설정을 넣기 전: 이 세션에서 없는 이름으로 `pkill`, `killall` 이 그대로 돌았다(종료 코드 1, 끝난 것 없음).
- 이미 켜져 있던 이 세션은 설정을 넣은 뒤에도 막지 않았다. worktree 를 나갔다 다시 들어가도 같았다. 그래서 새로 켠 Claude Code 로 보았다. 구독과 요금이 들지 않게, AI 대신 정해 둔 명령만 시키는 가짜 서버를 이 컴퓨터에 띄웠다.

| 어디서 | 명령 | 결과 |
|---|---|---|
| 설정이 없는 폴더 | `pkill -x qara-no-such-process; echo ran` | 돌았다 |
| 이 worktree | `pkill -x qara-no-such-process` | 거부 |
| 이 worktree | `killall qara-no-such-process` | 거부 |
| 이 worktree | `cd web && pkill -x qara-no-such-process; echo ran` | 거부 |
| 이 worktree, `bypassPermissions` | `pkill -x qara-no-such-process; echo ran` | 거부 |
| 이 worktree | `sleep 30 & p=$!; kill $p; echo killed-by-number` | 돌았다 |

### 2026-12-24 06:32 CHORE 2. 완료 확인

사용자가 직접 한 일이 없어 멈추지 않는다.

### 2026-12-24 06:32 after 1. 테스트·검사 통과

- `scripts/check.sh` → 종료 코드 0. 서버 테스트 120개(단위 1, HTTP 119), 화면 테스트 130개 통과. 건너뛴 것 2개는 진짜 `claude` 를 부르는 테스트이고 이번 변경과 상관없다.
- 내놓는 것(`.claude/settings.json`)이 있다. 화면 변경 없음. 워크플로우 문서나 규칙을 고치지 않아 채점과 문서만 읽기는 하지 않는다.

### 2026-12-24 06:33 after 2. 커밋 · 푸시 · PR

- PR: https://github.com/timonPark/qara/pull/85

### 2026-12-24 07:53 after 4. 추가 작업 또는 머지

- 사용자: 해당 이슈 핵심만 이야기해보세요. 세 줄로 다시 답했다.
- 사용자: 머지하세요. 승인. PR 에 다른 사람의 리뷰와 댓글은 없다.
