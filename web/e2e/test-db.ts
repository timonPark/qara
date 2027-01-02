import { execFile } from "node:child_process";
import path from "node:path";
import { promisify } from "node:util";
import type { Page } from "@playwright/test";
import type { StageKind } from "../app/stages";

const ROOT = path.join(import.meta.dirname, "../..");

/** 테스트 DB 에 SQL 을 돌리고 나온 글을 돌려준다. 화면으로는 만들 수 없는 값을 넣거나, 저장된 것을 그대로 볼 때만 쓴다. */
async function runSql(sql: string): Promise<string> {
  const name = new URL(process.env.TEST_DATABASE_URL ?? "").pathname.slice(1);
  if (!name.endsWith("_test")) throw new Error(`테스트 DB 가 아니다: ${name}`);
  const psql = ["psql", "-v", "ON_ERROR_STOP=1", "-At", "-U", "qara", "-d", name, "-c", sql];
  const run = promisify(execFile)("docker", ["compose", "exec", "-T", "db", ...psql], { cwd: ROOT });
  return (await run).stdout;
}

/** 연 인스턴스의 번호. */
function instanceIdOf(page: Page): number {
  return Number(new URL(page.url()).pathname.split("/")[2]);
}

/** 연 인스턴스에 저장된 분석들의 답. 먼저 한 것부터다. */
export async function savedAnswers(page: Page): Promise<readonly object[]> {
  const saved = await runSql(
    `SELECT coalesce(json_agg(answers), '[]') FROM (
       SELECT target, builder, scale, priority, required_tech FROM trd_analyses
       WHERE instance_id = ${instanceIdOf(page)} ORDER BY id) AS answers`,
  );
  return JSON.parse(saved);
}

/** 연 인스턴스의 이 단계에 다시 확인을 이 이유로 표시하고, 화면을 새로 연다. */
export async function markRecheck(page: Page, stage: StageKind, reason: string): Promise<void> {
  await markRecheckElsewhere(page, stage, reason);
  await page.reload();
}

/** 다른 창에서 바뀐 것처럼, 연 화면은 그대로 두고 이 단계에 다시 확인을 표시한다. */
export async function markRecheckElsewhere(page: Page, stage: StageKind, reason: string): Promise<void> {
  await runSql(
    `UPDATE stages SET needs_recheck = true, recheck_reason = '${reason}'
     WHERE instance_id = ${instanceIdOf(page)} AND kind = '${stage}'`,
  );
}
