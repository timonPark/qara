import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { CONCLUSION, confirmPrdButton, openWrittenPrd, prd, prdAbout, prdVersion } from "./prd-steps";
import { giveFeedback } from "./prototype-steps";

test("버전이 둘 이상이면 골라 이전 PRD 전체를 보고, 버전마다 번호와 피드백이 보인다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await expect(page.getByRole("radio")).toHaveCount(0);
  await giveFeedback(page, qara, "줄여 주세요", prdAbout("짧은 웹앱을 만든다."));

  await expect(prdVersion(page, 2)).toBeChecked();
  await expect(prdVersion(page, 2)).toHaveAccessibleName(/피드백 반영: 줄여 주세요/);
  await expect(prdVersion(page, 1)).toHaveAccessibleName(/프로토타입까지 정한 내용으로 씀/);

  await prdVersion(page, 1).check();

  await expect(prd(page)).toContainText(CONCLUSION);
  await expect(prd(page).getByRole("heading")).toHaveCount(9);
  await expect(prd(page)).not.toContainText("짧은 웹앱을 만든다.");
});

test("이전 버전을 보는 동안에는 그렇다고 보이고, 최신 버전을 골라야 확정할 수 있다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await giveFeedback(page, qara, "줄여 주세요", prdAbout("짧은 웹앱을 만든다."));
  await expect(prdVersion(page, 2)).toBeChecked();

  await prdVersion(page, 1).check();

  await expect(prd(page)).toContainText("○ 이전 버전");
  await expect(prd(page)).not.toContainText("검토 중");
  await expect(confirmPrdButton(page)).toBeDisabled();
  await expect(confirmPrdButton(page)).toHaveAccessibleDescription("최신 버전(버전 2)을 고르면 확정할 수 있습니다.");
  await prdVersion(page, 2).check();
  await expect(prd(page)).toContainText("○ 검토 중");
  await expect(confirmPrdButton(page)).toBeEnabled();
});

test("이전 버전을 보다가 피드백을 보내면 새로 생긴 버전이 보인다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await giveFeedback(page, qara, "줄여 주세요", prdAbout("짧은 웹앱을 만든다."));
  await expect(prdVersion(page, 2)).toBeChecked();
  await prdVersion(page, 1).check();
  await expect(prd(page)).toContainText(CONCLUSION);

  await giveFeedback(page, qara, "더 줄여 주세요", prdAbout("더 짧은 웹앱을 만든다."));

  await expect(prd(page)).toContainText("더 짧은 웹앱을 만든다.");
  await expect(prdVersion(page, 3)).toBeChecked();
});

test("이전 버전을 불러오지 못하면 할 일이 보이고, 최신 버전은 다시 볼 수 있다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await giveFeedback(page, qara, "줄여 주세요", prdAbout("짧은 웹앱을 만든다."));
  await expect(prdVersion(page, 2)).toBeChecked();
  await page.route("**/stages/prd/versions/1", (route) =>
    route.fulfill({ status: 500, json: { error: "internal" } }),
  );

  await prdVersion(page, 1).check();

  await expect(page.getByRole("main").getByRole("alert")).toContainText("PRD 를 불러오지 못했어요");
  await prdVersion(page, 2).check();
  await expect(prd(page)).toContainText("짧은 웹앱을 만든다.");
});

test("여러 줄로 적은 피드백은 적은 그대로 줄을 바꿔 보인다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);

  await giveFeedback(page, qara, "줄여 주세요\n그리고 쉽게", prdAbout("짧은 웹앱을 만든다."));

  const note = page.getByText("피드백 반영: 줄여 주세요");
  expect(await note.evaluate((one: HTMLElement) => one.innerText)).toBe("피드백 반영: 줄여 주세요\n그리고 쉽게");
});

test("초점을 받지 않고 버전을 골라도 문서가 초점을 가져가지 않는다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await giveFeedback(page, qara, "줄여 주세요", prdAbout("짧은 웹앱을 만든다."));
  await expect(prdVersion(page, 2)).toBeChecked();

  // Safari 는 마우스로 누른 라디오에 초점을 주지 않는다.
  for (const [number, shown] of [[1, CONCLUSION], [2, "짧은 웹앱을 만든다."]] as const) {
    await prdVersion(page, number).evaluate((radio: HTMLInputElement) => {
      (document.activeElement as HTMLElement | null)?.blur();
      radio.click();
    });
    await expect(prd(page)).toContainText(shown);
    await expect(prd(page)).not.toBeFocused();
  }
});

test("새 버전이 생기면 그 버전의 카드와 문서의 상태가 함께 보인다", async ({ page, qara }) => {
  // 카드가 한 줄에 하나라, 셋이면 카드 자리를 넘긴다.
  await page.setViewportSize({ width: 1000, height: 800 });
  await openWrittenPrd(page, qara);

  for (const number of [2, 3, 4, 5]) {
    await giveFeedback(page, qara, `${number}번째로 줄여 주세요`, prdAbout(`${number}번째 웹앱을 만든다.`));
    await expect(prd(page)).toContainText(`${number}번째 웹앱을 만든다.`);
    await expect(prdVersion(page, number)).toBeInViewport({ ratio: 0.9 });
    await expect(prd(page).getByText("○ 검토 중")).toBeInViewport();
    // 카드를 아래로 넘겨 이전 버전을 보던 중이어도 같다.
    await prdVersion(page, 1).check();
    await expect(prd(page)).toContainText("○ 이전 버전");
  }
});
