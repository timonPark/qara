import { expect, type Locator, type Page } from "@playwright/test";
import { agreeTo, openWithProposals } from "./agreement-steps";
import { aiCalls, release, setScript } from "./ai-steps";
import { expectCalls, expectConversationRead, lines, say } from "./conversation-steps";
import { type Qara, test } from "./fixtures";
import { instanceLinks, stageLinks } from "./instance-steps";
import { openReadyPrd, prd, prdOf, writeButton } from "./prd-steps";
import { documentOf, expectWriting, makeButton, versions } from "./prototype-steps";
import { agreeInDefinition, confirm, confirmAside, openStage, rewrite } from "./recheck-steps";
import { expectAlert, heading } from "./signup-steps";

/** 가짜 AI 가 지금까지 불린 횟수. */
async function countCalls(qara: Qara): Promise<number> {
  return (await aiCalls(qara.server)).length;
}

/** 지금부터 화면이 보내는, 버전을 만들어 달라는 요청들의 주소. */
function makingRequests(page: Page): readonly string[] {
  const asked: string[] = [];
  page.on("request", (request) => {
    if (request.method() === "POST" && request.url().endsWith("/versions")) asked.push(request.url());
  });
  return asked;
}

/** 문제정의를 확정해, 저절로 만들어진 프로토타입 버전 1 이 있는 단계를 연다. */
async function openMadeByConfirming(page: Page, qara: Qara): Promise<void> {
  await agreeInDefinition(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await confirm(page, "문제정의", "프로토타입");
  await expect(versions(page)).toHaveCount(1);
}

test("문제정의를 확정하면 버튼을 누르지 않아도 프로토타입 버전 1 이 생긴다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  const before = await countCalls(qara);

  await confirm(page, "문제정의", "프로토타입");

  await expect(versions(page)).toHaveText([/^버전 1/]);
  await expect(lines(page).filter({ hasText: /^AI버전/ })).toHaveText([/^AI버전 1 이 생겼습니다/]);
  await expectCalls(qara.server, before + 1);
});

test("프로토타입을 확정하면 버튼을 누르지 않아도 PRD 버전 1 이 생긴다", async ({ page, qara }) => {
  await openMadeByConfirming(page, qara);
  await setScript(qara.server, { chunks: [prdOf()] });
  const before = await countCalls(qara);

  await confirm(page, "프로토타입", "PRD");

  await expect(prd(page)).toBeVisible();
  await expect(lines(page)).toHaveText([/^AI버전 1 이 생겼습니다/]);
  await expectCalls(qara.server, before + 1);
});

/** 문제정의를 확정하고, 프로토타입 단계로 넘어가기 전에 이 링크를 눌러 이 제목의 화면으로 간다. */
async function leaveBeforeArriving(page: Page, link: Locator, title: string): Promise<void> {
  const held = Promise.withResolvers<void>();
  // 넘어가는 화면이 오지 않게 붙들어, 그사이 링크를 누를 수 있게 한다.
  await page.route(/\/instances\/\d+\/prototype\?/, async (route) => {
    await held.promise;
    await route.continue();
  });
  const confirmed = page.waitForResponse("**/stages/definition/confirm");
  await page.getByRole("button", { name: "문제정의 확정하기" }).click();
  await confirmed;
  await link.click();
  held.resolve();
  await expect(heading(page, title)).toBeVisible();
}

test("확정하고 넘어가기 전에 다른 단계를 열면, 나중에 그 단계를 열어도 저절로 시작하지 않는다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  const before = await countCalls(qara);
  await leaveBeforeArriving(page, stageLinks(page).first(), "문제인식 대화");

  await openStage(page, 2, "프로토타입");

  await expect(makeButton(page)).toBeEnabled();
  await expectCalls(qara.server, before);
});

test("확정하고 넘어가기 전에 목록으로 가면, 목록에서 다시 열어도 저절로 시작하지 않는다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  const before = await countCalls(qara);
  await leaveBeforeArriving(page, page.getByRole("link", { name: "목록으로" }), "내 앱");

  await instanceLinks(page).click();

  await expect(heading(page, "프로토타입 대화")).toBeVisible();
  await expect(makeButton(page)).toBeEnabled();
  await expectCalls(qara.server, before);
});

test("버전이 이미 있으면 앞 단계를 다시 확정해도 저절로 만들지 않는다", async ({ page, qara }) => {
  await openMadeByConfirming(page, qara);
  await setScript(qara.server, { chunks: [prdOf()] });
  await confirm(page, "프로토타입", "PRD");
  await expect(prd(page)).toBeVisible();
  const before = await countCalls(qara);
  const asked = makingRequests(page);
  await openStage(page, 0, "문제인식");
  await rewrite(page, "하나", "고친 것");
  await openStage(page, 1, "문제정의");

  await confirm(page, "문제정의", "프로토타입");
  await expect(versions(page)).toHaveText([/^버전 1/]);
  await expectConversationRead(page);
  await confirm(page, "프로토타입", "PRD");
  await expect(prd(page)).toBeVisible();
  await expect(lines(page)).toHaveText([/^AI버전 1 이 생겼습니다/]);

  await expectCalls(qara.server, before);
  // 서버가 거절해 AI 가 불리지 않은 것과 구별한다.
  expect(asked).toEqual([]);
});

test("버전이 없는 PRD 단계를 주소로 열거나, 새로 고치거나, 막대에서 누르면 저절로 쓰지 않는다", async ({ page, qara }) => {
  await openReadyPrd(page, qara);
  const before = await countCalls(qara);

  await page.goto(page.url());
  await expect(writeButton(page)).toBeEnabled();
  await page.reload();
  await expect(writeButton(page)).toBeEnabled();
  await openStage(page, 2, "프로토타입");
  await openStage(page, 3, "PRD");
  await expect(writeButton(page)).toBeEnabled();
  await expectConversationRead(page);

  await expectCalls(qara.server, before);
});

test("버전이 없는 프로토타입 단계를 주소로 열거나 새로 고치면 저절로 만들지 않는다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  const before = await countCalls(qara);

  await confirmAside(page, "definition", "prototype");
  await expect(makeButton(page)).toBeEnabled();
  await page.reload();
  await expect(makeButton(page)).toBeEnabled();
  await expectConversationRead(page);

  await expectCalls(qara.server, before);
});

test("문제인식을 확정하면 저절로 만들지 않고, 그 뒤에 프로토타입 단계를 눌러 열어도 그렇다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  const before = await countCalls(qara);

  await confirm(page, "문제인식", "문제정의");
  await expectConversationRead(page);
  await expectCalls(qara.server, before);

  await say(page, "모임장이요");
  await agreeTo(page, "하나");
  await openStage(page, 2, "프로토타입");
  await expect(makeButton(page)).toBeEnabled();
  await expectConversationRead(page);
  await expectCalls(qara.server, before + 1);
});

test("저절로 시작한 만들기가 실패해도 문제정의는 확정되고, 할 일이 보인다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await setScript(qara.server, { chunks: [], failure: { kind: "not_configured" } });

  await confirm(page, "문제정의", "프로토타입");

  await expectAlert(page, "AI 연결에 필요한 값이 맞지 않아요", "다시");
  await expect(page.getByRole("link", { name: "AI 설정 열기" })).toBeVisible();
  await expect(stageLinks(page).nth(1)).toHaveText(/문제정의확정/);
  await expect(versions(page)).toHaveCount(0);
  await expect(makeButton(page)).toBeEnabled();
});

test("저절로 쓴 PRD 에 빠진 절이 있으면 알림이 보이고, 버튼으로 다시 쓸 수 있다", async ({ page, qara }) => {
  await openMadeByConfirming(page, qara);
  await setScript(qara.server, { chunks: [prdOf().split("## 확인이 필요한 것")[0] ?? ""] });

  await confirm(page, "프로토타입", "PRD");

  await expectAlert(page, "AI 의 답을 PRD 로 쓸 수 없어요", "PRD 쓰기를 다시 눌러 주세요.");
  await expect(stageLinks(page).nth(2)).toHaveText(/프로토타입확정/);
  await expect(prd(page)).toHaveCount(0);
  await setScript(qara.server, { chunks: [prdOf()] });
  await writeButton(page).click();
  await expect(prd(page)).toBeVisible();
  await expect(lines(page)).toHaveText([/^AI버전 1 이 생겼습니다/]);
});

test("저절로 만드는 도중에 새로 고치면 버전이 생기지 않고 다시 시작하지도 않으며, 버튼으로 만들 수 있다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")], hold: true });
  await confirm(page, "문제정의", "프로토타입");
  await expectWriting(page);
  const before = await countCalls(qara);

  await page.reload();

  await expect.poll(async () => (await aiCalls(qara.server)).at(-1)?.stopped).toBe(true);
  await expect(makeButton(page)).toBeEnabled();
  await expectConversationRead(page);
  await expect(versions(page)).toHaveCount(0);
  await expectCalls(qara.server, before);
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await makeButton(page).click();
  await expect(versions(page)).toHaveText([/^버전 1/]);
});

test("저절로 만드는 동안 진행이 보이고 버튼은 눌리지 않으며, 끝난 뒤 버전은 하나다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")], hold: true });

  await confirm(page, "문제정의", "프로토타입");

  await expect(page.getByRole("status").filter({ hasText: "프로토타입을 만드는 중입니다." })).toBeVisible();
  await expectWriting(page);
  await expect(makeButton(page)).toBeDisabled();
  await release(qara.server);
  await expect(versions(page)).toHaveText([/^버전 1/]);
});
