#!/usr/bin/env bash
# scripts/setup.sh 가 라이브러리의 원본을 만들고 복제하는 것의 테스트.
# 임시 저장소에서 가짜 cargo, rustc, npm, docker 로 돌린다. 진짜 빌드, DB, 이 저장소의 원본은 건드리지 않는다.
# 실행 (저장소 루트에서): scripts/tests/setup.test.sh
set -u

SCRIPTS="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$TMP"' EXIT
passed=0
failed=0

check() {
  if eval "$2"; then
    passed=$((passed + 1))
  else
    failed=$((failed + 1))
    echo "FAIL: $1" >&2
  fi
}

# 가짜 명령은 lib.sh 가 PATH 의 맨 앞에 두는 $HOME/.cargo/bin 에 둔다.
export HOME="$TMP/home" FAKE_LOG="$TMP/log" FAKE_RUST=1
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
BIN="$HOME/.cargo/bin"
mkdir -p "$BIN"

fake() { cat >"$BIN/$1" && chmod +x "$BIN/$1"; }

# 라이브러리는 lock 마다 파일 하나, 우리 코드는 own 이다. 없는 라이브러리만 "컴파일"하고 적는다.
fake cargo <<'EOS'
#!/usr/bin/env bash
if [[ "$1" == clean ]]; then rm -f target/own; exit; fi
if [[ "$*" == *" migrate" ]]; then
  [[ "${DATABASE_URL##*/}" != "${FAKE_BROKEN_DB:-}" ]] || exit 1
  echo "${DATABASE_URL##*/}" >>"$FAKE_LOG.migrated"
fi
lib="target/lib-$(git hash-object Cargo.lock)"
mkdir -p target
[[ -f "$lib" ]] || { sleep "${FAKE_SLOW:-0}"; echo "cargo libs $PWD" >>"$FAKE_LOG"; : >"$lib"; }
[[ -f target/own ]] || { echo "cargo own $PWD" >>"$FAKE_LOG"; cp src.rs target/own; }
EOS
fake rustc <<'EOS'
#!/usr/bin/env bash
echo "rustc $FAKE_RUST"
EOS
fake npm <<'EOS'
#!/usr/bin/env bash
echo "npm $1 $PWD" >>"$FAKE_LOG"
eval "${FAKE_DURING_INSTALL:-}"
rm -rf node_modules && mkdir node_modules && cp package-lock.json node_modules/installed
EOS
for name in npx docker; do printf '#!/bin/sh\n' | fake "$name"; done
printf '#!/bin/sh\nexit 1\n' | fake lsof

# new_repo <이름>: 원래 폴더 $TMP/<이름>/main 과 그 origin/main 을 만든다.
new_repo() {
  REPO="$TMP/$1/main"
  LIBS="$REPO/.git/qara-libs"
  mkdir -p "$REPO/server" "$REPO/web" && cd "$REPO" || exit 1
  cp -R "$SCRIPTS" scripts
  printf '.env\n/server/target/\n/web/node_modules/\n' >.gitignore
  printf 'DATABASE_URL=postgres://h/a\nTEST_DATABASE_URL=postgres://h/a_test\nSERVER_PORT=1\nWEB_PORT=2\n' >.env.example
  echo v1 >server/Cargo.lock; echo toml >server/Cargo.toml; echo main >server/src.rs
  echo v1 >web/package-lock.json; echo '{}' >web/package.json
  git init -q -b main && git config user.name t && git config user.email t@t
  commit_main
}
commit_main() { git -C "$REPO" add -A && git -C "$REPO" commit -qm x && git -C "$REPO" update-ref refs/remotes/origin/main main; }
# worktree <이름>: origin/main 에서 worktree 를 만들고 그 경로를 W 에 둔다.
worktree() { W="$(dirname "$REPO")/$1"; git -C "$REPO" worktree add -q --detach "$W" origin/main; }
# setup <폴더>: 그 폴더를 준비한다. OUT, CODE, LOG(이번에 돈 빌드와 설치)를 채운다.
setup() { : >"$FAKE_LOG"; OUT=$("$1/scripts/setup.sh" 2>&1); CODE=$?; LOG=$(cat "$FAKE_LOG"); }

# A. 원본이 없으면 만들고, 다음 worktree 는 그것을 쓴다
new_repo a
worktree one; setup "$W"
check "원본 없음: 성공한다" '[[ $CODE -eq 0 ]]'
check "원본 없음: 우리 코드가 없는 원본이 생긴다" '[[ -d "$LIBS/server/files" && ! -e "$LIBS/server/files/own" && -f "$LIBS/web/files/installed" ]]'
worktree two; echo two >"$W/server/src.rs"; setup "$W"
check "원본 있음: 라이브러리를 컴파일하거나 설치하지 않고 우리 코드만 빌드한다" '[[ $CODE -eq 0 && "$LOG" == "cargo own $W/server" ]]'
check "원본 있음: 자기 코드로 빌드하고 라이브러리가 있다" '[[ "$(cat "$W/server/target/own")" == two && -f "$W/web/node_modules/installed" ]]'

# B. origin/main 의 라이브러리나 Rust 의 버전이 바뀌면 원본을 새로 만든다. 바뀐 쪽만 만든다
new_repo b
worktree one; setup "$W"
echo v2 >"$REPO/web/package-lock.json"; commit_main
worktree two; setup "$W"
check "낡은 화면 원본: 새로 만들어 그것을 준다" "[[ \$CODE -eq 0 && \"\$(cat \"\$LIBS/web/files/installed\" \"\$W/web/node_modules/installed\" | tr -d \"\\n\")\" == v2v2 ]]"
check "낡은 화면 원본: 서버 라이브러리는 다시 컴파일하지 않는다" "[[ \"\$LOG\" != *\"cargo libs\"* ]]"
echo v2 >"$REPO/server/Cargo.lock"; commit_main
worktree three; setup "$W"
check "낡은 서버 원본: 원본에서 한 번만 컴파일한다" "[[ \$CODE -eq 0 && \$(grep -c \"cargo libs\" <<<\"\$LOG\") -eq 1 && \"\$LOG\" == *\"cargo libs \$LIBS/\"* && \"\$LOG\" != *npm* ]]"
FAKE_RUST=2
worktree four; setup "$W"
check "Rust 가 바뀜: 서버 원본을 새로 만든다" "[[ \"\$LOG\" == *\"cargo libs \$LIBS/\"* ]]"
FAKE_RUST=1

# C. 이슈 브랜치의 lock 이 원본과 다르면 자기 버전을 쓰고 원본은 그대로다
new_repo c
worktree one; setup "$W"
before="$(cd "$LIBS" && find server web -type f -exec cksum {} + | sort)"
worktree two; echo mine | tee "$W/web/package-lock.json" >"$W/server/Cargo.lock"; setup "$W"
check "lock 이 다름: 자기 버전을 쓴다" '[[ $CODE -eq 0 && "$(cat "$W/web/node_modules/installed")" == mine && -f "$W/server/target/lib-$(git hash-object "$W/server/Cargo.lock")" ]]'
check "lock 이 다름: 원본은 바뀌지 않는다" '[[ "$(cd "$LIBS" && find server web -type f -exec cksum {} + | sort)" == "$before" ]]'

# D. 공간을 함께 쓰는 복사를 할 수 없으면 지금처럼 설치하고 빌드한다. 보통 복사로 바꿔 하지 않는다
new_repo d
worktree one; setup "$W"
printf '#!/bin/sh\nmkdir -p "$3" 2>/dev/null; exit 1\n' | fake cp
sed -i.bak 's/cp src.rs target\/own/cat src.rs >target\/own/' "$BIN/cargo"; sed -i.bak 's/cp package-lock.json node_modules\/installed/cat package-lock.json >node_modules\/installed/' "$BIN/npm"
worktree two; setup "$W"
check "복사가 실패함: 이 폴더에서 설치하고 빌드한다" '[[ $CODE -eq 0 && "$LOG" == *"cargo libs $W/server"* && "$LOG" == *"npm ci $W/web"* ]]'
check "복사가 실패함: 반쯤 복사한 것을 남기지 않는다" '[[ -z "$(ls -d "$LIBS"/*.copy 2>/dev/null)" && -z "$(git -C "$W" status --short)" ]]'
rm "$BIN/cp"
printf '#!/bin/sh\necho "/dev/other on / (hfs, local)"\n' | fake mount
worktree three; setup "$W"
check "복제가 안 되는 파일 시스템: 이 폴더에서 설치하고 빌드한다" '[[ $CODE -eq 0 && "$LOG" == *"cargo libs $W/server"* && "$LOG" == *"npm ci $W/web"* ]]'
rm "$BIN/mount"

# E. 두 worktree 를 동시에 준비해도 원본은 한 번만 만들고 둘 다 성공한다. 죽은 준비가 막지 않는다
new_repo e
worktree one; first="$W"; worktree two; second="$W"
: >"$FAKE_LOG"
FAKE_SLOW=1 "$first/scripts/setup.sh" >/dev/null 2>&1 & one=$!
FAKE_SLOW=1 "$second/scripts/setup.sh" >/dev/null 2>&1 & two=$!
wait "$one"; codes=$?; wait "$two"; codes="$codes $?"
check "동시에 준비: 둘 다 성공한다" '[[ "$codes" == "0 0" && -d "$first/server/target" && -d "$second/server/target" && -d "$first/web/node_modules" && -d "$second/web/node_modules" ]]'
check "동시에 준비: 라이브러리는 한 번만 컴파일하고 설치한다" '[[ $(grep -c "cargo libs" "$FAKE_LOG") -eq 1 && $(grep -c "^npm" "$FAKE_LOG") -eq 1 ]]'
new_repo f
worktree one
FAKE_SLOW=3 "$W/scripts/setup.sh" >/dev/null 2>&1 & killed=$!
sleep 1.5; kill -9 "$killed"; wait "$killed" 2>/dev/null
rm -rf "$W/.env"; worktree two; setup "$W"
check "만들다 죽은 뒤: 다음 준비가 원본을 끝까지 만들어 쓴다" '[[ $CODE -eq 0 && -d "$LIBS/server/files" && ! -e "$LIBS/server.new" && -d "$W/server/target" ]]'

contents() { (cd "$W" && find .env server/target web/node_modules -type f -exec cksum {} + | sort); }

# F. 이미 준비한 worktree 에서 다시 돌리면 .env 와 빌드한 것이 그대로다
new_repo g
worktree one; echo mine >"$W/server/src.rs"; setup "$W"
echo kept >"$W/web/node_modules/kept"
prepared="$(contents)"
setup "$W"
check "다시 돌림: 성공하고 아무것도 빌드하거나 설치하지 않는다" '[[ $CODE -eq 0 && -z "$LOG" ]]'
check "다시 돌림: .env 와 빌드한 것, 설치한 것이 그대로다" '[[ "$(contents)" == "$prepared" ]]'
echo v3 >"$W/web/package-lock.json"; setup "$W"
check "이슈에서 lock 을 바꾸고 다시 돌림: 바뀐 버전을 설치한다" '[[ $CODE -eq 0 && "$(cat "$W/web/node_modules/installed")" == v3 && ! -e "$W/web/node_modules/kept" ]]'

# G. 원래 폴더는 지금처럼 설치하고 빌드한다. worktree 를 준비해도 원래 폴더는 바뀌지 않는다
new_repo h
setup "$REPO"
check "원래 폴더: 여기서 설치하고 빌드하고 원본을 만들지 않는다" '[[ $CODE -eq 0 && "$LOG" == *"cargo libs $REPO/server"* && "$LOG" == *"npm ci $REPO/web"* && ! -e "$LIBS" ]]'
W="$REPO"; original="$(contents; git -C "$REPO" status --short --branch)"
worktree one; setup "$W"
check "worktree 를 준비해도 원래 폴더는 그대로다" '[[ $CODE -eq 0 && "$(W="$REPO"; contents; git -C "$REPO" status --short --branch)" == "$original" ]]'

# H. 원본을 만드는 동안 다른 세션이 origin/main 을 새로 받아도 버전을 잘못 적지 않는다
new_repo i
worktree one
echo v2 >"$REPO/web/package-lock.json"; commit_main
git -C "$REPO" update-ref refs/remotes/origin/main main~1
export FAKE_DURING_INSTALL="git -C $REPO update-ref refs/remotes/origin/main main"
setup "$W"
unset FAKE_DURING_INSTALL
worktree two; setup "$W"
check "만드는 동안 origin/main 이 바뀜: 다음 worktree 는 맞는 버전을 받는다" '[[ $CODE -eq 0 && "$(cat "$W/web/node_modules/installed")" == v2 ]]'

# I. 준비를 마치면 테스트 DB 에도 표가 있다
new_repo j
rm -f "$FAKE_LOG.migrated"
setup "$REPO"
check "준비: 개발 DB 와 테스트 DB 에 모두 마이그레이션을 적용한다" '[[ $CODE -eq 0 && "$(cat "$FAKE_LOG.migrated")" == $'"'a\\na_test'"' ]]'

export FAKE_BROKEN_DB=a_test
setup "$REPO"
unset FAKE_BROKEN_DB
check "테스트 DB 에 적용하지 못함: 실패하고 테스트 DB 라고 알린다" '[[ $CODE -ne 0 && "$OUT" == *"테스트 DB"*a_test* ]]'

new_repo k
sed "s/a_test/mine/" .env.example >.env
rm -f "$FAKE_LOG.migrated"
setup "$REPO"
check "테스트 DB 의 이름이 _test 로 끝나지 않음: 표를 만들지 않고 실패한다" '[[ $CODE -ne 0 && "$OUT" == *mine* && ! -e "$FAKE_LOG.migrated" ]]'

echo "$passed passed, $failed failed"
[[ $failed -eq 0 ]]
