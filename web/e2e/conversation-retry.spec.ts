import { expect, type Locator, type Page } from "@playwright/test";
import { release, setScript } from "./ai-steps";
import { draft, expectAgreementsRead, expectCalls, expectLines, SHORT_ANSWER } from "./conversation-steps";
import { test } from "./fixtures";
import { openNewInstance, READING_CLUB } from "./instance-steps";
import { expectAlert, heading } from "./signup-steps";

/** 마지막 내 말의 답을 다시 받는 버튼. */
function retryButton(page: Page): Locator {
  return page.getByRole("button", { name: "답 다시 받기" });
}

/** 화면에 보이는 안내. Next.js 가 화면 이동을 읽어 주려고 넣는 알림은 빼고 찾는다. */
function alert(page: Page): Locator {
  return page.getByRole("main").getByRole("alert");
}

for (const kind of ["not_configured", "cli_unavailable"]) {
  test(`만들고 넘어와 ${kind} 로 답을 받지 못하면, 안내에서 AI 설정 화면으로 갈 수 있다`, async ({ page, qara }) => {
    await setScript(qara.server, { failure: { kind } });
    await openNewInstance(page, qara.web.url);
    await expectLines(page, [`나${READING_CLUB.why}`]);

    await alert(page).getByRole("link", { name: "AI 설정 열기" }).click();

    await expect(heading(page, "AI 설정")).toBeVisible();
  });
}

test("답을 다시 받으면 내 말은 늘지 않고 AI 의 말만 남는다", async ({ page, qara }) => {
  await setScript(qara.server, { failure: { kind: "other" } });
  await openNewInstance(page, qara.web.url);
  await expect(alert(page)).toBeVisible();
  await setScript(qara.server, { chunks: ["네"] });

  await retryButton(page).click();

  const answered = [`나${READING_CLUB.why}`, "AI네"];
  await expectLines(page, answered);
  await expect(retryButton(page)).toHaveCount(0);
  await expect(alert(page)).toHaveCount(0);
  await page.reload();
  await expectLines(page, answered);
  await expect(retryButton(page)).toHaveCount(0);
  await expectCalls(qara.server, 2);
});

test("다시 받다가 또 실패하면 안내가 다시 보이고, 대화에는 아무것도 늘지 않는다", async ({ page, qara }) => {
  await setScript(qara.server, { failure: { kind: "other" } });
  await openNewInstance(page, qara.web.url);
  await expect(alert(page)).toBeVisible();
  await setScript(qara.server, { chunks: ["받다 만"], failure: { kind: "rate_limited" } });

  await retryButton(page).click();

  await expectAlert(page, "AI 의 사용 한도에 걸렸어요");
  await expect(alert(page)).toHaveCount(1);
  await expect(retryButton(page)).toHaveAttribute("aria-disabled", "false");
  await expectLines(page, [`나${READING_CLUB.why}`]);
  await page.reload();
  await expectLines(page, [`나${READING_CLUB.why}`]);
});

test("다시 받는 동안 기다린다는 것이 보이고, 두 번 눌러도 AI 를 한 번만 부른다", async ({ page, qara }) => {
  await setScript(qara.server, { failure: { kind: "other" } });
  await openNewInstance(page, qara.web.url);
  await expect(alert(page)).toBeVisible();
  await setScript(qara.server, { chunks: ["네"], hold: true });

  await retryButton(page).dblclick();

  await expect(page.getByRole("status")).toHaveText("AI 의 답을 기다리는 중입니다.");
  await expect(alert(page)).toHaveCount(0);
  await expect(retryButton(page)).toHaveAttribute("aria-disabled", "true");
  await expect(page.getByRole("button", { name: "기다리는 중" })).toHaveAttribute("aria-disabled", "true");
  await draft(page).fill("다음에 할 말");
  await draft(page).press("Enter");
  await expectLines(page, [`나${READING_CLUB.why}`, "AI네"]);
  await expectCalls(qara.server, 2);
  await release(qara.server);
  await expect(retryButton(page)).toHaveCount(0);
  await expectLines(page, [`나${READING_CLUB.why}`, "AI네"]);
  await expect(draft(page)).toHaveValue("다음에 할 말");
  await expectCalls(qara.server, 2);
});

test("서버가 꺼져 다시 받지 못하면 할 일을 알리고, 서버를 켜면 다시 받을 수 있다", async ({ page, qara, startServer }) => {
  await setScript(qara.server, { failure: { kind: "other" } });
  await openNewInstance(page, qara.web.url);
  await expect(alert(page)).toBeVisible();
  // 읽는 중에 서버를 끄면 합의도 실패해, 제목이 같은 알림이 하나 더 뜬다.
  await expectAgreementsRead(page);
  await qara.server.stop();

  await retryButton(page).click();

  await expectAlert(page, "서버에 연결하지 못했어요", "답 다시 받기를 눌러 주세요.");
  await startServer(undefined, qara.server.port);
  await retryButton(page).click();
  await expectLines(page, [`나${READING_CLUB.why}`, `AI${SHORT_ANSWER}`]);
});

test("다른 창에서 이미 답을 받았으면, 다시 받기를 누를 때 그 답이 보인다", async ({ page, context, qara }) => {
  await setScript(qara.server, { failure: { kind: "other" } });
  await openNewInstance(page, qara.web.url);
  await expect(alert(page)).toBeVisible();
  await setScript(qara.server, { chunks: ["네"] });
  const other = await context.newPage();
  await other.goto(page.url());
  await retryButton(other).click();
  await expect(retryButton(other)).toHaveCount(0);

  await retryButton(page).click();

  await expectLines(page, [`나${READING_CLUB.why}`, "AI네"]);
  await expect(alert(page)).toHaveCount(0);
  await expect(retryButton(page)).toHaveCount(0);
  await expectCalls(qara.server, 2);
});

for (const [what, broken] of Object.entries({ 거절되면: { status: 500 }, "도중에 끊기면": { body: "{" } })) {
  test(`이미 온 답을 다시 읽다가 ${what}, 대화와 적던 말을 남긴 채 알려 준다`, async ({ page, qara }) => {
    await setScript(qara.server, { failure: { kind: "other" } });
    await openNewInstance(page, qara.web.url);
    await expect(alert(page)).toBeVisible();
    await draft(page).fill("적던 말");
    await page.route("**/stages/problem/answer", (route) =>
      route.fulfill({ status: 409, body: '{"error":"nothing_to_answer"}' }),
    );
    await page.route("**/stages/problem/messages", (route) => route.fulfill(broken));

    await retryButton(page).click();

    await expect(alert(page)).toContainText("답 다시 받기를 눌러 주세요.");
    await expect(retryButton(page)).toHaveAttribute("aria-disabled", "false");
    await expectLines(page, [`나${READING_CLUB.why}`]);
    await expect(draft(page)).toHaveValue("적던 말");
  });
}

test("답을 받는 도중에 닫은 대화를 다시 열면 AI 를 부르지 않고, 답 다시 받기가 보인다", async ({ page, qara }) => {
  await setScript(qara.server, { chunks: ["받다 만"], hold: true });
  await openNewInstance(page, qara.web.url);
  await expectLines(page, [`나${READING_CLUB.why}`, "AI받다 만"]);
  await expect(retryButton(page)).toHaveCount(0);

  await page.reload();

  await expect(retryButton(page)).toBeVisible();
  await expect(alert(page)).toHaveCount(0);
  await page.waitForTimeout(300);
  await expectCalls(qara.server, 1);
  await setScript(qara.server, { chunks: ["네"] });
  await retryButton(page).click();
  await expectLines(page, [`나${READING_CLUB.why}`, "AI네"]);
  await expect(retryButton(page)).toHaveCount(0);
});
