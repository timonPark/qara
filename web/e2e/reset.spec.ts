import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { submitLogin } from "./login-steps";
import { NEW_PASSWORD, openResetWithAccount, resetPassword } from "./reset-steps";
import { heading, newEmail, PASSWORD, signUp, start } from "./signup-steps";

test("로그인 화면에서 비밀번호 초기화 화면으로 갔다가 돌아올 수 있다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/login`);

  await page.getByRole("link", { name: "비밀번호를 잊었어요" }).click();
  await expect(heading(page, "비밀번호 초기화")).toBeVisible();
  await page.getByRole("link", { name: "로그인으로 돌아가기" }).click();

  await expect(heading(page, "로그인")).toBeVisible();
});

test("비밀번호를 바꾸면 새 복구 코드가 보이고, 보관했다고 표시하고 넘어가면 로그인된 첫 화면이 나온다", async ({
  page,
  context,
  qara,
}) => {
  const input = await openResetWithAccount(page, qara.web.url);

  const newCode = await resetPassword(page, input);
  expect(newCode).not.toBe(input.code);
  expect(await context.cookies()).toEqual([]);
  await start(page);

  await expect(heading(page, "내 앱")).toBeVisible();
  await expect(page.getByText(input.email)).toBeVisible();
});

test("바꾼 뒤의 복구 코드 화면은 쓴 코드가 폐기됐고, 벗어나도 새 비밀번호로 로그인할 수 있다고 알려 준다", async ({
  page,
  qara,
}) => {
  await resetPassword(page, await openResetWithAccount(page, qara.web.url));

  const main = page.getByRole("main");
  await expect(main).toContainText(
    "비밀번호를 바꿨습니다. 쓰신 코드는 더는 쓸 수 없고, 새 코드가 나왔습니다. 지금 한 번만 보여 드립니다.",
  );
  await expect(main).toContainText("비밀번호는 이미 바뀌어 있어 새 비밀번호로 로그인할 수 있습니다.");
  await expect(main).not.toContainText("계정은 이미 만들어져 있어");
});

test("어떤 복구 코드를 넣는지와, 복구 코드까지 잃었으면 터미널 명령으로 할 수 있다고 알려 준다", async ({
  page,
  qara,
}) => {
  await page.goto(`${qara.web.url}/reset-password`);

  const main = page.getByRole("main");
  await expect(main).toContainText(
    "가입하거나 비밀번호를 바꿀 때 받은 복구 코드로 새 비밀번호를 정합니다.",
  );
  await expect(main).toContainText(
    "복구 코드까지 잃었다면 터미널 명령으로 비밀번호를 초기화할 수 있습니다.",
  );
});

test("바꾼 뒤 표시하지 않고 벗어나도 새 비밀번호로만 로그인된다", async ({ page, qara }) => {
  const input = await openResetWithAccount(page, qara.web.url);
  await resetPassword(page, input);

  await page.goto(qara.web.url);
  await expect(heading(page, "로그인")).toBeVisible();
  await submitLogin(page, input.email, PASSWORD);
  await expect(page.getByText("로그인하지 못했어요")).toBeVisible();
  await submitLogin(page, input.email, NEW_PASSWORD);

  await expect(heading(page, "내 앱")).toBeVisible();
});

test("비밀번호를 바꾸면 로그인해 있던 다른 브라우저는 로그인 화면으로 간다", async ({
  page,
  browser,
  qara,
}) => {
  const email = newEmail();
  const code = await signUp(page, qara.web.url, email);
  await start(page);
  await expect(heading(page, "내 앱")).toBeVisible();

  const otherPage = await (await browser.newContext()).newPage();
  await otherPage.goto(`${qara.web.url}/reset-password`);
  await resetPassword(otherPage, { email, code, password: NEW_PASSWORD, confirm: NEW_PASSWORD });
  await page.goto(qara.web.url);

  await expect(heading(page, "로그인")).toBeVisible();
});
