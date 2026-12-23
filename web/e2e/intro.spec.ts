import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { heading, newEmail, signUp } from "./signup-steps";

const STAGES = ["문제인식", "문제정의", "프로토타입", "PRD", "TRD", "디자인"];

test("로그인하기 전의 화면은 qara 소개와 여섯 단계를 함께 보여 준다", async ({ page, qara }) => {
  const intro = page.getByRole("region", { name: "qara 소개" });
  await page.goto(`${qara.web.url}/signup`);
  await expect(intro).toContainText("생각을 정리해 개발할 수 있는 문서로 만듭니다.");
  await expect(intro.getByRole("listitem")).toHaveText(STAGES);

  await signUp(page, qara.web.url, newEmail());
  await expect(intro).toBeVisible();
});

test("넓은 화면에서는 소개가 왼쪽에 절반을 차지한다", async ({ page, qara }) => {
  await page.setViewportSize({ width: 900, height: 760 });
  await page.goto(`${qara.web.url}/signup`);

  const intro = page.getByRole("region", { name: "qara 소개" });
  expect(await intro.boundingBox()).toEqual({ x: 0, y: 0, width: 450, height: 760 });
  await expect(heading(page, "회원가입")).toBeInViewport();
});

test("좁은 화면에서는 소개가 위로 가고 단계 목록을 숨긴다", async ({ page, qara }) => {
  await page.setViewportSize({ width: 375, height: 760 });
  await page.goto(`${qara.web.url}/signup`);

  await expect(page.getByRole("region", { name: "qara 소개" })).toBeInViewport();
  await expect(page.getByText("문제인식")).toBeHidden();
  await expect(page.getByLabel("이메일")).toBeInViewport();
});
