import path from "node:path";
import { test as base } from "@playwright/test";
import { type CliName, FakeCli } from "./fake-cli";
import { type FakeAnswer, type FakeAxum, startFakeAxum } from "./fake-axum";
import { type Inbox, openInbox, SENDER } from "./inbox";
import { freePort, LocalProcess } from "./local-process";
import { type Outside, startOutside } from "./outside";

const SERVER_BIN = path.join(import.meta.dirname, "../../server/target/debug/qara-server");
const NEXT_BIN = "node_modules/next/dist/bin/next";

/** 연결할 수 없는 DB. 1번 포트에는 아무것도 없다. */
export const UNREACHABLE_DB = "postgres://qara:qara@127.0.0.1:1/qara";

/** 함께 켜 둔 서버와 화면. */
export type Qara = {
  readonly server: LocalProcess;
  readonly web: LocalProcess;
  readonly inbox: Inbox;
};

type Fixtures = {
  /** 가짜 Axum 이 `/health` 말고 다른 요청에 할 답. */
  readonly fakeAnswer: FakeAnswer;
  readonly fakeAxum: FakeAxum;
  /** qara 밖의 서버. */
  readonly outside: Outside;
  /** 서버가 보낸 메일이 모이는 곳. */
  readonly inbox: Inbox;
  /** 서버가 `claude` 로 실행하는 것. */
  readonly cli: FakeCli;
  /** 서버가 `codex` 로 실행하는 것. */
  readonly codex: FakeCli;
  /** 서버가 `agy` 로 실행하는 것. */
  readonly agy: FakeCli;
  readonly qara: Qara;
  /** 포트를 주면 그 포트에 띄운다. 켜 둔 화면이 부르던 서버를 바꿔 끼울 때 쓴다. */
  readonly startServer: (
    databaseUrl?: string,
    port?: number,
    env?: ServerEnv,
  ) => Promise<LocalProcess>;
  /** `qara` 의 서버를 끄고, 같은 포트와 DB 로 다시 켠다. 화면은 그대로 둔다. */
  readonly restartServer: () => Promise<void>;
  readonly startWeb: (serverPort: number) => Promise<LocalProcess>;
};

/** 서버의 환경 변수 가운데 테스트가 바꿀 것. */
type ServerEnv = Readonly<Record<string, string>>;

/** API 키를 암호화하는 테스트용 비밀 키. 32바이트를 base64 로 적은 것이다. */
const SECRET_KEY = Buffer.alloc(32, "a").toString("base64");

/** .env 의 진짜 계정으로 메일이 나가거나 실제 AI 를 부르지 않게 덮어쓰는 값. */
const SAFE_ENV: ServerEnv = {
  MAIL_ADDRESS: SENDER.address,
  MAIL_APP_PASSWORD: SENDER.password,
  QARA_AI: "fake",
  QARA_SECRET_KEY: SECRET_KEY,
};

/** Axum 서버를 테스트 DB 로 띄운다. */
async function launchServer(
  mailServerUrl: string,
  databaseUrl = process.env.TEST_DATABASE_URL,
  chosenPort?: number,
  changedEnv: ServerEnv = {},
): Promise<LocalProcess> {
  if (!databaseUrl) throw new Error("TEST_DATABASE_URL 이 없다");
  const port = chosenPort ?? (await freePort());
  const env = {
    ...SAFE_ENV,
    SERVER_PORT: String(port),
    DATABASE_URL: databaseUrl,
    MAIL_SERVER_URL: mailServerUrl,
    ...changedEnv,
  };
  return LocalProcess.start({ command: SERVER_BIN, args: [], env, port });
}

/** 빌드한 화면을 띄운다. */
async function launchWeb(serverPort: number): Promise<LocalProcess> {
  const port = await freePort();
  const args = [NEXT_BIN, "start", "-H", "127.0.0.1", "-p", String(port)];
  const env = { SERVER_PORT: String(serverPort) };
  return LocalProcess.start({ command: process.execPath, args, env, port });
}

/** 가짜 CLI 를 만들어 테스트에 주고, 끝나면 지운다. */
async function useFakeCli(name: CliName, use: (cli: FakeCli) => Promise<void>): Promise<void> {
  const cli = await FakeCli.create(name);
  await use(cli);
  await cli.remove();
}

/** 띄운 프로세스는 테스트가 끝나면 모두 끈다. */
export const test = base.extend<{ readonly started: LocalProcess[] } & Fixtures>({
  started: async ({}, use) => {
    const started: LocalProcess[] = [];
    await use(started);
    await Promise.all(started.map((process) => process.stop()));
  },
  fakeAnswer: [{ status: 500, body: '{"error":"internal"}' }, { option: true }],
  fakeAxum: async ({ fakeAnswer }, use) => {
    const fake = await startFakeAxum(fakeAnswer);
    await use(fake);
    fake.stop();
  },
  outside: async ({}, use) => {
    const outside = await startOutside();
    await use(outside);
    outside.stop();
  },
  inbox: async ({}, use) => {
    const inbox = await openInbox();
    await use(inbox);
    inbox.stop();
  },
  cli: async ({}, use) => useFakeCli("claude", use),
  codex: async ({}, use) => useFakeCli("codex", use),
  agy: async ({}, use) => useFakeCli("agy", use),
  qara: async ({ startServer, startWeb, inbox }, use) => {
    const server = await startServer();
    await use({ server, web: await startWeb(server.port), inbox });
  },
  startServer: async ({ started, inbox, cli, codex, agy }, use) => {
    await use(async (databaseUrl, port, env) => {
      // 서버를 갑자기 꺼서 남은 임시 폴더도 테스트가 끝나면 함께 지워지게 한다.
      const programs = {
        QARA_CLAUDE_BIN: cli.program,
        QARA_CODEX_BIN: codex.program,
        QARA_AGY_BIN: agy.program,
      };
      const ownEnv = { ...programs, TMPDIR: cli.folder, ...env };
      const server = await launchServer(inbox.url, databaseUrl, port, ownEnv);
      started.push(server);
      return server;
    });
  },
  restartServer: async ({ qara, startServer }, use) => {
    // 다시 불러도 마지막에 켠 서버를 끈다.
    const servers = [qara.server];
    await use(async () => {
      await servers.at(-1)?.stop();
      servers.push(await startServer(undefined, qara.server.port));
    });
  },
  startWeb: async ({ started }, use) => {
    await use(async (serverPort) => {
      const web = await launchWeb(serverPort);
      started.push(web);
      return web;
    });
  },
});
