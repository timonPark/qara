import { expect, type Page } from "@playwright/test";
import { test } from "./fixtures";
import { submitLogin } from "./login-steps";
import { NEW_PASSWORD, openResetWithAccount, resetPassword, submitReset } from "./reset-steps";
import { heading, newEmail, PASSWORD, signUp, start, submitSignup, validSignup } from "./signup-steps";

const WRONG_PASSWORD = "틀린 비밀번호 1234";
const WRONG_CODE = "AAAA-BBBB-CCCC";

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

test("비밀번호, 복구 코드, 로그인 토큰의 원문이 로그에 남지 않는다", async ({
  page,
  context,
  qara,
}) => {
  const email = newEmail();
  const code = await signUp(page, qara.web.url, email);
  await start(page);
  await expect(heading(page, "내 앱")).toBeVisible();
  const [session] = await context.cookies();
  await getRefused(page, email);

  const logs = qara.server.output + qara.web.output;
  for (const secret of [PASSWORD, WRONG_PASSWORD, code, code.replaceAll("-", ""), session.value]) {
    expect(logs).not.toContain(secret);
  }
});

test("초기화할 때 넣은 비밀번호와 복구 코드, 새 복구 코드의 원문이 로그에 남지 않는다", async ({
  page,
  qara,
}) => {
  const input = await openResetWithAccount(page, qara.web.url);
  await submitReset(page, { ...input, code: WRONG_CODE });
  await expect(page.getByText("비밀번호를 바꾸지 못했어요")).toBeVisible();
  const newCode = await resetPassword(page, input);

  const logs = qara.server.output + qara.web.output;
  const codes = [WRONG_CODE, input.code, newCode];
  const secrets = [NEW_PASSWORD, ...codes, ...codes.map((code) => code.replaceAll("-", ""))];
  for (const secret of secrets) expect(logs).not.toContain(secret);
});

test("복구 코드 화면은 브라우저 저장소와 주소에 아무것도 남기지 않는다", async ({ page, qara }) => {
  await signUp(page, qara.web.url, newEmail());

  expect(await page.evaluate(() => localStorage.length + sessionStorage.length)).toBe(0);
  await expect(page).toHaveURL(`${qara.web.url}/recovery-code`);
});

// 브라우저의 맞춤법 검사는 넣은 글자를 밖의 서버로 보낼 수 있다.
test("복구 코드 칸은 브라우저의 맞춤법 검사를 받지 않는다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/reset-password`);

  await expect(page.getByLabel("복구 코드")).toHaveJSProperty("spellcheck", false);
});
