import { expect, type Locator, type Page } from "@playwright/test";
import { release, setScript } from "./ai-steps";
import { say } from "./conversation-steps";
import { type Qara, test } from "./fixtures";
import { mainButtons, stageLinks } from "./instance-steps";
import { documentOf, expectWriting, giveFeedback, makeButton, openReadyPrototype, versions } from "./prototype-steps";
import { agreeInDefinition, confirm, openStage } from "./recheck-steps";

/** 프로토타입 단계를 확정하는 버튼. */
function confirmButton(page: Page): Locator {
  return page.getByRole("button", { name: "프로토타입 확정하기" });
}

test("버전이 없으면 확정할 수 없고, 버전이 있으면 합의가 없어도 확정된다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await openStage(page, 0, "문제인식");
  await page.getByRole("button", { name: "제안 하나" }).click();
  await confirm(page, "문제인식", "문제정의");
  await confirm(page, "문제정의", "프로토타입");
  await expect(confirmButton(page)).toBeDisabled();
  await expect(confirmButton(page)).toHaveAccessibleDescription("프로토타입을 만들면 확정할 수 있습니다.");
  expect(await mainButtons(page)).toEqual(["프로토타입 만들기"]);

  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await makeButton(page).click();
  await expect(versions(page)).toHaveCount(1);
  await expect(confirmButton(page)).toBeEnabled();
  expect(await mainButtons(page)).toEqual(["프로토타입 확정하기"]);
  await confirmButton(page).click();

  await expect(stageLinks(page).nth(2)).toHaveText(/프로토타입확정/);
  await expect(stageLinks(page).nth(3)).toHaveText(/PRD진행 중/);
});

/** 문제인식과 문제정의를 확정하고 버전 1 을 만든 프로토타입 단계를 연다. */
async function openConfirmable(page: Page, qara: Qara): Promise<void> {
  await agreeInDefinition(page, qara);
  await confirm(page, "문제정의", "프로토타입");
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await makeButton(page).click();
  await expect(confirmButton(page)).toBeEnabled();
}

test("피드백을 반영하는 동안에는 확정할 수 없고 까닭이 보인다", async ({ page, qara }) => {
  await openConfirmable(page, qara);
  await setScript(qara.server, { chunks: [documentOf("큰 달력")], hold: true });

  await say(page, "키워 주세요");
  await expectWriting(page);

  await expect(confirmButton(page)).toBeDisabled();
  await expect(confirmButton(page)).toHaveAccessibleDescription("새 버전을 다 만든 뒤에 확정할 수 있습니다.");
  await release(qara.server);
  await expect(versions(page)).toHaveCount(2);
  await expect(confirmButton(page)).toBeEnabled();
});

test("확정한 단계에서 피드백으로 새 버전이 생겨도 확정된 그대로다", async ({ page, qara }) => {
  await openConfirmable(page, qara);
  await confirm(page, "프로토타입", "PRD");
  await openStage(page, 2, "프로토타입");
  await expect(versions(page)).toHaveCount(1);

  await giveFeedback(page, qara, "키워 주세요", documentOf("큰 달력"));

  await expect(versions(page)).toHaveCount(2);
  await expect(stageLinks(page).nth(2)).toHaveText(/프로토타입확정/);
});
