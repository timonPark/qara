import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { newEmail, submitSignup, validSignup } from "./signup-steps";

for (const { status, error, title } of [
  { status: 500, error: "internal", title: "가입하지 못했어요" },
  { status: 503, error: "db_unavailable", title: "DB 에 연결하지 못했어요" },
]) {
  test(`가입이 ${error} 로 막히면 이유와 가입하기를 다시 누르라고 알려 준다`, async ({ page, qara }) => {
    await page.route("**/api/auth/signup", (route) => route.fulfill({ status, json: { error } }));
    await page.goto(`${qara.web.url}/signup`);

    await submitSignup(page, validSignup(newEmail()));

    const alert = page.getByRole("alert").filter({ hasText: title });
    await expect(alert).toContainText("가입하기를 다시 눌러 주세요");
    await expect(page.getByRole("button", { name: "가입하기" })).toBeVisible();
  });
}
