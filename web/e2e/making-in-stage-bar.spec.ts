import { expect, type Locator, type Page } from "@playwright/test";
import { release, setScript } from "./ai-steps";
import { draft, say } from "./conversation-steps";
import { type Qara, test } from "./fixtures";
import { stageLinks } from "./instance-steps";
import { stopButton } from "./making-steps";
import {
  confirmPrdButton,
  openReadyPrd,
  openWrittenPrd,
  prd,
  prdAbout,
  prdOf,
  rewriteButton,
  unfoldingButton,
  writeButton,
} from "./prd-steps";
import { expectWriting } from "./prototype-steps";
import { openStage } from "./recheck-steps";
import { markRecheck } from "./test-db";

/** 단계 막대의 PRD. */
function prdStage(page: Page): Locator {
  return stageLinks(page).nth(3);
}

/** PRD 를 쓰기 시작해, 답이 오는 도중에 멈춰 둔다. */
async function startWriting(page: Page, qara: Qara, text = prdOf()): Promise<void> {
  await openReadyPrd(page, qara);
  await setScript(qara.server, { chunks: [text], hold: true });
  await writeButton(page).click();
  await expectWriting(page);
}

test("PRD 를 쓰는 중이면 PRD 단계에서도 프로토타입 단계에서도 막대의 PRD 에 만드는 중이 보인다", async ({ page, qara }) => {
  await startWriting(page, qara);
  await expect(prdStage(page)).toHaveText("PRD만드는 중");

  await openStage(page, 2, "프로토타입");

  await expect(stageLinks(page)).toHaveText([/확정$/, /확정$/, /확정$/, "PRD만드는 중", /대기$/, /대기$/]);
});

/** 지금부터 브라우저가 인스턴스의 상태를 물은 시각들이 쌓이는 목록. 화면을 새로 받는 것도 묻는 것이다. */
function watchAsking(page: Page): readonly string[] {
  const asked: string[] = [];
  page.on("request", (request) => {
    const { pathname, search } = new URL(request.url());
    const isAsking = /^\/api\/instances\/\d+$/.test(pathname) || search.includes("_rsc");
    if (isAsking) asked.push(pathname);
  });
  return asked;
}

/** 만드는 중인 단계가 끝나고 이 상태 글자로 돌아오는 데 걸려도 되는 시간. */
const SOON = { timeout: 5_000 };

test("다른 단계에서 말을 적는 사이 다 쓰면 막대가 저절로 돌아오고, 적던 말과 초점이 그대로다", async ({ page, qara }) => {
  await startWriting(page, qara);
  await openStage(page, 2, "프로토타입");
  await expect(prdStage(page)).toHaveText("PRD만드는 중");
  await draft(page).fill("적던 말");

  await release(qara.server);

  await expect(prdStage(page)).toHaveText("PRD진행 중", SOON);
  await expect(draft(page)).toHaveValue("적던 말");
  await expect(draft(page)).toBeFocused();
  await openStage(page, 3, "PRD");
  await expect(prd(page)).toBeVisible();
});

test("다른 단계를 보는 사이 쓰지 못하면 막대가 저절로 돌아온다", async ({ page, qara }) => {
  await startWriting(page, qara, "PRD 가 아닌 답");
  await openStage(page, 2, "프로토타입");
  await expect(prdStage(page)).toHaveText("PRD만드는 중");

  await release(qara.server);

  await expect(prdStage(page)).toHaveText("PRD진행 중", SOON);
});

test("다른 단계를 보는 사이 다른 창에서 멈추면 두 창의 막대가 저절로 돌아온다", async ({ page, qara, context }) => {
  await startWriting(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());
  await openStage(page, 2, "프로토타입");
  await expect(prdStage(page)).toHaveText("PRD만드는 중");

  await stopButton(other).click();

  for (const window of [page, other]) await expect(prdStage(window)).toHaveText("PRD진행 중", SOON);
});

test("확정한 PRD 를 피드백으로 다시 쓰는 동안 만드는 중이 보이고, 멈추면 확정으로 돌아온다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await confirmPrdButton(page).click();
  await unfoldingButton(page, "대화로 돌아가기").click();
  await expect(prdStage(page)).toHaveText("PRD확정");
  await setScript(qara.server, { chunks: [prdAbout("짧은 웹앱을 만든다.")], hold: true });
  await say(page, "줄여 주세요");
  await expect(prdStage(page)).toHaveText("PRD만드는 중");

  await stopButton(page).click();

  await expect(prdStage(page)).toHaveText("PRD확정", SOON);
});

test("다시 확인이 표시된 PRD 를 다시 쓰는 동안 만드는 중이 보이고, 막대는 빗금 그대로다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await markRecheck(page, "prd", "prototype:version");
  await expect(prdStage(page)).toHaveText("PRD다시 확인");
  const shape = (): Promise<string> =>
    prdStage(page).evaluate((stage) => getComputedStyle(stage, "::before").backgroundImage);
  const hatched = await shape();
  expect(hatched).toContain("repeating-linear-gradient");
  await setScript(qara.server, { chunks: [prdAbout("짧은 웹앱을 만든다.")], hold: true });

  await rewriteButton(page).click();

  await expect(prdStage(page)).toHaveText("PRD만드는 중");
  expect(await shape()).toBe(hatched);
  await release(qara.server);
  await expect(prdStage(page)).toHaveText("PRD진행 중", SOON);
});

/** 되풀이해 묻는 간격(2초)보다 넉넉히 기다려도 아무것도 묻지 않는다. */
async function expectNoAsking(page: Page): Promise<void> {
  await page.waitForLoadState("networkidle");
  const asked = watchAsking(page);
  await page.waitForTimeout(4_000);
  expect(asked).toEqual([]);
}

test("만들기 전에는 상태를 묻지 않고, 만드는 동안에는 화면을 새로 받지 않고 상태만 묻는다", async ({ page, qara }) => {
  await openReadyPrd(page, qara);
  await expectNoAsking(page);

  await setScript(qara.server, { chunks: [prdOf()], hold: true });
  await writeButton(page).click();
  await expect(prdStage(page)).toHaveText("PRD만드는 중");
  await page.waitForLoadState("networkidle");
  const asked = watchAsking(page);

  await expect.poll(() => asked.length).toBeGreaterThan(1);
  expect(asked.filter((path) => !path.startsWith("/api/"))).toEqual([]);
});

test("다 만들면 상태를 더 묻지 않는다", async ({ page, qara }) => {
  await startWriting(page, qara);
  await openStage(page, 2, "프로토타입");
  await expect(prdStage(page)).toHaveText("PRD만드는 중");

  await release(qara.server);

  await expect(prdStage(page)).toHaveText("PRD진행 중", SOON);
  await expectNoAsking(page);
});

test("서버에 닿지 못하는 동안에는 막대와 적던 말이 그대로고, 다시 닿으면 그때의 상태가 보인다", async ({ page, qara, restartServer }) => {
  await startWriting(page, qara);
  await openStage(page, 2, "프로토타입");
  await expect(prdStage(page)).toHaveText("PRD만드는 중");
  await draft(page).fill("적던 말");
  const failed = page.waitForResponse((answer) => /\/api\/instances\/\d+$/.test(answer.url()) && !answer.ok());

  await qara.server.stop();
  await failed;

  await expect(prdStage(page)).toHaveText("PRD만드는 중");
  await expect(draft(page)).toHaveValue("적던 말");
  await restartServer();
  await expect(prdStage(page)).toHaveText("PRD진행 중", SOON);
  await expect(draft(page)).toHaveValue("적던 말");
});

test("만드는 사이 다른 창에서 로그아웃해도 저절로 로그인 화면으로 넘어가지 않고, 막대와 적던 말이 그대로다", async ({ page, qara }) => {
  await startWriting(page, qara);
  await openStage(page, 2, "프로토타입");
  await expect(prdStage(page)).toHaveText("PRD만드는 중");
  await draft(page).fill("적던 말");
  const refused = page.waitForResponse((answer) => answer.status() === 401);

  const loggedOut = await page.request.post(`${qara.web.url}/api/auth/logout`, { data: {} });
  expect(loggedOut.ok()).toBe(true);
  await refused;
  await page.waitForTimeout(1_000);

  await expect(draft(page)).toHaveValue("적던 말");
  await expect(prdStage(page)).toHaveText("PRD만드는 중");
});

test("다른 창에서 만들기를 시작한 뒤 뒤로 가기로 그 단계에 돌아와도 막대에 만드는 중이 보인다", async ({ page, qara, context }) => {
  await openReadyPrd(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());
  await openStage(page, 2, "프로토타입");
  await setScript(qara.server, { chunks: [prdOf()], hold: true });
  await writeButton(other).click();
  await expectWriting(other);

  await page.goBack();

  await expectWriting(page);
  await expect(prdStage(page)).toHaveText("PRD만드는 중");
});
