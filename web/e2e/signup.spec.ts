import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { heading, newEmail, signUp, start, submitSignup, validSignup } from "./signup-steps";

test("가입하면 복구 코드가 보인다", async ({ page, qara }) => {
  const code = await signUp(page, qara.web.url, newEmail());

  expect(code).toMatch(/^[A-HJKMNP-Z2-9]{4}(-[A-HJKMNP-Z2-9]{4}){2}$/);
});

test("보관했다고 표시하지 않으면 넘어가지 않고 이유를 알려 준다", async ({ page, context, qara }) => {
  await signUp(page, qara.web.url, newEmail());

  await page.getByRole("button", { name: "시작하기" }).click();

  const checkbox = page.getByLabel("안전한 곳에 따로 보관했습니다");
  await expect(checkbox).toHaveAccessibleDescription("코드를 보관한 뒤 확인란을 눌러 주세요.");
  await expect(checkbox).toBeFocused();
  await expect(heading(page, "복구 코드")).toBeVisible();
  expect(await context.cookies()).toEqual([]);
});

test("보관했다고 표시하고 넘어가면 로그인된 첫 화면이 나온다", async ({ page, context, qara }) => {
  const email = newEmail();
  await signUp(page, qara.web.url, email);

  await start(page);

  await expect(heading(page, "내 앱")).toBeVisible();
  await expect(page.getByText(email)).toBeVisible();
  expect(await context.cookies()).toMatchObject([{ httpOnly: true, sameSite: "Lax" }]);
  await page.reload();
  await expect(page.getByText(email)).toBeVisible();
});

test("보관했다고 표시하기 전에 새로 고치면 로그인되지 않은 채 로그인 화면이 나온다", async ({
  page,
  context,
  qara,
}) => {
  const code = await signUp(page, qara.web.url, newEmail());

  await page.reload();

  await expect(heading(page, "로그인")).toBeVisible();
  await expect(page.getByText(code)).toHaveCount(0);
  expect(await context.cookies()).toEqual([]);
});

test("복구 코드 화면에서 뒤로 갔다가 앞으로 와도 코드가 보이지 않는다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/signup`);
  // 뒤로 갈 곳을 앱 안에 하나 만든다.
  await page.evaluate(() => history.pushState(null, "", "/signup"));
  await submitSignup(page, validSignup(newEmail()));
  await expect(heading(page, "복구 코드")).toBeVisible();

  await page.goBack();
  await expect(heading(page, "회원가입")).toBeVisible();
  await page.goForward();

  await expect(page).toHaveURL(`${qara.web.url}/login`);
  await expect(heading(page, "로그인")).toBeVisible();
});

// 브라우저는 다른 주소로 떠날 때 화면을 통째로 얼려 두었다가 뒤로 가기에서 되살릴 수 있다.
test("브라우저가 떠난 화면을 되살려도 코드가 보이지 않는다", async ({ page, qara }) => {
  const code = await signUp(page, qara.web.url, newEmail());

  await page.evaluate(() => window.dispatchEvent(new PageTransitionEvent("pagehide")));

  await expect(heading(page, "로그인")).toBeVisible();
  await expect(page.getByText(code)).toHaveCount(0);
});

test("이 화면을 벗어나도 넣은 이메일과 비밀번호로 로그인할 수 있다고 알려 준다", async ({ page, qara }) => {
  await signUp(page, qara.web.url, newEmail());

  await expect(page.getByRole("main")).toContainText(
    "계정은 이미 만들어져 있어 이메일과 비밀번호로 로그인할 수 있습니다.",
  );
});

test("복구 코드를 복사할 수 있고, 벗어나면 다시 볼 수 없다고 알려 준다", async ({
  page,
  context,
  qara,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  const code = await signUp(page, qara.web.url, newEmail());
  await expect(page.getByText("이 화면을 벗어나면 코드를 다시 볼 수 없습니다.")).toBeVisible();

  await page.getByRole("button", { name: "코드 복사" }).click();

  await expect(page.getByRole("status").filter({ hasText: "복사했습니다" })).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(code);
});

test("보관했다고 표시하기 전에 첫 화면의 주소를 열면 로그인 화면이 나온다", async ({ page, qara }) => {
  await signUp(page, qara.web.url, newEmail());

  await page.goto(qara.web.url);

  await expect(heading(page, "로그인")).toBeVisible();
});

test("이메일이 로그인할 때 쓰는 아이디라고 알려 준다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/signup`);

  await expect(page.getByLabel("이메일")).toHaveAccessibleDescription("로그인할 때 아이디로 씁니다.");
});

test("시작한 뒤에는 뒤로 가도 로그인 화면이 나오지 않는다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/login`);
  await page.getByRole("link", { name: "회원가입" }).click();
  await expect(heading(page, "회원가입")).toBeVisible();
  await submitSignup(page, validSignup(newEmail()));
  await start(page);
  await expect(heading(page, "내 앱")).toBeVisible();

  await page.goBack();

  await expect(heading(page, "내 앱")).toBeVisible();
});
