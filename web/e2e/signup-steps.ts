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

/** 이 제목의 알림이 보이고, 할 일을 주면 그 글이 그 알림 안에 있다. 둘 다 일부만 적어도 된다. */
export async function expectAlert(page: Page, title: string, todo?: string): Promise<void> {
  const alert = page.getByRole("alert").filter({ hasText: title });
  await expect(alert).toBeVisible();
  if (todo !== undefined) await expect(alert).toContainText(todo);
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

/** 가입해 로그인된 첫 화면까지 간다. */
export async function signUp(page: Page, webUrl: string, email: string): Promise<void> {
  await page.goto(`${webUrl}/signup`);
  await submitSignup(page, validSignup(email));
  await expect(heading(page, "내 앱")).toBeVisible();
}
