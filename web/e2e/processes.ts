import { type ChildProcess, spawn } from "node:child_process";
import { once } from "node:events";
import { createServer } from "node:net";
import path from "node:path";
import { test as base } from "@playwright/test";

const WEB_DIR = path.join(import.meta.dirname, "..");
const SERVER_BIN = path.join(WEB_DIR, "../server/target/debug/qara-server");

/** `output` 은 그때까지 프로세스가 찍은 로그 전체다. */
export type Running = { port: number; stop: () => Promise<void>; output: () => string };

/** 지금 비어 있는 포트. 정해 둔 포트를 쓰지 않아 켜 둔 qara 나 다른 작업 폴더와 부딪치지 않는다. */
export async function freePort(): Promise<number> {
  const probe = createServer().listen(0, "127.0.0.1");
  await once(probe, "listening");
  const address = probe.address();
  probe.close();
  await once(probe, "close");
  if (address === null || typeof address === "string") throw new Error("포트를 얻지 못했다");
  return address.port;
}

async function launch(
  command: string,
  args: string[],
  env: Record<string, string>,
  port: number,
  readyPath: string,
): Promise<Running> {
  let output = "";
  const child: ChildProcess = spawn(command, args, {
    cwd: WEB_DIR,
    env: { ...process.env, NEXT_TELEMETRY_DISABLED: "1", ...env },
    stdio: ["ignore", "pipe", "pipe"],
  });
  child.stdout?.on("data", (chunk) => (output += chunk));
  child.stderr?.on("data", (chunk) => (output += chunk));
  child.on("error", (error) => (output += error.message));

  const stop = async () => {
    if (child.pid === undefined || child.exitCode !== null || child.signalCode !== null) return;
    // next start 는 그냥 끄면 브라우저의 열린 연결을 기다리느라 몇 초 늦게 꺼진다.
    child.kill("SIGKILL");
    await once(child, "exit");
  };

  const deadline = Date.now() + 20_000;
  while (Date.now() < deadline && child.exitCode === null) {
    try {
      await fetch(`http://127.0.0.1:${port}${readyPath}`);
      return { port, stop, output: () => output };
    } catch {
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
  }
  await stop();
  throw new Error(`${command} 가 켜지지 않았다:\n${output}`);
}

type Fixtures = {
  startServer: (databaseUrl?: string) => Promise<Running>;
  startWeb: (serverPort: number) => Promise<Running>;
};

/** 띄운 프로세스는 테스트가 끝나면 모두 끈다. */
export const test = base.extend<{ running: Running[] } & Fixtures>({
  running: async ({}, use) => {
    const running: Running[] = [];
    await use(running);
    await Promise.all(running.map(({ stop }) => stop()));
  },
  startServer: async ({ running }, use) => {
    await use(async (databaseUrl = process.env.TEST_DATABASE_URL) => {
      if (!databaseUrl) throw new Error("TEST_DATABASE_URL 이 없다");
      const port = await freePort();
      const env = { SERVER_PORT: String(port), DATABASE_URL: databaseUrl };
      const server = await launch(SERVER_BIN, [], env, port, "/health");
      running.push(server);
      return server;
    });
  },
  startWeb: async ({ running }, use) => {
    await use(async (serverPort) => {
      const port = await freePort();
      const args = ["node_modules/next/dist/bin/next", "start", "-H", "127.0.0.1", "-p", String(port)];
      const web = await launch(process.execPath, args, { SERVER_PORT: String(serverPort) }, port, "/");
      running.push(web);
      return web;
    });
  },
});
