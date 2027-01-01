import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { inside, openButton, openMadePrototype, viewer } from "./prototype-steps";
import { heading } from "./signup-steps";

/** 누르면 글이 바뀌는 프로토타입. */
const CLICKABLE = `<h1>달력</h1><button onclick="this.textContent='골랐습니다'">날짜 고르기</button>`;

test("열어 보면 만든 화면이 보이고 눌리며, 돌아가면 프로토타입 단계 화면이다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, CLICKABLE);

  await openButton(page, 1).click();

  await expect(viewer(page)).toContainText("독서 모임 버전 1");
  await expect(inside(page).getByRole("heading", { name: "달력" })).toBeVisible();
  await inside(page).getByRole("button", { name: "날짜 고르기" }).click();
  await expect(inside(page).getByRole("button", { name: "골랐습니다" })).toBeVisible();

  await page.getByRole("button", { name: "돌아가기" }).click();
  await expect(viewer(page)).toHaveCount(0);
  await expect(heading(page, "프로토타입 대화")).toBeVisible();
});

test("서버를 껐다 켜도 버전 1 이 보이고 열린다", async ({ page, qara, restartServer }) => {
  await openMadePrototype(page, qara, CLICKABLE);

  await restartServer();
  await page.reload();

  await openButton(page, 1).click();
  await expect(inside(page).getByRole("heading", { name: "달력" })).toBeVisible();
});
