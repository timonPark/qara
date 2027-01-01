# #137 도중에 멈추는 CLI 테스트가 가끔 실패하는 것 고치기

| 항목 | 값 |
|---|---|
| 이슈 | https://github.com/timonPark/qara/issues/137 |
| 브랜치 | issue/137-cli-stop-test |
| 이슈 카테고리 | FIX |
| 시작 시간 | 2027-01-01 18:45 |
| 완료 시간 | |
| PR | https://github.com/timonPark/qara/pull/138 |

## 중단

| 중단 시간 | 중단 사유 | 재개 시간 |
|---|---|---|
| 2027-01-01 19:00 | PR 확인 대기 | 2027-01-01 19:24 |

## 이력

### 2027-01-01 18:47 before 1. 이슈 식별자 받기

#137.

### 2027-01-01 18:47 before 2. 이슈 읽기

라벨 FIX, 마일스톤 없음, 막는 이슈 없음, 댓글 없음, 부모 에픽 #135. 에픽 본문을 끝까지 읽었다.

### 2027-01-01 18:47 before 3. 브랜치 생성

`origin/main`(1eb99ad)에서 `issue/137-cli-stop-test` 를 `../qara-137-cli-stop-test` 에 만들었다.

### 2027-01-01 18:47 before 4. worktree 로 들어가기

`scripts/setup.sh` 가 끝까지 돌았다(서버 8316, 화면 8317). `git status --short` 에 나오는 것이 없었다.

### 2027-01-01 18:47 before 5. 이슈 기록 생성 · 진행 표시

기록을 만들고 #137 과 에픽 #135 를 In Progress 로 표시했다.

### 2027-01-01 18:47 before 6. 브레인스토밍

- 읽은 것: `server/tests/cli/fake-cli.sh`, `server/tests/api/` 의 `test_cli.rs`, `cli_answers.rs`, `claude_code.rs`, `server/src/ai/cli/process_group.rs`, `web/e2e/fake-cli.ts`, 기록 0097, 0127. 결정 기록 0001 은 화면 경로의 것이라 닿지 않는다.
- 되짚기: 가짜 CLI 가 다 적지 않은 실행을 테스트가 보지 않게 한다. 화면은 바뀌지 않는다.
- 이슈가 놓친 경우: `child` 에도 같은 틈이 있다. 파일이 생긴 뒤 번호가 적히기 전에 멈추면, 도우미가 빈 번호를 읽어 자식을 끝내지 않아도 통과한다. 에픽의 "빠지기 쉬운 경우" 4번이라 함께 고친다.
- 여쭐 것: 없음.
- 구현 방법: 가짜 CLI 가 `preparing/` 에서 다 적은 뒤 실행 폴더를 `runs/` 로 옮긴다. `child` 도 다른 이름으로 적은 뒤 바꾼다. 도우미는 그대로라, 옮긴 실행에 `args` 가 없으면 전처럼 실패한다. 버린 대안: 도우미가 `args` 없는 실행을 건너뛰기(끝내 적지 않아도 모른다), 더 기다리거나 다시 시도하기(에픽이 금한다).
- 만들 것(내놓는 것): 이슈에 "없음". 고친 가짜 CLI 뿐이다.
- 만들지 않을 것: 제품 코드, 화면 테스트의 도우미, 가끔 실패한 다른 테스트. 화면 테스트도 같은 가짜 CLI 파일을 쓰므로 그 실행 폴더도 다 적힌 채 나타난다.
- 완료 기준: 이슈의 여섯과 같다.
- 확인 수단: 가짜 CLI 에 `sleep 0.3` 을 잠시 넣기, `args` 를 적는 줄을 잠시 빼기, 끝내는 코드를 잠시 빼기, 전체 서버 테스트 10번. 모자란 것 없음.
- 이슈 카테고리: `FIX`. 가끔 실패하는 테스트를 고친다.

### 2027-01-01 18:47 before 7. 이슈 카테고리 확정

`FIX`. 이슈의 라벨과 같다.

### 2027-01-01 18:47 before 8. 과거 기록 확인

`0097-agy-stop-test.md` 가 같은 방법(잠시 늦춰 다시 일으키기)으로 비슷한 테스트를 고쳤다. `0127-stage-change.md` 의 "after 1 (바로잡음)"에 까닭이 있다.

### 2027-01-01 18:47 before 9. 플랜 작성

1. 폴더를 만든 뒤 `args` 를 적기까지를 늦춰, 고치기 전의 테스트가 언제나 실패하는지 본다.
2. 가짜 CLI 를 고치고, 똑같이 늦춘 채 통과하는지 본다.
3. `args` 를 적지 않을 때와 끝내는 코드를 뺐을 때 실패하는지 본다. 되돌린다.
4. `scripts/check.sh`, 코드 리뷰, 전체 서버 테스트 10번.

판단: 적절하다. 가짜 CLI 파일 하나만 바뀌고, 완료 기준마다 확인이 하나씩 있다.

### 2027-01-01 18:47 FIX 1. 버그 재현 대기

테스트로 재현하는 이슈라 멈추지 않았다. `mkdir -p "$run"` 바로 뒤에 `sleep 0.3` 을 넣고 `cargo test --test api cli_answers::stopping_ends` 를 5번 돌려 5번 모두 실패했다. 까닭이 맞다.

```
thread 'cli_answers::stopping_ends_the_cli_and_its_children' panicked at tests/api/test_cli.rs:165:40:
called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "No such file or directory" }
test result: FAILED. 0 passed; 1 failed
```

### 2027-01-01 18:47 FIX 2. 코드 수정

`server/tests/cli/fake-cli.sh` 만 고쳤다. 확인할 때마다 잠시 바꾼 것은 복사해 둔 파일로 되돌리고 `cmp` 로 같은지 봤다.

| 잠시 바꾼 것 | 결과 |
|---|---|
| 고친 가짜 CLI 에서 `args` 앞을 똑같이 0.3초 늦춤 | 5번 모두 통과 |
| `args` 를 적는 줄을 뺌 | `cli_answers` 와 `claude_code` 의 `stopping_ends_the_cli_and_its_children` 둘 다 `NotFound` 로 실패 |
| `process_group.rs` 가 아무것도 끝내지 않음 | 실패, "프로세스나 폴더가 남아 있다" |
| `process_group.rs` 가 CLI 만 끝내고 자식은 둠 | 실패, "프로세스나 폴더가 남아 있다" |
| 자식은 둔 채, 고치기 전 가짜 CLI 에서 `child` 의 번호를 0.3초 늦게 적음 | 통과 (잘못된 통과. `child` 의 틈) |
| 자식은 둔 채, 고친 가짜 CLI 에서 똑같이 늦춤 | 실패, "프로세스나 폴더가 남아 있다" |

### 2027-01-01 18:51 FIX 3. 테스트·검사 통과

리뷰 반영 전의 파일로 `scripts/check.sh` 를 돌려 모두 통과했다: 서버 278 통과(단위 2, api 276), 5 건너뜀, 화면 312 통과. 건너뛴 5 는 진짜 CLI 를 부르는 테스트라 에픽의 제약대로 돌리지 않는다.

### 2027-01-01 18:51 FIX 4. 코드 리뷰

| 도구 | 모델 | 걸린 시간 |
|---|---|---|
| Claude Code 서브에이전트 | Claude Opus 5.6 | 1분 13초 |

전체 검사가 도는 동안 함께 돌렸다.

### 2027-01-01 18:51 FIX 5. 리뷰 검증

| 지적한 도구 | 파일:줄 | 내용 | 판정 | 확인한 것 / 부적합 이유 |
|---|---|---|---|---|
| Claude Code | `server/tests/cli/fake-cli.sh:33` | 실행이 `env`, `find`, `cp` 까지 끝나야 보여, 100ms 만 기다린 뒤 "실행되지 않았다"를 보는 `never_erases_a_folder_that_the_id_does_not_name` 이 헐거워진다 | 적합 | `antigravity.rs` 의 그 테스트가 `sleep(100ms)` 뒤 `runs_with("conversations")` 가 빈 것을 본다 |
| Claude Code | `server/tests/cli/fake-cli.sh:24` | `a_silent_cli_times_out_and_is_ended` 는 500ms 안에 `child` 까지 적혀야 한다. `mv` 만큼 아주 조금 늦어진다 | 사실, 범위 밖 | 전부터 있던 한도이고 이슈가 다른 테스트를 범위 밖에 둔다. 잘못 통과하지는 않는다 |
| Claude Code | `work_history/0137-cli-stop-test.md:21` | before 1단계부터 FIX 2단계까지를 한꺼번에 적어 시각이 같다 | 사실, 고치지 않음 | 앞 항목은 고치지 않는 것이 규칙이다. 회고에 적는다 |

### 2027-01-01 18:51 FIX 6. 반영

`args` 를 적자마자 실행 폴더를 `runs/` 로 옮기고, 나머지는 옮긴 뒤에 적게 했다. 나머지를 읽는 테스트는 답이 끝났거나 `child` 가 생긴 뒤에 읽는다. 테스트를 더하지 않았다. 바뀐 파일로 다시 확인했다.

| 잠시 바꾼 것 | 결과 |
|---|---|
| `args` 앞을 0.3초 늦춤 | 5번 모두 통과 |
| `args` 를 적는 줄을 뺌 | 실패, `test_cli.rs:165` 의 `NotFound` |
| 아무것도 끝내지 않음 | 실패, "프로세스나 폴더가 남아 있다" |
| CLI 만 끝내고 자식은 둠 | 실패, "프로세스나 폴더가 남아 있다" |

### 2027-01-01 18:59 after 1. 테스트·검사 통과

- 전체 서버 테스트(`cargo test --locked`)를 10번 이어서 돌렸다. `cli_answers` 와 `claude_code` 의 `stopping_ends_the_cli_and_its_children` 은 10번 모두 통과했다. 시작할 때 부하는 25, 끝날 때 68(코어 11개)이었다.
- 10번 중 9번은 전부 통과(api 276 통과, 5 건너뜀)했고, 7번째는 다른 테스트 7개가 실패했다: `antigravity` 5개, `claude_code` 2개. 7개의 출력에 모두 DB 연결을 기다리다 시간이 넘은 오류(`PoolTimedOut`, "pool timed out while waiting for an open connection")가 있다. 여러 세션이 연결 한도 100 인 DB 하나를 함께 써서 생긴 것으로 보이나 확인하지 않았다. 이슈대로 고치지 않고 PR 확인에서 알린다.
- 그 뒤 `scripts/check.sh` 가 모두 통과했다: 서버 278 통과, 5 건너뜀, 화면 312 통과.
- 건너뛴 5 는 진짜 CLI 를 부르는 테스트라 에픽의 제약대로 돌리지 않았다. 이번에 바꾼 가짜 CLI 를 쓰지 않는다.
- 내놓는 것 없음. 지우거나 이름을 바꾼 함수, 더한 결정 기록, 고친 워크플로우 문서 없음. 화면 변경 없음.

### 2027-01-01 19:00 after 2. 커밋 · 푸시 · PR

https://github.com/timonPark/qara/pull/138

### 2027-01-01 19:24 after 4. 추가 작업 또는 머지

- 사용자: "시연 필요한가요?" 화면이 바뀌지 않아 필요 없다고 답했다.
- 수정 요청 없이 머지를 승인받았다("네 머지해주세요"). DB 연결 시간 초과는 이슈로 등록하고, 0.5초 한도는 그대로 둔다.
