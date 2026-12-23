import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { heading, newEmail, signUp } from "./signup-steps";

test("가입하면 바로 로그인된 첫 화면이 나온다", async ({ page, context, qara }) => {
  const email = newEmail();

  await signUp(page, qara.web.url, email);

  await expect(page.getByText(email)).toBeVisible();
  expect(await context.cookies()).toMatchObject([{ httpOnly: true, sameSite: "Lax" }]);
  await page.reload();
  await expect(page.getByText(email)).toBeVisible();
});

test("이메일이 로그인할 때 쓰는 아이디라고 알려 준다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/signup`);

  await expect(page.getByLabel("이메일")).toHaveAccessibleDescription("로그인할 때 아이디로 씁니다.");
});

test("가입한 뒤에는 뒤로 가도 회원가입 화면이 나오지 않는다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/login`);
  await signUp(page, qara.web.url, newEmail());

  await page.goBack();

  await expect(heading(page, "내 앱")).toBeVisible();
});
