import { expect, type Locator, type Page } from "@playwright/test";
import { proposal } from "./agreement-steps";
import { release, setScript } from "./ai-steps";
import { expectStarted, lines, say, sendButton } from "./conversation-steps";
import { test } from "./fixtures";
import { openNewInstance } from "./instance-steps";
import type { LocalProcess } from "./local-process";

const LONG = Array.from({ length: 80 }, (_, index) => `${index}번째 줄`).join("\n");

/** 답이 끝나면 이름표로 보이는 제안들. 끝날 때 대화가 40px 넘게 길어진다. */
const PROPOSALS = Array.from({ length: 5 }, (_, index) => `\n[제안] 제안 ${index}`).join("");

test.beforeEach(async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await expectStarted(page);
});

/** 주고받은 말이 보이는 자리. */
function log(page: Page): Locator {
  return page.getByRole("log");
}

/** 대화 자리의 스크롤 위치와, 아래로 남은 길이와, 대화의 길이. */
type Position = { readonly top: number; readonly below: number; readonly height: number };

/** 화면이 바뀐 것을 다 따라간 뒤의 위치. */
async function position(page: Page): Promise<Position> {
  return log(page).evaluate(async (box) => {
    const frame = (): Promise<number> => new Promise(requestAnimationFrame);
    await frame();
    await frame();
    const { scrollTop: top, scrollHeight: height } = box;
    return { top, below: height - top - box.clientHeight, height };
  });
}

/** 대화의 끝이 보인다. */
async function expectAtEnd(page: Page): Promise<void> {
  await expect.poll(async () => (await position(page)).below).toBeLessThan(2);
}

/** 대화를 이 위치로 옮긴다. 끝보다 크면 끝으로 간다. */
async function scrollTo(page: Page, top: number): Promise<void> {
  await log(page).evaluate((box, to) => box.scrollTo({ top: to }), top);
}

/** 스크롤 알림이 화면의 코드에 닿지 않게 한다. 알림은 위치가 바뀐 다음 프레임에 오므로, 아직 오지 않은 때를 붙들어 둔다. */
async function holdScrollNotices(page: Page): Promise<void> {
  await page.evaluate(() => {
    const hold = (event: Event): void => {
      if (event.isTrusted) event.stopImmediatePropagation();
    };
    window.addEventListener("scroll", hold, true);
  });
}

/** 대화가 바뀌자마자 스크롤 알림이 오게 한다. 앞서 옮긴 것의 알림이 늦게 온 때를 흉내 낸다. */
async function notifyOnChange(page: Page): Promise<void> {
  await log(page).evaluate((box) => {
    const notify = (): boolean => box.dispatchEvent(new Event("scroll"));
    new MutationObserver(notify).observe(box, { childList: true, subtree: true });
  });
}

/** 긴 답이 다 왔지만 아직 끝나지 않았고, 대화의 끝이 보이는 데까지 간다. */
async function openUnfinished(page: Page, server: LocalProcess): Promise<void> {
  await setScript(server, { chunks: [LONG + PROPOSALS], hold: true });
  await say(page, "길게요");
  await expect(lines(page)).toHaveCount(4);
  await expectAtEnd(page);
}

/** 멈춘 답을 끝내고, 제안이 붙어 대화가 길어진 것을 본다. */
async function finishLonger(page: Page, server: LocalProcess): Promise<void> {
  const before = await position(page);
  await release(server);
  await expect(proposal(page, "제안 4")).toBeAttached();
  await expect(sendButton(page)).toBeVisible();
  expect((await position(page)).height - before.height).toBeGreaterThan(40);
}

test("올린 바로 뒤에 답이 끝나도 올린 자리에 있다", async ({ page, qara }) => {
  await openUnfinished(page, qara.server);

  await holdScrollNotices(page);
  await scrollTo(page, 0);
  await finishLonger(page, qara.server);

  expect((await position(page)).top).toBe(0);
});

test("올린 바로 뒤에 조각이 더 와도 올린 자리에 있다", async ({ page, qara }) => {
  const chunks = [LONG, "\n더 온 조각"];
  await setScript(qara.server, { chunks, interval_ms: 1_000, hold: true });
  await say(page, "길게요");
  await expect(log(page)).toContainText("79번째 줄");
  await expectAtEnd(page);

  await holdScrollNotices(page);
  await scrollTo(page, 0);

  await expect(log(page)).toContainText("더 온 조각");
  expect((await position(page)).top).toBe(0);
  await release(qara.server);
});

test("끝을 보고 있으면 답이 끝나며 길어져도 끝이 보인다", async ({ page, qara }) => {
  await openUnfinished(page, qara.server);

  await finishLonger(page, qara.server);

  await expectAtEnd(page);
});

test("올렸다가 다시 끝으로 내려오면 다시 따라 내려간다", async ({ page, qara }) => {
  await openUnfinished(page, qara.server);
  await scrollTo(page, 0);
  expect((await position(page)).top).toBe(0);

  await scrollTo(page, 1_000_000);
  await finishLonger(page, qara.server);

  await expectAtEnd(page);
});

for (const [moment, heldNotices] of [["올려 둔 채", false], ["올린 바로 뒤에", true]] as const) {
  test(`${moment} 내가 말을 보내면 끝으로 간다`, async ({ page, qara }) => {
    await setScript(qara.server, { chunks: [LONG] });
    await say(page, "길게요");
    await expect(lines(page)).toHaveCount(4);
    await expect(sendButton(page)).toBeVisible();
    await expectAtEnd(page);
    if (heldNotices) await holdScrollNotices(page);
    await scrollTo(page, 0);
    expect((await position(page)).top).toBe(0);

    await setScript(qara.server, { chunks: ["조각"], hold: true });
    await say(page, "또요");

    await expect(lines(page)).toHaveCount(6);
    await expectAtEnd(page);
    await release(qara.server);
  });
}

test("끝으로 내린 것의 알림이 다음 말보다 늦게 와도 계속 따라 내려간다", async ({ page, qara }) => {
  await openUnfinished(page, qara.server);

  await notifyOnChange(page);
  await finishLonger(page, qara.server);

  await expectAtEnd(page);
});

test("다시 끝으로 내려온 바로 뒤에 답이 끝나도 따라 내려간다", async ({ page, qara }) => {
  await openUnfinished(page, qara.server);
  await scrollTo(page, 0);
  expect((await position(page)).top).toBe(0);

  await holdScrollNotices(page);
  await notifyOnChange(page);
  await scrollTo(page, 1_000_000);
  await finishLonger(page, qara.server);

  await expectAtEnd(page);
});
