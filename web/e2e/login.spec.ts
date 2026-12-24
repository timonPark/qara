import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { logInWithNewAccount, openLoginWithAccount, submitLogin } from "./login-steps";
import { SCREENS } from "./screens";
import { heading, PASSWORD } from "./signup-steps";

for (const { path } of SCREENS.filter(({ visitor }) => visitor === "logged-in")) {
  test(`로그인하지 않고 ${path} 를 열면 로그인 화면이 나온다`, async ({ page, qara }) => {
    await page.goto(qara.web.url + path);

    await expect(heading(page, "로그인")).toBeVisible();
  });
}

test("가입한 계정으로 로그인하면 첫 화면에 이메일이 보인다. 대소문자와 앞뒤 빈칸은 가리지 않는다", async ({
  page,
  qara,
}) => {
  const email = await openLoginWithAccount(page, qara.web.url);

  await submitLogin(page, ` ${email.toUpperCase()} `, PASSWORD);

  await expect(heading(page, "내 앱")).toBeVisible();
  await expect(page.getByText(email)).toBeVisible();
});

for (const { path } of SCREENS.filter(({ visitor }) => visitor === "logged-out")) {
  test(`로그인한 채로 ${path} 의 주소를 열면 첫 화면이 나온다`, async ({ page, qara }) => {
    const email = await logInWithNewAccount(page, qara.web.url);

    await page.goto(qara.web.url + path);

    await expect(page).toHaveURL(`${qara.web.url}/`);
    await expect(page.getByText(email)).toBeVisible();
  });
}

test("로그인 화면과 회원가입 화면을 오갈 수 있고, 로그인한 뒤에는 뒤로 가도 나오지 않는다", async ({
  page,
  qara,
}) => {
  const email = await openLoginWithAccount(page, qara.web.url);
  await page.getByRole("link", { name: "회원가입" }).click();
  await expect(heading(page, "회원가입")).toBeVisible();
  await page.getByRole("link", { name: "이미 계정이 있어요" }).click();
  await expect(heading(page, "로그인")).toBeVisible();
  await submitLogin(page, email, PASSWORD);
  await expect(heading(page, "내 앱")).toBeVisible();

  await page.goBack();

  await expect(heading(page, "내 앱")).toBeVisible();
});
