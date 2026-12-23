import { expect, type Page } from "@playwright/test";
import { test } from "./fixtures";
import { submitLogin } from "./login-steps";
import { NEW_PASSWORD, openPasswordStep, submitNewPassword } from "./reset-steps";
import { heading, newEmail, PASSWORD, signUp, submitSignup, validSignup } from "./signup-steps";

const WRONG_PASSWORD = "틀린 비밀번호 1234";

/** 로그아웃하고, 틀린 비밀번호로 로그인하고, 이미 있는 이메일로 가입해 거절된다. */
async function getRefused(page: Page, email: string): Promise<void> {
  await page.getByRole("button", { name: "로그아웃" }).click();
  await submitLogin(page, email, WRONG_PASSWORD);
  await expect(page.getByText("로그인하지 못했어요")).toBeVisible();
  await page.getByRole("link", { name: "회원가입" }).click();
  await expect(heading(page, "회원가입")).toBeVisible();
  await submitSignup(page, validSignup(email));
  await expect(page.getByText("이미 가입한 이메일입니다.")).toBeVisible();
}

test("비밀번호와 로그인 토큰의 원문이 로그에 남지 않는다", async ({ page, context, qara }) => {
  const email = newEmail();
  await signUp(page, qara.web.url, email);
  const [session] = await context.cookies();
  await getRefused(page, email);

  const logs = qara.server.output + qara.web.output;
  for (const secret of [PASSWORD, WRONG_PASSWORD, session.value]) {
    expect(logs).not.toContain(secret);
  }
});

test("초기화할 때 넣은 코드와 새 비밀번호는 로그, 브라우저 저장소, 주소에 남지 않는다", async ({
  page,
  qara,
}) => {
  const { code } = await openPasswordStep(page, qara);
  await expect(page).toHaveURL(`${qara.web.url}/reset-password`);
  expect(await page.evaluate(() => localStorage.length + sessionStorage.length)).toBe(0);
  await submitNewPassword(page);
  await expect(heading(page, "내 앱")).toBeVisible();

  const logs = qara.server.output + qara.web.output;
  for (const secret of [NEW_PASSWORD, code]) expect(logs).not.toContain(secret);
});
