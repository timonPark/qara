import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { codeFrom } from "./inbox";
import { submitLogin } from "./login-steps";
import {
  NEW_PASSWORD,
  openCodeStep,
  openPasswordStep,
  requestCode,
  submitCode,
  submitNewPassword,
  wrongCode,
} from "./reset-steps";
import { heading, newEmail, PASSWORD, signUp } from "./signup-steps";

test("로그인 화면에서 비밀번호 초기화 화면으로 갔다가 돌아올 수 있다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/login`);

  await page.getByRole("link", { name: "비밀번호를 잊었어요" }).click();
  await expect(heading(page, "비밀번호 초기화")).toBeVisible();
  await page.getByRole("link", { name: "로그인으로 돌아가기" }).click();

  await expect(heading(page, "로그인")).toBeVisible();
});

test("메일로 받은 코드를 넣고 새 비밀번호를 정하면 로그인된 첫 화면이 나온다", async ({ page, qara }) => {
  const { email } = await openPasswordStep(page, qara);

  await submitNewPassword(page);

  await expect(heading(page, "내 앱")).toBeVisible();
  await expect(page.getByText(email)).toBeVisible();
});

test("바꾼 뒤에는 새 비밀번호로만 로그인된다", async ({ page, qara }) => {
  const { email } = await openPasswordStep(page, qara);
  await submitNewPassword(page);
  await page.getByRole("button", { name: "로그아웃" }).click();
  await expect(heading(page, "로그인")).toBeVisible();

  await submitLogin(page, email, PASSWORD);
  await expect(page.getByText("로그인하지 못했어요")).toBeVisible();
  await submitLogin(page, email, NEW_PASSWORD);

  await expect(heading(page, "내 앱")).toBeVisible();
});

test("비밀번호를 바꾸면 로그인해 있던 다른 브라우저는 로그인 화면으로 간다", async ({
  page,
  browser,
  qara,
}) => {
  const email = newEmail();
  await signUp(page, qara.web.url, email);

  const otherPage = await (await browser.newContext()).newPage();
  await requestCode(otherPage, qara.web.url, email);
  await submitCode(otherPage, await codeFrom(qara.inbox, email));
  await submitNewPassword(otherPage);
  await expect(heading(otherPage, "내 앱")).toBeVisible();
  await page.goto(qara.web.url);

  await expect(heading(page, "로그인")).toBeVisible();
});

test("어디로 온 코드를 언제까지 넣는지 알려 주고 초점이 코드 칸에 있다", async ({ page, qara }) => {
  const { email } = await openCodeStep(page, qara);

  await expect(page.getByRole("main")).toContainText(
    `${email} 로 가입했다면 숫자 6자리 코드가 메일로 갑니다. 10분 안에 넣어 주세요.`,
  );
  await expect(page.getByLabel("코드")).toBeFocused();
});

test("코드를 다시 받으면 새 코드로 할 수 있다", async ({ page, qara }) => {
  const { email } = await openCodeStep(page, qara);

  await page.getByRole("button", { name: "코드 다시 보내기" }).click();
  await expect(page.getByRole("status")).toContainText("새 코드를 보냈습니다.");
  await submitCode(page, await codeFrom(qara.inbox, email, 2));

  await expect(page.getByLabel("새 비밀번호", { exact: true })).toBeFocused();
});

test("가입하지 않은 이메일이어도 똑같이 보이고 메일은 가지 않는다", async ({ page, qara }) => {
  const email = newEmail();

  await requestCode(page, qara.web.url, email);

  await expect(page.getByRole("main")).toContainText(`${email} 로 가입했다면`);
  expect(qara.inbox.mailsTo(email)).toEqual([]);
});

test("코드가 틀리면 그 칸에 알려 주고, 맞는 코드로 이어서 할 수 있다", async ({ page, qara }) => {
  const { code } = await openCodeStep(page, qara);

  await submitCode(page, wrongCode(code));
  await expect(page.getByLabel("코드")).toHaveAccessibleDescription(
    /코드가 맞지 않거나 쓸 수 있는 시간이 지났습니다./,
  );
  await expect(page.getByLabel("코드")).toBeFocused();
  await submitCode(page, code);

  await expect(page.getByLabel("새 비밀번호", { exact: true })).toBeVisible();
});
