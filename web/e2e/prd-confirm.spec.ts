import { expect, type Locator, type Page } from "@playwright/test";
import { test } from "./fixtures";
import { mainButtons, stageLinks } from "./instance-steps";
import { openReadyPrd, openWrittenPrd, prd } from "./prd-steps";
import { openStage, rewrite } from "./recheck-steps";
import { heading } from "./signup-steps";

/** PRD 단계를 확정하는 버튼. */
function confirmButton(page: Page): Locator {
  return page.getByRole("button", { name: "PRD 확정하기" });
}

test("버전이 없으면 확정할 수 없고 까닭이 보인다", async ({ page, qara }) => {
  await openReadyPrd(page, qara);

  await expect(confirmButton(page)).toBeDisabled();
  await expect(confirmButton(page)).toHaveAccessibleDescription("PRD 를 쓰면 확정할 수 있습니다.");
});

test("확정하면 그 자리에서 결과 문서의 상태가 확정으로 바뀐다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  expect(await mainButtons(page)).toEqual(["PRD 확정하기"]);

  await confirmButton(page).click();

  await expect(prd(page).getByText("✓ 확정")).toBeInViewport();
  await expect(heading(page, "PRD 대화")).toBeVisible();
  await expect(confirmButton(page)).toHaveCount(0);
  await expect(stageLinks(page).nth(3)).toHaveText(/PRD확정/);
});

test("PRD 가 있으면 앞 단계의 합의를 고칠 때 확정하지 않았어도 다시 확인이 보인다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await openStage(page, 1, "문제정의");
  await rewrite(page, "하나", "고친 것");
  await openStage(page, 3, "PRD");

  await expect(prd(page).getByText("! 다시 확인")).toBeVisible();
  await expect(page.getByText("문제정의 단계의 합의가 바뀌었어요")).toBeVisible();
});
