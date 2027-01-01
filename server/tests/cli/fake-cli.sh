#!/bin/sh
# AI 회사의 CLI 를 흉내 낸다. 테스트마다 빈 폴더에 이 파일의 링크를 두고 실행한다.
# 링크가 있는 폴더의 파일이 답을 정하고, 받은 것은 그 폴더의 runs/ 에 실행마다 남긴다.
#   version-exit         버전 확인의 종료 코드
#   version-hang         있으면 버전 확인이 끝나지 않는다
#   login, login-exit    로그인 확인의 출력과 종료 코드. codex 는 표준 오류에 적는다
#   answer, answer-exit  답의 출력과 종료 코드
#   clean-exit           대화 지우기의 종료 코드
#   clean-hang           있으면 대화 지우기가 끝나지 않는다
#   error                표준 오류에 적을 것
#   hang                 있으면 자식 프로세스를 하나 띄우고, 답을 내보낸 뒤 끝나지 않는다
#   nags                 있으면 끝나지 않는 동안 이 내용을 0.1초마다 내보낸다
#   leaves-child         있으면 출력을 쥐고 있는 자식 프로세스를 남겨 둔 채 끝난다
#   stubborn             있으면 끝나지 않는 동안 끝내라는 신호(SIGTERM)를 듣지 않는다
home=$(dirname "$0")

# 파일에 적힌 종료 코드로 끝난다. 파일이 없으면 0 이다.
finish() {
  exit "$(cat "$home/$1" 2>/dev/null || echo 0)"
}

# 끝나지 않는 자식 프로세스를 띄우고 번호를 남긴다.
# 테스트는 도는 동안 child 를 찾으므로, 다 적은 뒤에 그 이름으로 바꾼다.
leave_child() {
  sleep 60 &
  echo $! >"$run/child.writing"
  mv "$run/child.writing" "$run/child"
}

# 받은 인자, 환경, 작업 폴더, 프로세스 번호를 남긴다.
# 테스트는 도는 동안 runs/ 를 훑어 인자로 실행을 찾으므로, 인자를 다 적은 뒤에 runs/ 로 옮긴다.
# 나머지는 옮긴 뒤에 적는다. 실행된 것이 늦게 보이면 실행되지 않았다고 보는 테스트가 놓친다.
run="$home/preparing/$$"
mkdir -p "$home/runs" "$run"
printf '%s\0' "$@" >"$run/args"
mv "$run" "$home/runs/$$"
run="$home/runs/$$"
env >"$run/env"
pwd -P >"$run/folder"
find . -type f >"$run/files"
cp -R . "$run/given"

case "$*" in
--version)
  [ ! -e "$home/version-hang" ] || sleep 60
  echo "1.0.0 (fake)" && finish version-exit
  ;;
"auth status" | "login --status") cat "$home/login" && finish login-exit ;;
*" login status") cat "$home/login" >&2 && finish login-exit ;;
"conversations clean "*)
  [ ! -e "$home/clean-hang" ] || sleep 60
  finish clean-exit
  ;;
esac

cat >"$run/prompt"
[ ! -e "$home/error" ] || cat "$home/error" >&2
if [ -e "$home/leaves-child" ]; then
  leave_child
fi
if [ -e "$home/hang" ]; then
  [ ! -e "$home/stubborn" ] || trap '' TERM
  leave_child
  cat "$home/answer"
  while [ -e "$home/nags" ]; do cat "$home/nags" && sleep 0.1; done
  wait
fi
cat "$home/answer"
finish answer-exit
