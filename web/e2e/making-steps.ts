import { expect, type Locator, type Page } from "@playwright/test";
import { aiCalls } from "./ai-steps";
import type { Qara } from "./fixtures";

/** 만들기를 멈추는 버튼. */
export function stopButton(page: Page): Locator {
  return page.getByRole("button", { name: "멈추기" });
}

/** 마지막 AI 호출이 도중에 멈췄는가. */
export async function isLastCallStopped(qara: Qara): Promise<boolean | undefined> {
  return (await aiCalls(qara.server)).at(-1)?.stopped;
}

/** 가짜 AI 가 지금까지 불린 횟수. */
export async function countCalls(qara: Qara): Promise<number> {
  return (await aiCalls(qara.server)).length;
}

/** 만드는 중이라는 안내. */
export function makingStatus(page: Page, doing: string): Locator {
  return page.getByRole("status").filter({ hasText: doing });
}

/** 만드는 중이고, 다른 화면을 봐도 계속한다는 것이 보인다. */
export async function expectMakingGoesOn(page: Page, doing: string): Promise<void> {
  await expect(makingStatus(page, doing)).toContainText("다른 화면을 봐도 계속 만듭니다.");
}
