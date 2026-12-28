#!/usr/bin/env bash
# 이 폴더에서 qara 를 켜고 검사할 준비를 한다. 여러 번 돌려도 된다.
# .env 가 없으면 만든다. 원래 폴더는 .env.example 그대로, worktree 는 자기 포트와 자기 DB 를 정해 적는다.
# 사용: scripts/setup.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
. scripts/shared-libs.sh

command -v cargo >/dev/null || die "Rust 가 없다. https://rustup.rs 의 방법으로 설치한다"

port_taken() { lsof -nP -iTCP:"$1" -sTCP:LISTEN >/dev/null 2>&1; }

# 다른 작업 폴더의 .env 가 이미 정한 포트인가. 그 폴더의 qara 가 꺼져 있어도 피한다.
port_reserved() {
  local dir
  while IFS= read -r dir; do
    [[ -f "$dir/.env" ]] && grep -qE "^(SERVER|WEB)_PORT=$1\$" "$dir/.env" && return 0
  done < <(git worktree list --porcelain | sed -n 's/^worktree //p')
  return 1
}

write_worktree_env() {
  local port name secret_key
  # DB 이름은 폴더 이름에서 만든다. PostgreSQL 의 이름 한도(63자) 안에서 폴더마다 달라야 한다.
  name="$(basename "$ROOT" | tr '[:upper:]' '[:lower:]' | tr -c 'a-z0-9\n' '_' | cut -c1-40)"
  name="${name}_$(printf '%s' "$ROOT" | cksum | cut -d' ' -f1)"
  secret_key="$(openssl rand -base64 32)" || die "openssl 이 없다"
  for ((port = 8310; port < 8500; port += 2)); do
    if ! port_reserved "$port" && ! port_reserved "$((port + 1))" &&
      ! port_taken "$port" && ! port_taken "$((port + 1))"; then
      cat >.env <<ENV
SERVER_PORT=$port
WEB_PORT=$((port + 1))
DATABASE_URL=postgres://qara:qara@127.0.0.1:54330/$name
TEST_DATABASE_URL=postgres://qara:qara@127.0.0.1:54330/${name}_test
QARA_SECRET_KEY=$secret_key
QARA_AI=fake
ENV
      return
    fi
  done
  die "8310~8499 에 비어 있는 포트 한 쌍이 없다"
}

common_dir="$(cd "$(git rev-parse --git-common-dir)" && pwd -P)"
is_worktree() { [[ "$(cd "$(git rev-parse --git-dir)" && pwd -P)" != "$common_dir" ]]; }

if [[ ! -f .env ]]; then
  if ! is_worktree; then
    cp .env.example .env
  else
    # 두 worktree 를 동시에 준비해도 같은 포트를 고르지 않게 한 번에 하나만 정한다.
    lock="$common_dir/qara-setup.lock"
    for ((i = 0; ; i++)); do
      mkdir "$lock" 2>/dev/null && break
      ((i < 100)) || die "다른 준비가 끝나지 않는다. 돌고 있는 것이 없으면 지운다: $lock"
      sleep 0.1
    done
    trap 'rmdir "$lock"' EXIT
    write_worktree_env
    rmdir "$lock"
    trap - EXIT
  fi
fi

load_env
test_db="$(db_name "$TEST_DATABASE_URL")"
[[ "$test_db" == *_test ]] || die "TEST_DATABASE_URL 의 DB 이름은 _test 로 끝나야 한다: $test_db"
start_db
create_db "$(db_name "$DATABASE_URL")"
create_db "$test_db"

# worktree 는 라이브러리를 원본에서 복제해 온다. 받지 못하면 여기서 설치하고 빌드한다. 이미 있는 것은 그대로 쓴다.
prepare_web() {
  if ! is_worktree || ! has_web_libs; then
    install_web || return 1
  fi
  (cd web && npx playwright install chromium)
}
install_web() {
  if is_worktree; then
    rm -rf web/node_modules
    take_libs web web/node_modules && return
  fi
  (cd web && npm ci --no-fund --no-audit) && mark_web_libs web/node_modules from_here
}
prepare_web &
web=$!
if is_worktree && [[ ! -e server/target ]]; then
  take_libs server server/target || echo "라이브러리를 이 폴더에서 빌드한다"
fi
(cd server && cargo run --locked --quiet -- migrate) || die "서버를 준비하지 못했다"
(cd server && DATABASE_URL="$TEST_DATABASE_URL" cargo run --locked --quiet -- migrate) ||
  die "테스트 DB 에 표를 만들지 못했다: $test_db"
wait "$web" || die "화면을 준비하지 못했다"
echo "준비했다. 서버 $SERVER_PORT, 화면 $WEB_PORT, DB $(db_name "$DATABASE_URL")"
