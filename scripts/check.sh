#!/usr/bin/env bash
# 서버와 화면의 검사와 테스트를 모두 돌린다. 하나라도 실패하면 실패로 끝난다.
# 사용: scripts/check.sh
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
load_env
start_db

# 테스트 DB 는 매번 비우고 시작한다. 이름이 _test 로 끝나는 것만 지운다.
test_db="$(db_name "$TEST_DATABASE_URL")"
[[ "$test_db" == *_test ]] || die "TEST_DATABASE_URL 의 DB 이름은 _test 로 끝나야 한다: $test_db"
create_db "$test_db"
psql_admin -c "DROP DATABASE $test_db WITH (FORCE)"
create_db "$test_db"

logs="$(mktemp -d)"
trap 'rm -rf "$logs"' EXIT

# 서로 기대지 않는 서버 검사와 화면 검사는 동시에 돌린다.
(
  set -e
  cd server
  cargo fmt --check
  cargo clippy --locked --all-targets -- -D warnings
  cargo build --locked
  cargo test --locked
) >"$logs/server" 2>&1 &
server=$!
(
  set -e
  cd web
  # 앞서 돌린 타입 검사(첫째)와 빌드(둘째)가 남긴 결과에 기대지 않는다. 틀린 결과가 남으면 바꾸지 않은 파일에서 오류가 나온다.
  rm -f tsconfig.tsbuildinfo .next/cache/.tsbuildinfo
  npm run lint
  npm run typecheck
  npm run build
) >"$logs/web" 2>&1 &
web=$!

failed=0
wait "$server" || failed=1
wait "$web" || failed=1
cat "$logs/server" "$logs/web"
((failed == 0)) || die "검사가 실패했다"

# 화면 테스트는 위에서 빌드한 서버와 화면을 쓰고, 서버 테스트와 같은 DB 를 쓰므로 뒤에 돌린다.
(cd web && npm run e2e)
echo "모두 통과했다"
