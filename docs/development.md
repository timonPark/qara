# 켜기와 검사

명령은 모두 저장소의 맨 위 폴더에서 돌린다.

## 필요한 것

켜져 있는 Docker, Node.js 24, [Rust](https://rustup.rs) 1.94 이상. macOS 와 Linux 에서 쓴다.

## 켜기

```bash
cp .env.example .env
scripts/setup.sh              # 처음 한 번: 패키지를 설치하고 DB 를 만든다
scripts/dev-servers.sh start  # DB, 서버, 화면을 켠다
```

브라우저로 http://127.0.0.1:8301 을 연다. 로그인 화면이 나오면 된다. 처음이면 회원가입으로 가서 가입한다. 연결하지 못했으면 화면이 할 일을 알려 준다. 이 컴퓨터에서만 열린다.

비밀번호 초기화 코드를 메일로 보내려면 `.env` 에 `MAIL_ADDRESS`(Gmail 주소)와 `MAIL_APP_PASSWORD`(그 계정의 [앱 비밀번호](https://myaccount.google.com/apppasswords))를 넣는다. 앱 비밀번호는 빈칸을 빼고 넣는다. 계정 비밀번호로는 되지 않고, 앱 비밀번호는 2단계 인증을 켜야 만들 수 있다. 비워 두어도 나머지는 그대로 쓸 수 있다. 다른 메일 회사를 쓰려면 `MAIL_SERVER_URL` 에 `smtps://<서버>:465` 를 넣는다. 테스트는 이 계정을 쓰지 않는다.

```bash
scripts/dev-servers.sh stop   # 이 폴더에서 켠 서버와 화면만 끈다
docker compose stop           # DB 도 끈다. 데이터는 남는다. 다른 작업 폴더의 DB 도 함께 꺼진다
```

`start` 는 꺼져 있는 것만 켜고, 주소를 알려 준다. 서버 코드를 고쳤으면 `stop` 한 뒤 `start` 한다. 로그는 `.dev/` 에 있다.

## 검사

```bash
scripts/check.sh              # 서버와 화면의 검사와 테스트를 모두 돌린다
```

DB 가 꺼져 있으면 켠다. 테스트는 그때 비어 있는 포트와 테스트 DB 를 쓴다. qara 를 켜 둔 채로 돌려도 된다. 테스트 DB 는 돌릴 때마다 비운다.

## DB 바꾸기

마이그레이션은 `server/migrations/<YYYYMMDDHHMMSS>_<영문 이름>.sql` 에 둔다. `scripts/dev-servers.sh start` 가 서버를 켤 때 적용한다. 따로 적용하려면:

```bash
cd server && cargo run -- migrate
```

## 작업 폴더(worktree)

worktree 에서는 `.env` 를 복사하지 않고 `scripts/setup.sh` 만 돌린다. 메일 계정은 적지 않으니 필요하면 원래 폴더의 `.env` 에서 옮긴다. 비어 있는 포트 한 쌍(8310부터)과 그 폴더만의 개발 DB, 테스트 DB 를 정해 `.env` 에 적는다. 다시 돌려도 `.env` 는 그대로다. 화면 주소는 `scripts/dev-servers.sh start` 가 알려 준다. PostgreSQL 컨테이너는 모든 폴더가 하나를 함께 쓴다. worktree 를 지우기 전에 `scripts/dev-servers.sh stop` 을 돌린다. worktree 를 지워도 그 DB 는 컨테이너에 남는다.
