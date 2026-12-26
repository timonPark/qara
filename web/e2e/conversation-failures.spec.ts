import { expect } from "@playwright/test";
import { aiCalls, setScript } from "./ai-steps";
import { draft, expectCalls, expectLines, expectStarted, say } from "./conversation-steps";
import { test } from "./fixtures";
import { openNewInstance, READING_CLUB, stageLinks } from "./instance-steps";
import { expectAlert } from "./signup-steps";

const KIND_TITLES = {
  not_configured: "AI 연결에 필요한 값이 맞지 않아요",
  cli_unavailable: "구독으로 쓰는 AI 프로그램을 실행하지 못했어요",
  rate_limited: "AI 의 사용 한도에 걸렸어요",
  truncated: "답이 끝까지 오지 않았어요",
  other: "AI 의 답을 받지 못했어요",
};

for (const [kind, title] of Object.entries(KIND_TITLES)) {
  test(`AI 가 ${kind} 로 답하지 못하면 내 말만 남고, 그 종류의 안내가 보인다`, async ({ page, qara }) => {
    await setScript(qara.server, { chunks: ["받다 만"], failure: { kind } });
    await openNewInstance(page, qara.web.url);

    await expectAlert(page, title, "다시 해 주세요.");
    await expectLines(page, [`나${READING_CLUB.why}`]);
    await expect(page.getByRole("main")).not.toContainText(kind);
    await expect(page.getByRole("button", { name: "답 다시 받기" })).toBeVisible();
    const inSettings = ["not_configured", "cli_unavailable"].includes(kind);
    await expect(page.getByRole("link", { name: "AI 설정 열기" })).toHaveCount(inSettings ? 1 : 0);

    await setScript(qara.server, { chunks: ["네"] });
    await say(page, "다시요");
    await expectLines(page, [`나${READING_CLUB.why}`, "나다시요", "AI네"]);
    await expect(page.getByText(title)).toHaveCount(0);
  });
}

test("아직 쓸 수 없는 연결이면 다른 것을 고르러 AI 설정 화면으로 갈 수 있다", async ({ page, qara }) => {
  await setScript(qara.server, { failure: { kind: "other", detail: "adapter_missing" } });
  await openNewInstance(page, qara.web.url);

  await expectAlert(page, "아직 쓸 수 없는 연결이에요", "AI 설정 열기");
});

test("대화가 너무 길어 답하지 못하면, 줄일 수 없는 글을 줄이라고 하지 않는다", async ({ page, qara }) => {
  await setScript(qara.server, { failure: { kind: "other", detail: "input_too_long" } });
  await openNewInstance(page, qara.web.url);

  await expectAlert(page, "대화가 너무 길어요", "AI 설정에서 다른 AI 를 고른 뒤");
  await expect(page.getByRole("link", { name: "AI 설정 열기" })).toBeVisible();
});

test("서버가 꺼져 말을 보내지 못하면 적은 말이 입력창에 돌아온다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await expectStarted(page);
  await qara.server.stop();

  await say(page, "주말마다요");

  await expectAlert(page, "서버에 연결하지 못했어요", "보내기를 다시 눌러 주세요.");
  await expect(draft(page)).toHaveValue("주말마다요");
  await expectStarted(page);
});

test("대화를 불러오지 못하면 비어 있는 척하지 않고 알려 준다", async ({ page, qara }) => {
  await page.route("**/stages/problem/messages", (route) => route.fulfill({ status: 500 }));
  await openNewInstance(page, qara.web.url);

  await expectAlert(page, "대화를 불러오지 못했어요", "화면을 새로 고쳐 주세요.");
  await expect(draft(page)).toHaveCount(0);

  // 만들고 넘어온 그때는 지났으므로, 다시 열어도 저절로 AI 를 부르지 않는다.
  await page.unroute("**/stages/problem/messages");
  await page.reload();
  await expectLines(page, [`나${READING_CLUB.why}`]);
  await page.waitForTimeout(300);
  await expectCalls(qara.server, 0);
});

test("대화를 읽는 동안 불러오는 중이라고 보인다", async ({ page, qara }) => {
  let answer = (): void => undefined;
  const held = new Promise<void>((resolve) => (answer = resolve));
  await page.route("**/stages/problem/messages", async (route) => {
    await held;
    await route.continue();
  });
  await openNewInstance(page, qara.web.url);

  await expect(page.getByRole("status")).toHaveText("대화를 불러오는 중입니다.");
  answer();
  await expectStarted(page);
});

test("답이 오는 도중에 화면을 벗어나면 AI 도 멈추고, 받다 만 답은 남지 않는다", async ({ page, qara }) => {
  await setScript(qara.server, { chunks: ["받다 만"], hold: true });
  await openNewInstance(page, qara.web.url);
  await expectLines(page, [`나${READING_CLUB.why}`, "AI받다 만"]);

  await stageLinks(page).nth(1).click();

  await expect.poll(async () => (await aiCalls(qara.server))[0]?.stopped).toBe(true);
  await page.goBack();
  await expectLines(page, [`나${READING_CLUB.why}`]);
});
