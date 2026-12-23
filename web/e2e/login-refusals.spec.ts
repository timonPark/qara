import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { openLoginWithAccount, submitLogin } from "./login-steps";
import { heading, newEmail, PASSWORD } from "./signup-steps";

test("비밀번호가 틀려도, 가입하지 않은 이메일이어도 같은 안내가 보인다", async ({ page, context, qara }) => {
  const email = await openLoginWithAccount(page, qara.web.url);
  const alert = page.getByRole("alert").filter({ hasText: "로그인하지 못했어요" });

  await submitLogin(page, email, "틀린 비밀번호 1234");
  await expect(alert).toContainText("이메일이나 비밀번호가 맞지 않습니다.");
  const wrongPassword = await page.getByRole("main").innerText();
  await page.reload();
  await submitLogin(page, newEmail(), PASSWORD);
  await expect(alert).toBeVisible();

  expect(await page.getByRole("main").innerText()).toBe(wrongPassword);
  await expect(page.locator("[aria-invalid=true]")).toHaveCount(0);
  await expect(heading(page, "로그인")).toBeVisible();
  expect(await context.cookies()).toEqual([]);
});

for (const { empty, label, message } of [
  { empty: "email", label: "이메일", message: "이메일 주소를 확인해 주세요. 예: name@example.com" },
  { empty: "password", label: "비밀번호", message: "비밀번호를 입력해 주세요." },
] as const) {
  test(`${label} 칸을 비워 두면 그 칸에 무엇을 넣을지 알려 준다`, async ({ page, qara }) => {
    const typed = { email: newEmail(), password: PASSWORD, [empty]: "" };
    await page.goto(`${qara.web.url}/login`);

    await submitLogin(page, typed.email, typed.password);

    await expect(page.getByLabel(label)).toHaveAccessibleDescription(message);
    await expect(page.getByLabel(label)).toBeFocused();
    await expect(page.locator("[aria-invalid=true]")).toHaveCount(1);
  });
}

test("틀리면 비밀번호 칸으로 초점이 가서 바로 다시 넣을 수 있다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/login`);

  await submitLogin(page, newEmail(), PASSWORD);

  await expect(page.getByText("로그인하지 못했어요")).toBeVisible();
  await expect(page.getByLabel("비밀번호")).toBeFocused();
});
