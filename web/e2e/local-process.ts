import { type ChildProcess, spawn } from "node:child_process";
import { once } from "node:events";
import { createServer } from "node:net";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const WEB_DIR = path.join(import.meta.dirname, "..");
const READY_TIMEOUT_MS = 20_000;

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

/** 무엇을 어떻게 띄울지. */
export type Launch = {
  readonly command: string;
  readonly args: readonly string[];
  readonly env: Readonly<Record<string, string>>;
  readonly port: number;
};

/** 테스트가 띄운 서버나 화면 하나. */
export class LocalProcess {
  readonly #child: ChildProcess;
  readonly #output: string[] = [];

  private constructor(
    child: ChildProcess,
    readonly port: number,
  ) {
    this.#child = child;
    const keep = (chunk: unknown): number => this.#output.push(String(chunk));
    child.stdout?.on("data", keep);
    child.stderr?.on("data", keep);
    child.on("error", keep);
  }

  /** 띄우고 답할 때까지 기다린다. */
  static async start({ command, args, env, port }: Launch): Promise<LocalProcess> {
    const child = spawn(command, args, {
      cwd: WEB_DIR,
      env: { ...process.env, NEXT_TELEMETRY_DISABLED: "1", ...env },
      stdio: ["ignore", "pipe", "pipe"],
    });
    const started = new LocalProcess(child, port);
    await started.#waitUntilReady();
    return started;
  }

  /** 브라우저로 여는 주소. */
  get url(): string {
    return `http://127.0.0.1:${this.port}`;
  }

  /** 그때까지 찍은 로그 전체. */
  get output(): string {
    return this.#output.join("");
  }

  /** 바로 끈다. next start 는 부드럽게 끄면 브라우저의 열린 연결을 기다리느라 몇 초 늦는다. */
  async stop(): Promise<void> {
    if (!this.#isRunning()) return;
    this.#child.kill("SIGKILL");
    await once(this.#child, "exit");
  }

  /** 띄우는 데 성공했고 아직 끝나지 않았는가. */
  #isRunning(): boolean {
    const { pid, exitCode, signalCode } = this.#child;
    return pid !== undefined && exitCode === null && signalCode === null;
  }

  /** 답할 때까지 기다린다. 켜지지 않으면 그때까지의 로그를 담아 실패한다. */
  async #waitUntilReady(): Promise<void> {
    const deadline = Date.now() + READY_TIMEOUT_MS;
    while (Date.now() < deadline && this.#isRunning()) {
      if (await answers(this.url)) return;
      await sleep(100);
    }
    await this.stop();
    throw new Error(`켜지지 않았다:\n${this.output}`);
  }
}

/** 어떤 상태 코드로든 답하는가. */
async function answers(url: string): Promise<boolean> {
  return fetch(url).then(
    () => true,
    () => false,
  );
}
