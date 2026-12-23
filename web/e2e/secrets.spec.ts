import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { heading, newEmail, PASSWORD, signUp, start, submitSignup, validSignup } from "./signup-steps";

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
  await page.goto(`${qara.web.url}/signup`);
  await submitSignup(page, validSignup(email));
  await expect(page.getByText("이미 가입한 이메일입니다.")).toBeVisible();

  const logs = qara.server.output + qara.web.output;
  for (const secret of [PASSWORD, code, code.replaceAll("-", ""), session.value]) {
    expect(logs).not.toContain(secret);
  }
});

test("복구 코드 화면은 브라우저 저장소와 주소에 아무것도 남기지 않는다", async ({ page, qara }) => {
  await signUp(page, qara.web.url, newEmail());

  expect(await page.evaluate(() => localStorage.length + sessionStorage.length)).toBe(0);
  await expect(page).toHaveURL(`${qara.web.url}/recovery-code`);
});
