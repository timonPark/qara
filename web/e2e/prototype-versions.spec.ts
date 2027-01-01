import { expect, type Page } from "@playwright/test";
import { type Qara, test } from "./fixtures";
import { documentOf, giveFeedback, inside, openButton, openMadePrototype, versionChoice, versions, viewer } from "./prototype-steps";

/** 버전 셋이 있는 프로토타입 단계를 연다. */
async function openThreeVersions(page: Page, qara: Qara): Promise<void> {
  await openMadePrototype(page, qara, "<h1>첫 화면</h1>");
  await giveFeedback(page, qara, "키워 주세요", documentOf("<h1>둘째 화면</h1>"));
  await expect(versions(page)).toHaveCount(2);
  await giveFeedback(page, qara, "줄여 주세요", documentOf("<h1>셋째 화면</h1>"));
  await expect(versions(page)).toHaveCount(3);
}

test("이전 버전을 열면 그때의 화면이 보이고, 보기 창에서 다른 버전으로 바꿔 본다", async ({ page, qara }) => {
  await openThreeVersions(page, qara);

  await openButton(page, 1).click();

  await expect(inside(page).getByRole("heading", { name: "첫 화면" })).toBeVisible();
  await expect(viewer(page)).toContainText("독서 모임 버전 1");
  await expect(viewer(page)).toContainText("문제정의에서 합의한 것으로 만듦");
  await expect(versionChoice(page, 1)).toBeChecked();

  await versionChoice(page, 2).click();

  await expect(inside(page).getByRole("heading", { name: "둘째 화면" })).toBeVisible();
  await expect(viewer(page)).toContainText("독서 모임 버전 2");
  await expect(viewer(page)).toContainText("피드백 반영: 키워 주세요");
  await expect(versionChoice(page, 2)).toBeChecked();
  await expect(versionChoice(page, 1)).not.toBeChecked();
});

test("버전을 바꿔 본 뒤 브라우저에서 뒤로 가면 앞 버전이 아니라 앞 화면으로 간다", async ({ page, qara }) => {
  await openThreeVersions(page, qara);
  const entries = await page.evaluate(() => history.length);

  await openButton(page, 1).click();
  await versionChoice(page, 3).click();
  await expect(inside(page).getByRole("heading", { name: "셋째 화면" })).toBeVisible();

  expect(await page.evaluate(() => history.length)).toBe(entries);
});

test("버전이 하나뿐이면 고르는 것이 보이지 않는다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "<h1>첫 화면</h1>");

  await openButton(page, 1).click();

  await expect(inside(page).getByRole("heading", { name: "첫 화면" })).toBeVisible();
  await expect(viewer(page).getByRole("radio")).toHaveCount(0);
});
