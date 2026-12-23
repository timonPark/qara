import { expect, type Page } from "@playwright/test";
import { test } from "./fixtures";
import { heading, newEmail, signUp, submitSignup, validSignup } from "./signup-steps";

/** 입력창 하나만 오류이고, 그 아래에 고칠 것이 보이고, 초점이 거기 있다. */
async function expectFieldError(page: Page, label: string, message: string): Promise<void> {
  const field = page.getByLabel(label, { exact: true });
  await expect(field).toHaveAccessibleDescription(new RegExp(message));
  await expect(field).toBeFocused();
  await expect(page.locator("[aria-invalid=true]")).toHaveCount(1);
  await expect(heading(page, "회원가입")).toBeVisible();
}

test("두 비밀번호가 다르면 알려 준다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/signup`);
  await submitSignup(page, { ...validSignup(newEmail()), confirm: "다른 비밀번호" });

  await expectFieldError(page, "비밀번호 확인", "두 비밀번호가 서로 다릅니다.");
});

test("이메일 형식이 틀리면 알려 준다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/signup`);
  await submitSignup(page, validSignup("name@example"));

  await expectFieldError(page, "이메일", "이메일 주소를 확인해 주세요. 예: name@example.com");
});

test("비밀번호가 8자보다 짧으면 알려 준다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/signup`);
  await submitSignup(page, { email: newEmail(), password: "1234567", confirm: "1234567" });

  await expectFieldError(page, "비밀번호", "비밀번호를 8자 이상으로 정해 주세요.");
});

test("이미 가입한 이메일이면 다른 이메일을 넣으라고 알려 준다", async ({ page, qara }) => {
  const email = newEmail();
  await signUp(page, qara.web.url, email);

  await page.goto(`${qara.web.url}/signup`);
  await submitSignup(page, validSignup(email.toUpperCase()));

  await expectFieldError(page, "이메일", "이미 가입한 이메일입니다. 다른 이메일을 넣어 주세요.");
});
