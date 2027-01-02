import { expect, type FrameLocator, type Locator, type Page } from "@playwright/test";
import { agreeTo, openWithProposals } from "./agreement-steps";
import { setScript } from "./ai-steps";
import { expectAgreementsRead, expectStarted, lines, say } from "./conversation-steps";
import type { Qara } from "./fixtures";
import { openNewInstance } from "./instance-steps";
import { agreeInDefinition, confirm, openStage } from "./recheck-steps";

/** 새 인스턴스의 프로토타입 단계를 열고, 말을 보내면 AI 가 이 제안들을 하게 한다. */
export async function openPrototype(
  page: Page,
  qara: Qara,
  ...sentences: readonly string[]
): Promise<void> {
  await openNewInstance(page, qara.web.url);
  await expectStarted(page);
  const marked = sentences.map((sentence) => `\n[제안] ${sentence}`);
  await setScript(qara.server, { chunks: ["그렇군요.", ...marked] });
  await openStage(page, 2, "프로토타입");
  await expectAgreementsRead(page);
}

/** 프로토타입을 만드는 버튼. */
export function makeButton(page: Page): Locator {
  return page.getByRole("button", { name: "프로토타입 만들기" });
}

/** 만들어진 버전들. */
export function versions(page: Page): Locator {
  return page.getByRole("list", { name: "만들어진 프로토타입" }).getByRole("listitem");
}

/** 문제정의에 합의를 하나 남긴 새 인스턴스의 프로토타입 단계를 연다. 아무것도 확정하지 않았다. */
export async function openReadyPrototype(page: Page, qara: Qara): Promise<void> {
  await openWithProposals(page, qara, "하나");
  await openStage(page, 1, "문제정의");
  await say(page, "모임장이요");
  await agreeTo(page, "하나");
  await openStage(page, 2, "프로토타입");
  await expect(makeButton(page)).toBeEnabled();
  // 대화는 버전을 읽은 뒤에 읽는다. 다 읽기 전에 서버를 끄거나 말을 세면 결과가 그때그때 다르다.
  await expect(lines(page)).not.toHaveCount(0);
  await expectAgreementsRead(page);
}

/** 온전한 프로토타입 문서. */
export function documentOf(body: string): string {
  return `<!DOCTYPE html><html lang="ko"><body>${body}</body></html>`;
}

/** 이 내용의 프로토타입을 버전 1 로 만든 프로토타입 단계를 연다. */
export async function openMadePrototype(page: Page, qara: Qara, body: string): Promise<void> {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: [documentOf(body)] });
  await makeButton(page).click();
  await expect(versions(page)).toHaveCount(1);
  await expect(lines(page).last()).toHaveText(/^AI버전 1 이 생겼습니다/);
}

/** 문제정의를 확정해, 저절로 만들어진 프로토타입 버전 1 이 있는 단계를 연다. */
export async function openMadeByConfirming(page: Page, qara: Qara): Promise<void> {
  await agreeInDefinition(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await confirm(page, "문제정의", "프로토타입");
  await expect(versions(page)).toHaveCount(1);
}

/** 연 인스턴스의 프로토타입 문서 주소. */
export function documentUrl(page: Page, number: number): string {
  return `${page.url()}/versions/${number}/document`;
}

/** 프로토타입을 띄우는 보기 창. */
export function viewer(page: Page): Locator {
  return page.getByRole("dialog", { name: "프로토타입 보기" });
}

/** 보기 창에 띄운 프로토타입의 안. */
export function inside(page: Page): FrameLocator {
  return viewer(page).frameLocator("iframe");
}

/** 이 번호의 버전을 보기 창에 띄우는 버튼. */
export function openButton(page: Page, number: number): Locator {
  return page.getByRole("button", { name: `버전 ${number} 열어 보기` });
}

/** 만드는 중이고, 답의 조각이 오기 시작했다. 0자일 때는 AI 를 아직 부르지 않았을 수 있다. */
export async function expectWriting(page: Page): Promise<void> {
  await expect(page.getByText(/지금까지 [1-9][\d,]*자를 받았습니다\./)).toBeVisible();
}

/** 이 답이 올 때 고칠 점을 적어 보낸다. 끝나는 것은 기다리지 않는다. */
export async function giveFeedback(page: Page, qara: Qara, feedback: string, answer: string): Promise<void> {
  await setScript(qara.server, { chunks: [answer] });
  await say(page, feedback);
}

/** 버전이 되지 못한 마지막 피드백으로 다시 만드는 버튼. */
export function retryButton(page: Page): Locator {
  return page.getByRole("button", { name: "이 피드백으로 다시 만들기" });
}

/** 보기 창에서 이 번호의 버전을 고르는 것. */
export function versionChoice(page: Page, number: number): Locator {
  return viewer(page).getByRole("radio", { name: `버전 ${number}`, exact: true });
}

/** 지금의 합의로 프로토타입을 처음부터 다시 만드는 버튼. */
export function remakeButton(page: Page): Locator {
  return page.getByRole("button", { name: "문제정의로 다시 만들기" });
}
