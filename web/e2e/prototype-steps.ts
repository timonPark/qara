import type { Page } from "@playwright/test";
import { setScript } from "./ai-steps";
import { expectAgreementsRead, expectStarted } from "./conversation-steps";
import type { Qara } from "./fixtures";
import { openNewInstance } from "./instance-steps";
import { openStage } from "./recheck-steps";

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
