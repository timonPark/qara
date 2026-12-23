import { expect, type Page } from "@playwright/test";
import type { Qara } from "./fixtures";
import { codeFrom } from "./inbox";
import { newEmail, signUp } from "./signup-steps";

export const NEW_PASSWORD = "새 비밀번호 5678";

/** 비밀번호를 잊은 계정과 메일로 받은 코드. */
export type Forgotten = { readonly email: string; readonly code: string };

/** 비밀번호 초기화 화면을 열고 이메일을 넣어 코드 보내기를 누른다. */
export async function requestCode(page: Page, webUrl: string, email: string): Promise<void> {
  await page.goto(`${webUrl}/reset-password`);
  await page.getByLabel("이메일").fill(email);
  await page.getByRole("button", { name: "코드 보내기" }).click();
}

/** 새 계정을 만들어 로그아웃하고, 코드를 받아 코드를 넣는 데까지 간다. */
export async function openCodeStep(page: Page, qara: Qara): Promise<Forgotten> {
  const email = newEmail();
  await signUp(page, qara.web.url, email);
  await page.context().clearCookies();
  await requestCode(page, qara.web.url, email);
  await expect(page.getByLabel("코드")).toBeVisible();
  return { email, code: await codeFrom(qara.inbox, email) };
}

/** 코드를 넣고 확인을 누른다. */
export async function submitCode(page: Page, code: string): Promise<void> {
  await page.getByLabel("코드").fill(code);
  await page.getByRole("button", { name: "확인" }).click();
}

/** 새 비밀번호를 정하는 데까지 간다. */
export async function openPasswordStep(page: Page, qara: Qara): Promise<Forgotten> {
  const forgotten = await openCodeStep(page, qara);
  await submitCode(page, forgotten.code);
  await expect(page.getByLabel("새 비밀번호", { exact: true })).toBeVisible();
  return forgotten;
}

/** 새 비밀번호를 넣고 비밀번호 바꾸기를 누른다. */
export async function submitNewPassword(
  page: Page,
  password = NEW_PASSWORD,
  confirm = password,
): Promise<void> {
  await page.getByLabel("새 비밀번호", { exact: true }).fill(password);
  await page.getByLabel("새 비밀번호 확인").fill(confirm);
  await page.getByRole("button", { name: "비밀번호 바꾸기" }).click();
}

/** 틀린 코드. */
export function wrongCode(code: string): string {
  return code === "000000" ? "111111" : "000000";
}
