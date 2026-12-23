import { randomUUID } from "node:crypto";
import { expect, type Page } from "@playwright/test";
import { type Running, test as base } from "./processes";

const PASSWORD = "correct horse 비밀";
const CODE = /^[A-HJKMNP-Z2-9]{4}(-[A-HJKMNP-Z2-9]{4}){2}$/;

const test = base.extend<{ server: Running; web: Running; url: string }>({
  server: async ({ startServer }, use) => use(await startServer()),
  web: async ({ server, startWeb }, use) => use(await startWeb(server.port)),
  url: async ({ web }, use) => use(`http://127.0.0.1:${web.port}`),
});

const newEmail = () => `user-${randomUUID()}@example.com`;
const heading = (page: Page, name: string) => page.getByRole("heading", { name, exact: true });

async function fillSignup(page: Page, email: string, password = PASSWORD, confirm = password) {
  await page.getByLabel("이메일").fill(email);
  await page.getByLabel("비밀번호", { exact: true }).fill(password);
  await page.getByLabel("비밀번호 확인").fill(confirm);
  await page.getByRole("button", { name: "가입하기" }).click();
}

/** 가입하고 복구 코드 화면에 보이는 코드를 돌려준다. */
async function signUp(page: Page, url: string, email: string): Promise<string> {
  await page.goto(`${url}/signup`);
  await fillSignup(page, email);
  await expect(heading(page, "복구 코드")).toBeVisible();
  return page.getByLabel("내 복구 코드").innerText();
}

test("가입하면 복구 코드를 한 번 보여 주고, 보관했다고 표시해야 로그인된 첫 화면으로 간다", async ({
  page,
  context,
  url,
  server,
  web,
}) => {
  const email = newEmail();
  await page.goto(url);
  await expect(heading(page, "로그인")).toBeVisible();
  await page.getByRole("link", { name: "회원가입" }).click();
  await fillSignup(page, email);

  await expect(heading(page, "복구 코드")).toBeVisible();
  const code = await page.getByLabel("내 복구 코드").innerText();
  expect(code).toMatch(CODE);

  await page.getByRole("button", { name: "시작하기" }).click();
  await expect(page.getByText("코드를 보관한 뒤 확인란을 눌러 주세요.")).toBeVisible();
  await expect(heading(page, "복구 코드")).toBeVisible();
  expect(await context.cookies()).toEqual([]);
  expect(await page.evaluate(() => localStorage.length + sessionStorage.length)).toBe(0);

  await page.getByLabel("안전한 곳에 따로 보관했습니다").check();
  await page.getByRole("button", { name: "시작하기" }).click();
  await expect(heading(page, "내 앱")).toBeVisible();
  await expect(page.getByText(email)).toBeVisible();
  const [cookie] = await context.cookies();
  expect(cookie).toMatchObject({ httpOnly: true, sameSite: "Lax" });

  await page.reload();
  await expect(page.getByText(email)).toBeVisible();

  const logs = server.output() + web.output();
  for (const secret of [PASSWORD, code, code.replaceAll("-", ""), cookie.value]) {
    expect(logs).not.toContain(secret);
  }
});

test("보관했다고 표시하기 전에 새로 고치면 로그인 화면이 나오고 코드는 다시 볼 수 없다", async ({
  page,
  context,
  url,
}) => {
  const code = await signUp(page, url, newEmail());
  await expect(page.getByText("이 화면을 벗어나면 코드를 다시 볼 수 없습니다.")).toBeVisible();

  await page.reload();
  await expect(heading(page, "로그인")).toBeVisible();
  await expect(page.getByText(code)).toHaveCount(0);

  await page.goto(url);
  await expect(heading(page, "로그인")).toBeVisible();
  expect(await context.cookies()).toEqual([]);
});

test("복구 코드 화면에서 뒤로 갔다가 앞으로 와도 코드가 보이지 않는다", async ({ page, url }) => {
  await page.goto(`${url}/login`);
  await page.getByRole("link", { name: "회원가입" }).click();
  await fillSignup(page, newEmail());
  await expect(heading(page, "복구 코드")).toBeVisible();

  await page.goBack();
  await expect(heading(page, "로그인")).toBeVisible();
  await page.goForward();

  await expect(page).toHaveURL(`${url}/login`);
  await expect(heading(page, "로그인")).toBeVisible();
});

test("브라우저가 떠난 화면을 되살려도 코드가 보이지 않는다", async ({ page, url }) => {
  await signUp(page, url, newEmail());

  // 브라우저는 다른 주소로 떠날 때 화면을 통째로 얼려 두었다가 뒤로 가기에서 되살릴 수 있다.
  await page.evaluate(() => window.dispatchEvent(new PageTransitionEvent("pagehide")));

  await expect(heading(page, "로그인")).toBeVisible();
});

test("복구 코드를 복사할 수 있다", async ({ page, context, url }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  const code = await signUp(page, url, newEmail());

  await page.getByRole("button", { name: "코드 복사" }).click();

  await expect(page.getByText("복사했습니다")).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(code);
});

test("시작하는 순간 서버에 연결하지 못해도 코드는 남아 있고 할 일이 보인다", async ({
  page,
  url,
  server,
}) => {
  const code = await signUp(page, url, newEmail());
  await server.stop();

  await page.getByLabel("안전한 곳에 따로 보관했습니다").check();
  await page.getByRole("button", { name: "시작하기" }).click();

  const alert = page.getByRole("alert").filter({ hasText: "서버에 연결하지 못했어요" });
  await expect(alert).toContainText("시작하기를 다시 눌러 주세요");
  await expect(alert).not.toContainText("새로 고쳐");
  await expect(page.getByText(code)).toBeVisible();
});

test("가입할 수 없으면 무엇을 고칠지 알려 준다", async ({ page, url }) => {
  await page.goto(`${url}/signup`);
  const cases = [
    { email: "name@example", message: "이메일 주소를 확인해 주세요. 예: name@example.com", field: "이메일" },
    { password: "1234567", message: "비밀번호를 8자 이상으로 정해 주세요.", field: "비밀번호" },
    { confirm: "다른 비밀번호", message: "두 비밀번호가 서로 다릅니다.", field: "비밀번호 확인" },
  ];
  for (const { email = newEmail(), password, confirm, message, field } of cases) {
    await fillSignup(page, email, password, confirm);
    const input = page.getByLabel(field, { exact: true });
    await expect(input).toHaveAccessibleDescription(new RegExp(message));
    await expect(input).toBeFocused();
    await expect(page.locator("[aria-invalid=true]")).toHaveCount(1);
  }
  await expect(heading(page, "회원가입")).toBeVisible();
});

test("이미 가입한 이메일이면 로그인하라고 알려 준다", async ({ page, url, server, web }) => {
  const email = newEmail();
  await signUp(page, url, email);

  await page.goto(`${url}/signup`);
  await fillSignup(page, email.toUpperCase());

  await expect(page.getByText("이미 가입한 이메일입니다. 로그인해 주세요.")).toBeVisible();
  expect(server.output() + web.output()).not.toContain(PASSWORD);
  await page.getByRole("link", { name: "이미 계정이 있어요" }).click();
  await expect(heading(page, "로그인")).toBeVisible();
});

test("가입하는 순간 DB 에 연결하지 못하면 할 일과 다시 누를 버튼을 알려 준다", async ({ page, url }) => {
  await page.goto(`${url}/signup`);
  await page.route("**/api/auth/signup", (route) =>
    route.fulfill({ status: 503, json: { error: "db_unavailable" } }),
  );

  await fillSignup(page, newEmail());

  const alert = page.getByRole("alert").filter({ hasText: "DB 에 연결하지 못했어요" });
  await expect(alert).toContainText("가입하기를 다시 눌러 주세요");
  await expect(page.getByLabel("이메일")).not.toHaveValue("");
});

test("키보드만으로 가입하고 현재 위치가 보인다", async ({ page, url }) => {
  const email = newEmail();
  const focusIsVisible = () =>
    page.evaluate(() => getComputedStyle(document.activeElement!).outlineStyle === "solid");
  await page.goto(`${url}/signup`);

  for (const [label, value] of [
    ["이메일", email],
    ["비밀번호", PASSWORD],
    ["비밀번호 확인", PASSWORD],
  ]) {
    await page.keyboard.press("Tab");
    await expect(page.getByLabel(label, { exact: true })).toBeFocused();
    expect(await focusIsVisible()).toBe(true);
    await page.keyboard.insertText(value);
  }
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "가입하기" })).toBeFocused();
  expect(await focusIsVisible()).toBe(true);
  await page.keyboard.press("Enter");

  // 새 화면이 나온 것을 화면 낭독기도 알 수 있게 제목에서 시작한다.
  await expect(heading(page, "복구 코드")).toBeFocused();
  for (const target of [
    page.getByRole("button", { name: "코드 복사" }),
    page.getByLabel("안전한 곳에 따로 보관했습니다"),
  ]) {
    await page.keyboard.press("Tab");
    await expect(target).toBeFocused();
    expect(await focusIsVisible()).toBe(true);
  }
  await page.keyboard.press("Space");
  await page.keyboard.press("Tab");
  await expect(page.getByRole("button", { name: "시작하기" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByText(email)).toBeVisible();
});
