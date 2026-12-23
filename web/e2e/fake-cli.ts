import { mkdtemp, readdir, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";

/** CLI 를 흉내 내는 실행 파일. 옆에 둘 파일의 뜻은 거기 적혀 있다. */
const FAKE_CLI = path.join(import.meta.dirname, "../../server/tests/cli/fake-cli.sh");

const LOGGED_IN = { loggedIn: true, authMethod: "claude.ai" };
const LOGGED_OUT = { loggedIn: false, authMethod: "none" };

/** 테스트 하나만의 `claude`. 화면 테스트가 이 컴퓨터의 진짜 `claude` 를 실행하지 않게 한다. */
export class FakeCli {
  private constructor(readonly folder: string) {}

  /** 설치돼 있고 로그인돼 있는 `claude`. */
  static async create(): Promise<FakeCli> {
    const cli = new FakeCli(await mkdtemp(path.join(tmpdir(), "qara-fake-cli-")));
    await cli.install();
    await cli.setLoggedIn(true);
    return cli;
  }

  /** 실행 파일의 경로. */
  get program(): string {
    return path.join(this.folder, "claude");
  }

  /** 실행 파일을 둔다. */
  async install(): Promise<void> {
    await symlink(FAKE_CLI, this.program);
  }

  /** 실행 파일을 없앤다. */
  async uninstall(): Promise<void> {
    await rm(this.program);
  }

  /** 터미널에서 로그인하거나 로그아웃한 것처럼 한다. */
  async setLoggedIn(loggedIn: boolean): Promise<void> {
    await writeFile(path.join(this.folder, "login"), JSON.stringify(loggedIn ? LOGGED_IN : LOGGED_OUT));
    await writeFile(path.join(this.folder, "login-exit"), loggedIn ? "0" : "1");
  }

  /** 지금까지 실행하며 받은 첫 인자들. */
  async commands(): Promise<readonly string[]> {
    const runs = path.join(this.folder, "runs");
    const names = await readdir(runs).catch(() => []);
    const recorded = names.map((name) => readFile(path.join(runs, name, "args"), "utf8"));
    return (await Promise.all(recorded)).map((given) => given.split("\0")[0] ?? "");
  }

  /** 폴더를 지운다. 서버가 막 실행한 것이 아직 쓰고 있을 수 있어 되풀이한다. */
  async remove(): Promise<void> {
    await rm(this.folder, { recursive: true, force: true, maxRetries: 20, retryDelay: 50 });
  }
}
