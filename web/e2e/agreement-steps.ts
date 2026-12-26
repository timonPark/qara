import { expect, type Locator, type Page } from "@playwright/test";
import { setScript } from "./ai-steps";
import type { Qara } from "./fixtures";
import { openNewInstance } from "./instance-steps";

/** 대화에 있는, 아직 합의하지 않은 제안의 이름표. */
export function proposal(page: Page, text: string): Locator {
  return page.getByRole("log").getByRole("button", { name: `제안 ${text}`, exact: true });
}

/** 대화에 있는, 합의한 제안의 이름표. */
export function agreedLabel(page: Page, text: string): Locator {
  return page.getByRole("log").getByRole("button", { name: `합의 ${text}`, exact: true });
}

/** 결과물 자리의 합의 목록. */
export function agreements(page: Page): Locator {
  return page.getByRole("list", { name: "합의한 것" }).getByRole("listitem");
}

/** 새 계정의 인스턴스에서 AI 가 이 제안들을 한 데까지 간다. */
export async function openWithProposals(
  page: Page,
  { web, server }: Pick<Qara, "web" | "server">,
  ...sentences: readonly string[]
): Promise<void> {
  const marked = sentences.map((sentence) => `\n[제안] ${sentence}`);
  await setScript(server, { chunks: ["그렇군요.", ...marked] });
  await openNewInstance(page, web.url);
  await expect(proposal(page, sentences[0])).toBeVisible();
}

/** 결과물 자리의 버린 합의 목록. */
export function discarded(page: Page): Locator {
  return page.getByRole("list", { name: "버린 합의" }).getByRole("listitem");
}

/** 목록에 보이는 문장이 차례로 이것들뿐이다. 합의에는 체크가 붙어 있다. */
export async function expectSentences(items: Locator, expected: readonly string[]): Promise<void> {
  await expect(items.getByRole("paragraph")).toHaveText([...expected]);
}

/** 이 문장의 합의에 있는 버튼. */
export function buttonOf(items: Locator, sentence: string, name: string): Locator {
  return items.filter({ hasText: sentence }).getByRole("button", { name });
}

/** 제안들을 차례로 눌러 합의한다. */
export async function agreeTo(page: Page, ...sentences: readonly string[]): Promise<void> {
  for (const sentence of sentences) {
    await proposal(page, sentence).click();
    await expect(agreements(page).filter({ hasText: sentence })).toBeVisible();
  }
}
