import path from "node:path";
import { test as base } from "@playwright/test";
import { type FakeAnswer, type FakeAxum, startFakeAxum } from "./fake-axum";
import { type Inbox, openInbox, SENDER } from "./inbox";
import { freePort, LocalProcess } from "./local-process";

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
  /** 서버가 보낸 메일이 모이는 곳. */
  readonly inbox: Inbox;
  readonly qara: Qara;
  /** 포트를 주면 그 포트에 띄운다. 켜 둔 화면이 부르던 서버를 바꿔 끼울 때 쓴다. */
  readonly startServer: (databaseUrl?: string, port?: number) => Promise<LocalProcess>;
  readonly startWeb: (serverPort: number) => Promise<LocalProcess>;
};

/** Axum 서버를 테스트 DB 로 띄운다. */
async function launchServer(
  mailServerUrl: string,
  databaseUrl = process.env.TEST_DATABASE_URL,
  chosenPort?: number,
): Promise<LocalProcess> {
  if (!databaseUrl) throw new Error("TEST_DATABASE_URL 이 없다");
  const port = chosenPort ?? (await freePort());
  const env = {
    SERVER_PORT: String(port),
    DATABASE_URL: databaseUrl,
    // .env 의 진짜 계정으로 메일이 나가지 않게 모두 덮어쓴다.
    MAIL_SERVER_URL: mailServerUrl,
    MAIL_ADDRESS: SENDER.address,
    MAIL_APP_PASSWORD: SENDER.password,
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
  inbox: async ({}, use) => {
    const inbox = await openInbox();
    await use(inbox);
    inbox.stop();
  },
  qara: async ({ startServer, startWeb, inbox }, use) => {
    const server = await startServer();
    await use({ server, web: await startWeb(server.port), inbox });
  },
  startServer: async ({ started, inbox }, use) => {
    await use(async (databaseUrl, port) => {
      const server = await launchServer(inbox.url, databaseUrl, port);
      started.push(server);
      return server;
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
