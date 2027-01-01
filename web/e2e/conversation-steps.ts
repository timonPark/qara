import { expect, type Locator, type Page } from "@playwright/test";
import { aiCalls } from "./ai-steps";
import { READING_CLUB } from "./instance-steps";
import type { LocalProcess } from "./local-process";
import { heading } from "./signup-steps";

/** 대본을 정하지 않았을 때 가짜 AI 가 하는 답. */
export const SHORT_ANSWER = "가짜 AI의 답입니다.";

/** 막 만든 인스턴스가 첫 말의 답까지 받은 대화. */
export const STARTED: readonly string[] = [`나${READING_CLUB.why}`, `AI${SHORT_ANSWER}`];

/** 대화의 말 목록. */
function messageList(page: Page): Locator {
  return page.getByRole("log", { name: "주고받은 말" });
}

/** 대화의 말들. 누가 한 말인지와 내용이 함께 보인다. */
export function lines(page: Page): Locator {
  return messageList(page).getByRole("listitem");
}

/** 보이는 말이 차례로 이것들뿐이다. */
export async function expectLines(page: Page, expected: readonly string[]): Promise<void> {
  await expect(lines(page)).toHaveText([...expected]);
}

/** 가짜 AI 가 지금까지 이만큼 불렸다. */
export async function expectCalls(server: LocalProcess, count: number): Promise<void> {
  await expect.poll(async () => (await aiCalls(server)).length).toBe(count);
}

/** 말을 적는 입력창. */
export function draft(page: Page): Locator {
  return page.getByLabel("보낼 말");
}

/** 말을 보내는 버튼. */
export function sendButton(page: Page): Locator {
  return page.getByRole("button", { name: "보내기" });
}

/** 말을 적어 보낸다. */
export async function say(page: Page, body: string): Promise<void> {
  await draft(page).fill(body);
  await sendButton(page).click();
}

/** 막 만든 인스턴스가 첫 말의 답을 끝까지 받았다. 글자가 다 보여도 아직 끝나지 않았을 수 있어 함께 본다. */
export async function expectStarted(page: Page): Promise<void> {
  await expectLines(page, STARTED);
  await expect(sendButton(page)).toBeVisible();
  await expectAgreementsRead(page);
}

/** 연 단계의 대화를 다 읽었다. 결과물과 따로 읽으므로, 결과물이 보여도 아직 읽는 중일 수 있다. 말 목록은 다 읽어야 나온다. */
export async function expectConversationRead(page: Page): Promise<void> {
  await expect(messageList(page)).toBeVisible();
}

/** 결과물 자리의 합의 목록을 다 읽었다. 대화와 따로 읽으므로, 대화가 보여도 아직 읽는 중일 수 있다. 제목은 다 읽어야 나온다. */
export async function expectAgreementsRead(page: Page): Promise<void> {
  await expect(heading(page, "합의한 것")).toBeVisible();
}
