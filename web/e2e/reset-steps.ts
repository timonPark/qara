import { expect, type Page } from "@playwright/test";
import { heading, newEmail, signUp } from "./signup-steps";

export const NEW_PASSWORD = "새 비밀번호 5678";

/** 비밀번호 초기화 화면에 넣는 값. */
export type ResetInput = {
  readonly email: string;
  readonly code: string;
  readonly password: string;
  readonly confirm: string;
};

/** 새 계정을 만들고 비밀번호 초기화 화면을 연다. 초기화되는 값을 돌려준다. */
export async function openResetWithAccount(page: Page, webUrl: string): Promise<ResetInput> {
  const email = newEmail();
  const code = await signUp(page, webUrl, email);
  await page.goto(`${webUrl}/reset-password`);
  return { email, code, password: NEW_PASSWORD, confirm: NEW_PASSWORD };
}

/** 비밀번호 초기화 화면을 채우고 비밀번호 바꾸기를 누른다. */
export async function submitReset(page: Page, input: ResetInput): Promise<void> {
  await page.getByLabel("이메일").fill(input.email);
  await page.getByLabel("복구 코드").fill(input.code);
  await page.getByLabel("새 비밀번호", { exact: true }).fill(input.password);
  await page.getByLabel("새 비밀번호 확인").fill(input.confirm);
  await page.getByRole("button", { name: "비밀번호 바꾸기" }).click();
}

/** 비밀번호를 바꾸고 복구 코드 화면에 보이는 새 코드를 돌려준다. */
export async function resetPassword(page: Page, input: ResetInput): Promise<string> {
  await submitReset(page, input);
  await expect(heading(page, "복구 코드")).toBeVisible();
  return page.getByLabel("내 복구 코드").innerText();
}
