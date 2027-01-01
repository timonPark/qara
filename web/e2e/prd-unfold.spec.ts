import { expect, type Page } from "@playwright/test";
import { draft, lines } from "./conversation-steps";
import { test } from "./fixtures";
import { mainButtons } from "./instance-steps";
import {
  confirmPrdButton,
  downloadPrdButton,
  downloadPrototypeButton,
  openConfirmedPrd,
  openWrittenPrd,
  prd,
  prdAbout,
  unfoldingButton,
} from "./prd-steps";
import { giveFeedback } from "./prototype-steps";
import { confirmAside, openStage, rewrite } from "./recheck-steps";
import { heading } from "./signup-steps";

test("확정하면 대화창이 치워지고 PRD 가 화면 전체에 펼쳐지며, 내려받는 버튼 둘이 보인다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await expect(downloadPrdButton(page)).toHaveCount(0);
  await expect(downloadPrototypeButton(page)).toHaveCount(0);

  await confirmPrdButton(page).click();

  await expect(heading(page, "PRD 대화")).toBeHidden();
  await expect(draft(page)).toBeHidden();
  const width = page.viewportSize()?.width ?? 0;
  expect((await prd(page).boundingBox())?.width).toBeGreaterThan(width * 0.9);
  // PRD 가 창보다 길어도 버튼을 찾아 내려가지 않는다.
  await expect(prd(page).getByText("✓ 확정")).toBeInViewport();
  await expect(downloadPrdButton(page)).toBeInViewport({ ratio: 1 });
  await expect(downloadPrototypeButton(page)).toBeInViewport({ ratio: 1 });
  expect(await mainButtons(page)).toEqual(["PRD 내려받기 (.md)"]);
});

test("펼친 화면에서 대화로 돌아가 적던 말을 이어 적고, 다시 펼칠 수 있다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await draft(page).fill("적던 말");
  await confirmPrdButton(page).click();

  await unfoldingButton(page, "대화로 돌아가기").click();

  await expect(heading(page, "PRD 대화")).toBeVisible();
  await expect(draft(page)).toHaveValue("적던 말");
  await expect(draft(page)).toBeEditable();
  await expect(downloadPrdButton(page)).toBeVisible();
  await unfoldingButton(page, "전체 화면으로 보기").click();
  await expect(draft(page)).toBeHidden();
});

test("확정한 PRD 를 다시 열면 펼쳐져 있고, 대화로 돌아가면 마지막 말부터 보인다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  const long = Array.from({ length: 60 }, (_, index) => `${index + 1}째 줄`).join("\n");
  await giveFeedback(page, qara, long, prdAbout("짧은 웹앱을 만든다."));
  await expect(lines(page).last()).toHaveText(/^AI버전 2 가 생겼습니다/);
  await confirmPrdButton(page).click();
  await expect(draft(page)).toBeHidden();

  await page.reload();

  await expect(downloadPrdButton(page)).toBeVisible();
  await expect(draft(page)).toBeHidden();
  await unfoldingButton(page, "대화로 돌아가기").click();
  await expect(lines(page).last()).toBeInViewport({ ratio: 1 });
});

test("대화로 돌아가 보낸 피드백으로 확정이 풀리면 버튼이 사라지고, 다시 확정하면 다시 펼쳐진다", async ({ page, qara }) => {
  await openConfirmedPrd(page, qara);
  await unfoldingButton(page, "대화로 돌아가기").click();

  await giveFeedback(page, qara, "줄여 주세요", prdAbout("짧은 웹앱을 만든다."));

  await expect(confirmPrdButton(page)).toBeEnabled();
  await expectNoDownloads(page);
  await confirmPrdButton(page).click();
  await expect(downloadPrdButton(page)).toBeVisible();
  await expect(draft(page)).toBeHidden();
});

test("앞 단계가 바뀌어 다시 확인이 표시되면 대화가 보이고 버튼이 사라진다. 다시 확정하면 돌아온다", async ({ page, qara }) => {
  await openConfirmedPrd(page, qara);
  await openStage(page, 1, "문제정의");
  await rewrite(page, "하나", "고친 것");

  await openStage(page, 3, "PRD");

  await expect(prd(page).getByText("! 다시 확인")).toBeVisible();
  await expect(draft(page)).toBeVisible();
  await expectNoDownloads(page);
  await confirmAside(page, "definition", "prototype");
  await confirmAside(page, "prototype", "prd");
  await confirmPrdButton(page).click();
  await expect(downloadPrdButton(page)).toBeVisible();
  await expect(downloadPrototypeButton(page)).toBeVisible();
});

/** 내려받는 버튼이 하나도 없다. */
async function expectNoDownloads(page: Page): Promise<void> {
  await expect(downloadPrdButton(page)).toHaveCount(0);
  await expect(downloadPrototypeButton(page)).toHaveCount(0);
}

test("좁은 화면에서 PRD 의 끝까지 내려 읽다가 대화로 돌아가면 대화창이 창 안에 보인다", async ({ page, qara }) => {
  await openConfirmedPrd(page, qara);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.evaluate(() => window.scrollTo(0, document.body.scrollHeight));

  await unfoldingButton(page, "대화로 돌아가기").click();

  await expect(heading(page, "PRD 대화")).toBeInViewport();
  await expect(draft(page)).toBeInViewport();
});

test("확정한 PRD 를 불러오지 못해도 대화로 돌아갈 수 있다", async ({ page, qara }) => {
  await openConfirmedPrd(page, qara);
  await page.route("**/stages/prd/versions", (route) =>
    route.fulfill({ status: 500, json: { error: "internal" } }),
  );
  await page.reload();
  await expect(page.getByRole("main").getByRole("alert")).toContainText("PRD 를 불러오지 못했어요");

  await unfoldingButton(page, "대화로 돌아가기").click();

  await expect(draft(page)).toBeVisible();
});
