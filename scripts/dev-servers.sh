#!/usr/bin/env bash
# 이 폴더의 qara(DB, 서버, 화면)를 켜고 끈다. 포트와 DB 는 이 폴더의 .env 를 따른다.
# 사용: scripts/dev-servers.sh start   꺼져 있는 것만 켠다
#       scripts/dev-servers.sh stop    이 스크립트가 이 폴더에서 켠 서버와 화면만 끈다 (DB 는 함께 쓰므로 두고)
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

# 번호가 다른 프로세스에 다시 쓰였을 수 있으므로 시작 시각까지 같아야 내가 켠 것이다.
started_at() { LC_ALL=C ps -o lstart= -p "$1" 2>/dev/null || true; }

is_running() {
  local file=".dev/$1.pid" pid started
  [[ -f "$file" ]] || return 1
  { read -r pid && read -r started; } <"$file" || return 1
  [[ -n "$started" && "$(started_at "$pid" | xargs)" == "$started" ]]
}

launch() {
  local name="$1" url="$2" pid
  shift 2
  nohup "$@" >".dev/$name.log" 2>&1 </dev/null &
  pid=$!
  printf '%s\n%s\n' "$pid" "$(started_at "$pid" | xargs)" >".dev/$name.pid"
  for ((i = 0; i < 150; i++)); do
    is_running "$name" || break
    curl -s -o /dev/null --max-time 10 "$url" && is_running "$name" && return
    sleep 0.2
  done
  tail -20 ".dev/$name.log" >&2
  stop_one "$name"
  die "$name 를 켜지 못했다. 포트가 쓰이고 있는지 .env 를 확인한다"
}

stop_one() {
  local name="$1" pid
  if is_running "$name"; then
    read -r pid <".dev/$name.pid"
    kill "$pid"
    for ((i = 0; i < 50; i++)); do
      is_running "$name" || break
      sleep 0.1
    done
    ! is_running "$name" || die "$name (프로세스 $pid)가 꺼지지 않는다"
    echo "$name 를 껐다"
  fi
  rm -f ".dev/$name.pid"
}

case "${1:-}" in
  start)
    load_env
    [[ -d web/node_modules ]] || die "scripts/setup.sh 를 먼저 실행한다"
    mkdir -p .dev
    start_db
    if ! is_running server; then
      (cd server && cargo build --locked --quiet)
      server/target/debug/qara-server migrate
      launch server "http://127.0.0.1:$SERVER_PORT/health" server/target/debug/qara-server
    fi
    if ! is_running web; then
      launch web "http://127.0.0.1:$WEB_PORT/" \
        node web/node_modules/next/dist/bin/next dev web -H 127.0.0.1 -p "$WEB_PORT"
    fi
    echo "qara 를 켰다: http://127.0.0.1:$WEB_PORT (로그: .dev/)"
    ;;
  stop)
    stop_one web
    stop_one server
    ;;
  *) die "사용: scripts/dev-servers.sh start|stop" ;;
esac
