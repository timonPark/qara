import { expect } from "@playwright/test";
import { release, setScript } from "./ai-steps";
import { draft, expectCalls, expectLines, expectStarted, lines, say, sendButton, STARTED } from "./conversation-steps";
import { test } from "./fixtures";
import { openNewInstance } from "./instance-steps";

test.beforeEach(async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await expectStarted(page);
});

test("빈칸뿐인 말은 보내지지 않는다", async ({ page }) => {
  const sent: string[] = [];
  page.on("request", (request) => sent.push(`${request.method()} ${request.url()}`));

  for (const blank of ["", "  \n "]) await say(page, blank);

  await page.waitForTimeout(300);
  expect(sent.filter((request) => request.startsWith("POST"))).toEqual([]);
  await expectStarted(page);
});

test("답을 기다리는 동안 기다린다는 것이 보이고, 두 번 눌러도 한 번만 보내진다", async ({ page, qara }) => {
  await setScript(qara.server, { chunks: ["네"], hold: true });
  await draft(page).fill("주말마다요");

  await sendButton(page).dblclick();

  await expect(page.getByRole("status")).toHaveText("AI 의 답을 기다리는 중입니다.");
  const waiting = page.getByRole("button", { name: "기다리는 중" });
  await expect(waiting).toHaveAttribute("aria-disabled", "true");
  await draft(page).fill("다음에 할 말");
  await draft(page).press("Enter");
  await expect(draft(page)).toHaveValue("다음에 할 말");
  await expectCalls(qara.server, 2);
  await release(qara.server);
  await expect(sendButton(page)).toHaveAttribute("aria-disabled", "false");
  await expect(page.getByRole("status")).toHaveText("");
  await expectLines(page, [...STARTED, "나주말마다요", "AI네"]);
  await expectCalls(qara.server, 2);
});

test("Enter 로 보내고 Shift+Enter 로 줄을 바꾼다. 한글을 조합하는 Enter 는 보내지 않는다", async ({ page }) => {
  await draft(page).fill("첫 줄");
  await draft(page).press("Shift+Enter");
  await draft(page).pressSequentially("둘째 줄");
  for (const composing of [{ isComposing: true }, { keyCode: 229 }]) {
    await draft(page).dispatchEvent("keydown", { key: "Enter", ...composing });
  }
  await expect(draft(page)).toHaveValue("첫 줄\n둘째 줄");

  await draft(page).press("Enter");

  await expect(draft(page)).toHaveValue("");
  await expect(lines(page).nth(2)).toHaveText("나첫 줄 둘째 줄");
  expect(await lines(page).nth(2).innerText()).toContain("첫 줄\n둘째 줄");
});

test("태그는 내 말에서도 AI 의 답에서도 글자 그대로 보인다", async ({ page, qara }) => {
  const tagged = "<b>굵게</b>";
  await setScript(qara.server, { chunks: [tagged] });

  await say(page, tagged);

  await expectLines(page, [...STARTED, `나${tagged}`, `AI${tagged}`]);
  await expect(lines(page).locator("b")).toHaveCount(0);
});

test("긴 답이 와도 입력창과 끝이 보이고, 올려 읽는 동안은 따라 내려가지 않는다", async ({ page, qara }) => {
  const long = Array.from({ length: 80 }, (_, index) => `${index}번째 줄`).join("\n");
  await setScript(qara.server, { chunks: [long] });
  await say(page, "길게요");
  await expect(lines(page)).toHaveCount(4);
  const log = page.getByRole("log");
  const below = (): Promise<number> =>
    log.evaluate((box) => box.scrollHeight - box.scrollTop - box.clientHeight);
  await expect(draft(page)).toBeInViewport({ ratio: 1 });
  await expect.poll(below).toBeLessThan(2);

  await setScript(qara.server, { chunks: ["조각"], hold: true });
  await say(page, "또요");
  await expect(lines(page)).toHaveCount(6);
  // 조각이 보인 뒤 끝으로 내려가기까지 틈이 있다. 그 전에 올리면 다시 끌려 내려간다.
  await expect.poll(below).toBeLessThan(2);
  await log.evaluate((box) => box.scrollTo({ top: 0 }));
  await release(qara.server);
  await expect(sendButton(page)).toBeVisible();
  expect(await log.evaluate((box) => box.scrollTop)).toBe(0);
});
