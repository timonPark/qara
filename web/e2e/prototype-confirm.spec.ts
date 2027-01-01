import { expect, type Locator, type Page } from "@playwright/test";
import { setScript } from "./ai-steps";
import { test } from "./fixtures";
import { mainButtons, stageLinks } from "./instance-steps";
import { documentOf, makeButton, openReadyPrototype, versions } from "./prototype-steps";
import { confirm, openStage } from "./recheck-steps";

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
