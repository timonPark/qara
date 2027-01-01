import { expect } from "@playwright/test";
import { aiCalls, release, setScript } from "./ai-steps";
import { draft, expectAgreementsRead, expectCalls, expectLines, lines, say } from "./conversation-steps";
import { test } from "./fixtures";
import { documentOf, expectWriting, makeButton, openPrototype, openReadyPrototype, versions } from "./prototype-steps";
import { openStage } from "./recheck-steps";

test("문제정의에 합의가 없으면 만드는 버튼이 꺼져 있고 까닭이 보인다", async ({ page, qara }) => {
  await openPrototype(page, qara);

  await expect(makeButton(page)).toBeDisabled();
  await expect(makeButton(page)).toHaveAccessibleDescription(
    "문제정의 단계에 합의를 하나 이상 남기면 만들 수 있습니다.",
  );
  await makeButton(page).click({ force: true });
  await expectCalls(qara.server, 1);
});

test("만들면 버전 1 이 합의 목록과 함께 보이고, 만드는 버튼은 없어진다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")] });

  await makeButton(page).click();

  await expect(versions(page)).toHaveText(/^버전 1문제정의에서 합의한 것으로 만듦/);
  await expect(makeButton(page)).toHaveCount(0);
  await expectAgreementsRead(page);
  await page.reload();
  await expect(versions(page)).toHaveCount(1);
});

/** 버전 1 이 생겼을 때 대화에 남는 AI 의 말. */
const MADE = "AI버전 1 이 생겼습니다. 열어 보고, 고칠 점이 있으면 말해 주세요.";

test("버전이 생기면 대화에 AI 의 말 한 줄이 바로 보이고, 적던 말은 그대로다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await draft(page).fill("적던 말");

  await makeButton(page).click();

  await expectLines(page, [MADE]);
  await expect(draft(page)).toHaveValue("적던 말");
});

test("만드는 동안 받은 만큼과 벗어나면 멈춘다는 것이 보이고, 버튼과 보내기는 눌리지 않는다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: ["가".repeat(1234)], hold: true });
  await draft(page).fill("적던 말");

  await makeButton(page).click();

  const status = page.getByRole("status").filter({ hasText: "프로토타입을 만드는 중입니다." });
  await expect(status).toContainText("이 화면을 벗어나면 멈춥니다.");
  await expect(page.getByText("지금까지 1,234자를 받았습니다.")).toBeVisible();
  await expect(makeButton(page)).toBeDisabled();
  await expect(page.getByRole("button", { name: "기다리는 중" })).toBeDisabled();
  await draft(page).press("Enter");
  await expect(draft(page)).toHaveValue("적던 말");
  await expectCalls(qara.server, 3);
});

test("AI 의 답을 기다리는 동안에는 만들 수 없고 까닭이 보인다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: ["그렇"], hold: true });

  await say(page, "달력이요");

  await expect(makeButton(page)).toBeDisabled();
  await expect(makeButton(page)).toHaveAccessibleDescription("AI 의 답을 다 받은 뒤에 만들 수 있습니다.");
  await expectCalls(qara.server, 3);
  await release(qara.server);
  await expect(makeButton(page)).toBeEnabled();
});

test("만드는 도중에 화면을 새로 고치면 버전이 생기지 않고, 다시 만들 수 있다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")], hold: true });
  await makeButton(page).click();
  await expectWriting(page);

  await page.reload();

  await expect.poll(async () => (await aiCalls(qara.server)).at(-1)?.stopped).toBe(true);
  await expect(makeButton(page)).toBeEnabled();
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await makeButton(page).click();
  await expect(versions(page)).toHaveText(/^버전 1/);
});

test("만드는 도중에 다른 단계로 가면 만들기가 멈춘다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")], hold: true });
  await makeButton(page).click();
  await expectWriting(page);

  await openStage(page, 1, "문제정의");

  await expect.poll(async () => (await aiCalls(qara.server)).at(-1)?.stopped).toBe(true);
  await openStage(page, 2, "프로토타입");
  await expect(makeButton(page)).toBeEnabled();
  await expect(versions(page)).toHaveCount(0);
});

test("버전이 생긴 뒤 대화를 다시 읽지 못해도 보이던 대화와 적던 말은 그대로다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await draft(page).fill("적던 말");
  const shown = await lines(page).allTextContents();
  await page.route("**/stages/prototype/messages", (route) => route.fulfill({ status: 500 }));

  const reread = page.waitForResponse("**/stages/prototype/messages");
  await makeButton(page).click();
  await reread;

  await expect(versions(page)).toHaveCount(1);
  await expect(draft(page)).toHaveValue("적던 말");
  await expectLines(page, shown);
});
