# setup.sh, check.sh, dev-servers.sh 가 함께 쓴다. 직접 실행하지 않는다.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"
export NEXT_TELEMETRY_DISABLED=1 # 사용 정보를 밖으로 보내지 않는다

die() {
  echo "$*" >&2
  exit 1
}

load_env() {
  [[ -f .env ]] || die ".env 가 없다. scripts/setup.sh 를 먼저 실행한다"
  set -a
  # shellcheck disable=SC1091
  . ./.env
  set +a
}

start_db() {
  docker compose up -d --wait >/dev/null 2>&1 || docker compose up -d --wait
}

db_name() { echo "${1##*/}"; }

psql_admin() {
  docker compose exec -T db psql -v ON_ERROR_STOP=1 -qAt -U qara -d postgres "$@"
}

create_db() {
  local name="$1"
  [[ "$name" =~ ^[a-z0-9_]+$ ]] || die "DB 이름에는 영문 소문자, 숫자, _ 만 쓴다: $name"
  if [[ -z "$(psql_admin -c "SELECT 1 FROM pg_database WHERE datname = '$name'")" ]]; then
    psql_admin -c "CREATE DATABASE $name"
  fi
}
