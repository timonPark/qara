import { randomUUID } from "node:crypto";
import { expect, type Locator, type Page } from "@playwright/test";

export const PASSWORD = "correct horse 비밀";

/** 회원가입 화면에 넣는 값. */
export type SignupInput = {
  readonly email: string;
  readonly password: string;
  readonly confirm: string;
};

/** 화면 제목. */
export function heading(page: Page, name: string): Locator {
  return page.getByRole("heading", { name, exact: true });
}

/** 화면이 그대로이고, 이 입력창 하나만 오류이고, 그 아래에 고칠 것이 보이고, 초점이 거기 있다. */
export async function expectFieldError(page: Page, label: string, message: string): Promise<void> {
  const field = page.getByLabel(label, { exact: true });
  await expect(field).toHaveAccessibleDescription(new RegExp(message));
  await expect(field).toBeFocused();
  await expect(page.locator("[aria-invalid=true]")).toHaveCount(1);
}

/** 다른 테스트와 겹치지 않는 이메일. */
export function newEmail(): string {
  return `user-${randomUUID()}@example.com`;
}

/** 가입되는 값. */
export function validSignup(email: string): SignupInput {
  return { email, password: PASSWORD, confirm: PASSWORD };
}

/** 회원가입 화면을 채우고 가입하기를 누른다. */
export async function submitSignup(page: Page, input: SignupInput): Promise<void> {
  await page.getByLabel("이메일").fill(input.email);
  await page.getByLabel("비밀번호", { exact: true }).fill(input.password);
  await page.getByLabel("비밀번호 확인").fill(input.confirm);
  await page.getByRole("button", { name: "가입하기" }).click();
}

/** 가입하고 복구 코드 화면에 보이는 코드를 돌려준다. */
export async function signUp(page: Page, webUrl: string, email: string): Promise<string> {
  await page.goto(`${webUrl}/signup`);
  await submitSignup(page, validSignup(email));
  await expect(heading(page, "복구 코드")).toBeVisible();
  return page.getByLabel("내 복구 코드").innerText();
}

/** 복구 코드를 보관했다고 표시하고 시작하기를 누른다. */
export async function start(page: Page): Promise<void> {
  await page.getByLabel("안전한 곳에 따로 보관했습니다").check();
  await page.getByRole("button", { name: "시작하기" }).click();
}

export type SubmitButtonName = "가입하기" | "시작하기";

/** 그 버튼을 누르는 데까지 간다. */
export async function submitUntil(
  page: Page,
  webUrl: string,
  button: SubmitButtonName,
): Promise<void> {
  if (button === "시작하기") {
    await signUp(page, webUrl, newEmail());
    return start(page);
  }
  await page.goto(`${webUrl}/signup`);
  await submitSignup(page, validSignup(newEmail()));
}
