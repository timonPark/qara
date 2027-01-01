import { expect, type Page } from "@playwright/test";
import { release, setScript } from "./ai-steps";
import { draft, lines, say } from "./conversation-steps";
import { type Qara, test } from "./fixtures";
import { instanceLinks } from "./instance-steps";
import { expectMakingGoesOn, isLastCallStopped, stopButton } from "./making-steps";
import { openReadyPrd, openWrittenPrd, prd, prdAbout, prdOf, rewriteButton, writeButton } from "./prd-steps";
import {
  documentOf,
  expectWriting,
  makeButton,
  openMadePrototype,
  openReadyPrototype,
  remakeButton,
  retryButton,
  versions,
} from "./prototype-steps";
import { openStage } from "./recheck-steps";
import { expectAlert, heading } from "./signup-steps";
import { markRecheck } from "./test-db";

const MAKING = "프로토타입을 만드는 중입니다.";

/** 프로토타입의 첫 버전을 만들기 시작해, 답이 오는 도중에 멈춰 둔다. */
async function startMaking(page: Page, qara: Qara): Promise<void> {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")], hold: true });
  await makeButton(page).click();
  await expectWriting(page);
}

test("만드는 중에 다른 단계를 보고 와도 이어서 보이고, 끝나면 버전 하나가 보인다", async ({ page, qara }) => {
  await startMaking(page, qara);

  await openStage(page, 1, "문제정의");
  await openStage(page, 2, "프로토타입");

  await expectMakingGoesOn(page, MAKING);
  await expectWriting(page);
  await expect(makeButton(page)).toBeDisabled();
  await draft(page).fill("적던 말");
  await draft(page).press("Enter");
  await expect(draft(page)).toHaveValue("적던 말");
  expect(await isLastCallStopped(qara)).toBe(false);
  await release(qara.server);
  await expect(versions(page)).toHaveText([/^버전 1/]);
  await expect(lines(page)).toHaveText([/^AI버전 1 이 생겼습니다/]);
});

test("PRD 를 쓰는 중에 프로토타입을 보는 사이 다 쓰면, 돌아왔을 때 PRD 가 보인다", async ({ page, qara }) => {
  await openReadyPrd(page, qara);
  await setScript(qara.server, { chunks: [prdOf()], hold: true });
  await writeButton(page).click();
  await expectWriting(page);

  await openStage(page, 2, "프로토타입");
  await release(qara.server);
  await openStage(page, 3, "PRD");

  await expect(prd(page)).toBeVisible();
  await expect(lines(page)).toHaveText([/^AI버전 1 이 생겼습니다/]);
});

test("만드는 중에 목록으로 갔다가 다시 열면 이어서 보인다", async ({ page, qara }) => {
  await startMaking(page, qara);

  await page.getByRole("link", { name: "목록으로" }).click();
  await instanceLinks(page).click();
  await expect(heading(page, "프로토타입 대화").or(heading(page, "문제인식 대화"))).toBeVisible();
  await openStage(page, 2, "프로토타입");

  await expectMakingGoesOn(page, MAKING);
  await release(qara.server);
  await expect(versions(page)).toHaveCount(1);
});

test("만드는 중에 새로 고치거나 창을 닫아도 버전이 하나 생긴다", async ({ page, qara, context }) => {
  await startMaking(page, qara);
  const url = page.url();
  await page.reload();
  await expectWriting(page);

  const other = await context.newPage();
  await page.close();
  await release(qara.server);
  await other.goto(url);

  await expect(versions(other)).toHaveText([/^버전 1/]);
});

test("만드는 중에 연 두 창이 모두 만드는 중으로 보이고, 끝나면 둘 다 새 버전이 보인다", async ({ page, qara, context }) => {
  await startMaking(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());

  await expectMakingGoesOn(other, MAKING);
  await release(qara.server);

  for (const window of [page, other]) await expect(versions(window)).toHaveText([/^버전 1/]);
});

test("만들기 전부터 열려 있던 창에서 만들기를 누르면 만드는 중인 것이 이어서 보인다", async ({ page, qara, context }) => {
  await openReadyPrototype(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());
  await expect(makeButton(other)).toBeEnabled();
  await setScript(qara.server, { chunks: [documentOf("달력")], hold: true });
  await makeButton(page).click();
  await expectWriting(page);

  await makeButton(other).click();

  await expectWriting(other);
  await expect(makeButton(other)).toBeDisabled();
  await expect(other.getByRole("alert").filter({ hasText: "이미 만드는 중" })).toHaveCount(0);
  await release(qara.server);
  await expect(versions(other)).toHaveText([/^버전 1/]);
});

test("피드백으로 만드는 중에 돌아오면 피드백을 반영하는 중으로 보인다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await setScript(qara.server, { chunks: [prdAbout("짧은 웹앱을 만든다.")], hold: true });
  await say(page, "줄여 주세요");
  await expectWriting(page);

  await page.reload();

  await expectMakingGoesOn(page, "피드백을 반영해 PRD 전체를 다시 쓰는 중입니다.");
  await expect(lines(page).last()).toHaveText("나줄여 주세요");
  await expect(retryButton(page)).toHaveCount(0);
  await expect(page.getByRole("button", { name: "PRD 확정하기" })).toBeDisabled();
  await release(qara.server);
  await expect(prd(page)).toContainText("짧은 웹앱을 만든다.");
  await expect(lines(page).last()).toHaveText(/^AI버전 2 가 생겼습니다/);
});

/** 만드는 중에 다른 단계를 보는 사이, 이 까닭으로 실패하게 한다. */
async function failWhileAway(page: Page, qara: Qara): Promise<void> {
  await openStage(page, 1, "문제정의");
  await release(qara.server);
  await openStage(page, 2, "프로토타입");
}

/** 온전한 화면이 아닌 답. 할 일이 무엇으로 만들었는지에 따라 다르다. */
const BROKEN = { chunks: ["가"], hold: true };

/** 온전한 화면이 오지 않았다는 알림의 제목. */
const CUT = "프로토타입이 끝까지 오지 않았어요";

test("떠나 있는 동안 피드백으로 만들지 못했으면, 돌아왔을 때 까닭과 그 피드백으로 다시 만들라는 것이 보인다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await setScript(qara.server, BROKEN);
  await say(page, "키워 주세요");
  await expectWriting(page);

  await failWhileAway(page, qara);

  await expectAlert(page, CUT, "이 피드백으로 다시 만들기를 눌러 주세요.");
  await setScript(qara.server, { chunks: [documentOf("큰 달력")], hold: true });
  await retryButton(page).click();
  await expect(page.getByText(CUT)).toHaveCount(0);
  await expectWriting(page);
  await release(qara.server);
  await expect(versions(page)).toHaveCount(2);
});

test("떠나 있는 동안 지금의 합의로 다시 만들지 못했으면, 돌아왔을 때 그 버튼을 다시 누르라고 알린다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await setScript(qara.server, BROKEN);
  await remakeButton(page).click();
  await expectWriting(page);

  await failWhileAway(page, qara);

  await expectAlert(page, CUT, "문제정의로 다시 만들기를 다시 눌러 주세요.");
  await expect(page.getByText("이 피드백으로 다시 만들기")).toHaveCount(0);
});

test("만드는 중에 서버를 껐다 켜면 버전이 없고, 저절로 다시 만들지 않는다", async ({ page, qara, restartServer }) => {
  await startMaking(page, qara);

  await restartServer();
  await page.reload();

  await expect(makeButton(page)).toBeEnabled();
  await expect(page.getByText(MAKING)).toHaveCount(0);
  await expect(versions(page)).toHaveCount(0);
  expect(await isLastCallStopped(qara)).toBeUndefined();
});

test("옛 창에서 이어 보다가 멈추면, 다른 창이 보낸 피드백과 그것으로 다시 만드는 버튼이 보인다", async ({ page, qara, context }) => {
  await openMadePrototype(page, qara, "달력");
  const other = await context.newPage();
  await other.goto(page.url());
  await expect(versions(other)).toHaveCount(1);
  await setScript(qara.server, { chunks: [documentOf("큰 달력")], hold: true });
  await say(page, "키워 주세요");
  await expectWriting(page);

  await remakeButton(other).click();

  await expectMakingGoesOn(other, "피드백을 반영해 새 버전을 만드는 중입니다.");
  await expect(lines(other).last()).toHaveText("나키워 주세요");
  await stopButton(other).click();
  await expect(retryButton(other)).toBeEnabled();
});

test("버전이 없던 옛 창에서 이어 보면, 그사이 생긴 버전도 함께 보인다", async ({ page, qara, context }) => {
  await openReadyPrototype(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());
  await expect(makeButton(other)).toBeEnabled();
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await makeButton(page).click();
  await expect(versions(page)).toHaveCount(1);
  await setScript(qara.server, { chunks: [documentOf("표")], hold: true });
  await remakeButton(page).click();
  await expectWriting(page);

  await makeButton(other).click();

  await expect(versions(other)).toHaveCount(1);
  await expectMakingGoesOn(other, "지금의 합의로 프로토타입을 다시 만드는 중입니다.");
});

test("다시 확인이 표시된 것을 모르는 옛 창에서 이어 봐도, PRD 를 다시 쓰는 진행이 보인다", async ({ page, qara, context }) => {
  await openWrittenPrd(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());
  await expect(prd(other)).toBeVisible();
  await markRecheck(page, "prd", "prototype:version");
  await setScript(qara.server, { chunks: [prdAbout("짧은 웹앱을 만든다.")], hold: true });
  await rewriteButton(page).click();
  await expectWriting(page);

  await say(other, "줄여 주세요");

  await expectMakingGoesOn(other, "바뀐 앞 단계 내용으로 PRD 전체를 다시 쓰는 중입니다.");
  await expect(draft(other)).toHaveValue("줄여 주세요");
});
