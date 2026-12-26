# 라이브러리의 원본 한 벌을 만들고, 디스크 공간을 함께 쓰는 복사로 worktree 에 준다.
# setup.sh 가 lib.sh 다음에 읽는다. 직접 실행하지 않는다. 설명은 docs/development.md 의 "작업 폴더(worktree)".
#   $LIBS/server/files  server/target 의 원본. 라이브러리만 있고 우리 코드는 없다
#   $LIBS/web/files     web/node_modules 의 원본
#   $LIBS/<이름>/version  원본을 만든 lock 과 도구의 버전
LIBS="$(cd "$(git rev-parse --git-common-dir)" && pwd -P)/qara-libs"

# take_libs <server|web> <받을 폴더>: 원본을 복제해 온다. 못 하면 받을 폴더를 만들지 않고 실패한다.
take_libs() (
  # 만드는 동안 다른 세션이 origin/main 을 새로 받아도 한 커밋만 본다.
  MAIN="$(git rev-parse --verify --quiet origin/main)" || exit 1
  mkdir -p "$LIBS" && can_share && exec 9>"$LIBS/$1.lock" && wait_turn || exit 1
  rm -rf "$LIBS/$1.new" "$LIBS/$1.copy"
  # 새로 만들지 못해도 있던 원본은 쓴다.
  is_current "$1" || renew_libs "$1" || [[ -d "$LIBS/$1" ]] || exit 1
  # 서버는 lock 이 달라도 받는다. cargo 가 버전이 맞는 것만 쓰고 나머지를 빌드한다. npm 은 그러지 못한다.
  [[ "$1" == server || "$(libs_version web from_here)" == "$(cat "$LIBS/web/version")" ]] || exit 1
  # 끊겨도 반만 복제된 폴더가 worktree 에 남지 않게 다 받은 뒤 옮긴다.
  if ! { share_copy "$LIBS/$1/files" "$LIBS/$1.copy" && mv "$LIBS/$1.copy" "$2"; }; then
    rm -rf "$LIBS/$1.copy"
    exit 1
  fi
)

# 원본 하나는 한 번에 하나만 만들고 복제한다. 잠금은 9번 파일을 연 프로세스가 모두 끝나면 저절로 풀려,
# 준비가 도중에 죽어도 남지 않는다. macOS 에는 flock 명령이 없어 perl 로 부른다.
wait_turn() {
  perl -e 'use Fcntl ":flock"; open(my $lock, ">&=", 9) or exit 1;
    flock($lock, LOCK_EX | LOCK_NB) and exit 0;
    print "다른 준비가 라이브러리의 원본을 쓰고 있어 기다린다\n";
    flock($lock, LOCK_EX) or exit 1'
}

# 라이브러리를 정하는 것들의 해시. 둘째 인자는 저장소의 파일 하나를 출력하는 명령이다.
libs_version() {
  case "$1" in
    server) "$2" server/Cargo.lock && "$2" server/Cargo.toml && rustc -vV ;;
    web) "$2" web/package-lock.json ;;
  esac | git hash-object --stdin
}
from_here() { cat "$1"; }
from_main() { git show "$MAIN:$1"; }

# node_modules 에 무엇을 설치했는지 적어, 다시 준비할 때 같으면 그대로 쓴다.
WEB_MARK=.qara-version
mark_web_libs() { libs_version web "$2" >"$1/$WEB_MARK"; }
has_web_libs() { [[ "$(libs_version web from_here)" == "$(cat "web/node_modules/$WEB_MARK" 2>/dev/null)" ]]; }

is_current() {
  local version
  version="$(libs_version "$1" from_main)" && [[ "$version" == "$(cat "$LIBS/$1/version" 2>/dev/null)" ]]
}

# origin/main 의 라이브러리로 원본을 새로 만든다.
renew_libs() {
  local new="$LIBS/$1.new"
  echo "라이브러리의 원본을 만든다: $LIBS/$1"
  mkdir -p "$new/code" &&
    git archive "$MAIN" "$1" | tar -x -C "$new/code" &&
    "make_$1" "$new/code/$1" "$new/files" &&
    libs_version "$1" from_main >"$new/version" &&
    rm -rf "$new/code" "$LIBS/$1" &&
    mv "$new" "$LIBS/$1"
}

# check.sh 가 쓰는 것까지 빌드한 뒤 우리 코드를 지운다. 남아 있으면 cargo 가 파일의 시각만 보고
# 다른 worktree 의 코드로 만든 실행 파일을 그대로 쓸 수 있다.
make_server() (
  cd "$1" &&
    cargo clippy --locked --quiet --all-targets &&
    cargo build --locked --quiet &&
    cargo test --locked --quiet --no-run &&
    cargo clean --locked --quiet -p qara-server &&
    mv target "$2"
)

make_web() {
  (cd "$1" && npm ci --no-fund --no-audit) && mark_web_libs "$1/node_modules" from_main && mv "$1/node_modules" "$2"
}

share_copy() {
  if [[ "$(uname)" == Darwin ]]; then
    cp -Rpc "$1" "$2"
  else
    cp -a --reflink=always "$1" "$2"
  fi
}

# 이 폴더로 공간을 함께 쓰는 복사를 할 수 있는가. macOS 의 cp -c 는 할 수 없으면 실패하지 않고
# 보통 복사로 바꿔 하므로, 원본과 같은 APFS 디스크인지 본다. Linux 의 cp 는 실패하므로 파일 하나로 해 본다.
can_share() {
  local disk
  if [[ "$(uname)" != Darwin ]]; then
    cp --reflink=always "$ROOT/.gitignore" "$LIBS/probe" 2>/dev/null
    return
  fi
  disk="$(disk_of "$LIBS")" && [[ "$disk" == "$(disk_of "$ROOT")" ]] &&
    mount | grep -F "$disk on " | grep '(apfs[,)]' >/dev/null
}
disk_of() { df -P "$1" | awk 'NR == 2 { print $1 }'; }
