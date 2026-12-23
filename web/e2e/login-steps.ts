import { expect, type Page } from "@playwright/test";
import { heading, newEmail, PASSWORD, signUp } from "./signup-steps";

/** 로그인 화면을 채우고 로그인을 누른다. */
export async function submitLogin(page: Page, email: string, password: string): Promise<void> {
  await page.getByLabel("이메일").fill(email);
  await page.getByLabel("비밀번호").fill(password);
  await page.getByRole("button", { name: "로그인" }).click();
}

/** 새 계정을 만들고, 로그인하지 않은 채 로그인 화면을 연다. 만든 이메일을 돌려준다. */
export async function openLoginWithAccount(page: Page, webUrl: string): Promise<string> {
  const email = newEmail();
  await signUp(page, webUrl, email);
  await page.context().clearCookies();
  await page.goto(`${webUrl}/login`);
  return email;
}

/** 새 계정으로 로그인해 첫 화면까지 간다. 로그인한 이메일을 돌려준다. */
export async function logInWithNewAccount(page: Page, webUrl: string): Promise<string> {
  const email = await openLoginWithAccount(page, webUrl);
  await submitLogin(page, email, PASSWORD);
  await expect(heading(page, "내 앱")).toBeVisible();
  return email;
}
