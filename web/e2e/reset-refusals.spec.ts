import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { openResetWithAccount, resetPassword, submitReset } from "./reset-steps";
import { expectFieldError, heading, newEmail } from "./signup-steps";

test("이메일이 틀려도, 복구 코드가 틀려도 같은 안내가 보인다", async ({ page, qara }) => {
  const input = await openResetWithAccount(page, qara.web.url);
  const alert = page.getByRole("alert").filter({ hasText: "비밀번호를 바꾸지 못했어요" });

  await submitReset(page, { ...input, code: "AAAA-AAAA-AAAA" });
  await expect(alert).toContainText("이메일이나 복구 코드가 맞지 않습니다.");
  const wrongCode = await page.getByRole("main").innerText();
  await page.reload();
  await submitReset(page, { ...input, email: newEmail() });
  await expect(alert).toBeVisible();

  expect(await page.getByRole("main").innerText()).toBe(wrongCode);
  await expect(page.locator("[aria-invalid=true]")).toHaveCount(0);
  await expect(heading(page, "비밀번호 초기화")).toBeVisible();
});

test("틀리면 복구 코드 칸으로 초점이 가서 바로 다시 넣을 수 있다", async ({ page, qara }) => {
  const input = await openResetWithAccount(page, qara.web.url);

  await submitReset(page, { ...input, code: "AAAA-AAAA-AAAA" });

  await expect(page.getByText("비밀번호를 바꾸지 못했어요")).toBeVisible();
  await expect(page.getByLabel("복구 코드")).toBeFocused();
});

test("새 비밀번호가 8자보다 짧으면 알려 준다", async ({ page, qara }) => {
  const input = await openResetWithAccount(page, qara.web.url);

  await submitReset(page, { ...input, password: "1234567", confirm: "1234567" });

  await expectFieldError(page, "새 비밀번호", "비밀번호를 8자 이상으로 정해 주세요.");
});

test("두 새 비밀번호가 다르면 알려 주고 바꾸지 않는다", async ({ page, qara }) => {
  const input = await openResetWithAccount(page, qara.web.url);

  await submitReset(page, { ...input, confirm: "다른 비밀번호" });
  await expectFieldError(page, "새 비밀번호 확인", "두 비밀번호가 서로 다릅니다.");

  await resetPassword(page, input);
});

test("이메일을 비워 두면 그 칸에 무엇을 넣을지 알려 준다", async ({ page, qara }) => {
  const input = await openResetWithAccount(page, qara.web.url);

  await submitReset(page, { ...input, email: "" });

  await expectFieldError(page, "이메일", "이메일 주소를 확인해 주세요. 예: name@example.com");
});

test("복구 코드를 비워 두면 그 칸에 무엇을 넣을지 알려 준다", async ({ page, qara }) => {
  const input = await openResetWithAccount(page, qara.web.url);

  await submitReset(page, { ...input, code: "" });

  await expectFieldError(page, "복구 코드", "복구 코드를 입력해 주세요.");
});
