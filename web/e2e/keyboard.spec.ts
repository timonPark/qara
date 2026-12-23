import { expect, type Locator, type Page } from "@playwright/test";
import { test } from "./fixtures";
import { openLoginWithAccount } from "./login-steps";
import { NEW_PASSWORD, openResetWithAccount } from "./reset-steps";
import { heading, newEmail, PASSWORD, signUp } from "./signup-steps";

/** Tab 을 눌러 그 요소로 가고, 현재 위치가 테두리로 보이는지 확인한다. */
async function tabTo(page: Page, target: Locator): Promise<void> {
  await page.keyboard.press("Tab");
  await expect(target).toBeFocused();
  await expect(target).toHaveCSS("outline-style", "solid");
}

test("회원가입 화면을 키보드만으로 쓸 수 있다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/signup`);
  const typed = { 이메일: newEmail(), 비밀번호: PASSWORD, "비밀번호 확인": PASSWORD };

  for (const [label, value] of Object.entries(typed)) {
    await tabTo(page, page.getByLabel(label, { exact: true }));
    await page.keyboard.insertText(value);
  }
  await tabTo(page, page.getByRole("button", { name: "가입하기" }));
  await page.keyboard.press("Enter");

  await expect(heading(page, "복구 코드")).toBeVisible();
});

test("로그인과 로그아웃을 키보드만으로 할 수 있다", async ({ page, qara }) => {
  const email = await openLoginWithAccount(page, qara.web.url);

  await tabTo(page, page.getByLabel("이메일"));
  await page.keyboard.insertText(email);
  await tabTo(page, page.getByLabel("비밀번호"));
  await page.keyboard.insertText(PASSWORD);
  await tabTo(page, page.getByRole("button", { name: "로그인" }));
  await page.keyboard.press("Enter");
  await expect(heading(page, "내 앱")).toBeVisible();

  await tabTo(page, page.getByRole("button", { name: "로그아웃" }));
  await page.keyboard.press("Enter");
  await expect(heading(page, "로그인")).toBeVisible();
});

test("비밀번호 초기화 화면을 키보드만으로 쓸 수 있다", async ({ page, qara }) => {
  const { email, code } = await openResetWithAccount(page, qara.web.url);
  const typed = {
    이메일: email,
    "복구 코드": code,
    "새 비밀번호": NEW_PASSWORD,
    "새 비밀번호 확인": NEW_PASSWORD,
  };

  for (const [label, value] of Object.entries(typed)) {
    await tabTo(page, page.getByLabel(label, { exact: true }));
    await page.keyboard.insertText(value);
  }
  await tabTo(page, page.getByRole("button", { name: "비밀번호 바꾸기" }));
  await page.keyboard.press("Enter");

  await expect(heading(page, "복구 코드")).toBeFocused();
});

test("복구 코드 화면을 키보드만으로 쓸 수 있고 제목에서 시작한다", async ({ page, qara }) => {
  await signUp(page, qara.web.url, newEmail());
  await expect(heading(page, "복구 코드")).toBeFocused();

  await tabTo(page, page.getByRole("button", { name: "코드 복사" }));
  await tabTo(page, page.getByLabel("안전한 곳에 따로 보관했습니다"));
  await page.keyboard.press("Space");
  await tabTo(page, page.getByRole("button", { name: "시작하기" }));
  await page.keyboard.press("Enter");

  await expect(heading(page, "내 앱")).toBeVisible();
});
