import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { logInWithNewAccount } from "./login-steps";
import { heading } from "./signup-steps";

test("로그아웃하면 로그인 화면이 나오고, 뒤로 가도 첫 화면이 보이지 않는다", async ({
  page,
  context,
  qara,
}) => {
  const email = await logInWithNewAccount(page, qara.web.url);
  // 뒤로 갈 첫 화면을 앱 안에 하나 만든다.
  await page.evaluate(() => history.pushState(null, "", "/?again"));

  await page.getByRole("button", { name: "로그아웃" }).click();
  await expect(heading(page, "로그인")).toBeVisible();
  expect(await context.cookies()).toEqual([]);
  await page.goBack();

  await expect(heading(page, "로그인")).toBeVisible();
  await expect(page.getByText(email)).toHaveCount(0);
});

test("로그아웃하는 순간 서버에 연결하지 못하면 첫 화면에 머물며 할 일을 알려 준다", async ({ page, qara }) => {
  const email = await logInWithNewAccount(page, qara.web.url);
  await qara.server.stop();

  await page.getByRole("button", { name: "로그아웃" }).click();

  const alert = page.getByRole("alert").filter({ hasText: "서버에 연결하지 못했어요" });
  await expect(alert).toContainText("로그아웃을 다시 눌러 주세요");
  await expect(page.getByText(email)).toBeVisible();
});

// 브라우저는 다른 주소로 떠날 때 화면을 통째로 얼려 두었다가 뒤로 가기에서 되살릴 수 있다.
test("브라우저가 얼려 둔 화면은 비어 있고, 되살리면 서버에서 새로 받는다", async ({ page, context, qara }) => {
  const email = await logInWithNewAccount(page, qara.web.url);

  await page.evaluate(() =>
    window.dispatchEvent(new PageTransitionEvent("pagehide", { persisted: true })),
  );
  await expect(page.getByText(email)).toHaveCount(0);
  await context.clearCookies();
  await page.evaluate(() =>
    window.dispatchEvent(new PageTransitionEvent("pageshow", { persisted: true })),
  );

  await expect(heading(page, "로그인")).toBeVisible();
});

test("로그아웃하는 중에는 그렇다고 보이고, 다시 눌러도 한 번만 보낸다", async ({ page, qara }) => {
  await logInWithNewAccount(page, qara.web.url);
  const sent: string[] = [];
  await page.route("**/api/auth/logout", (route) => {
    sent.push(route.request().url());
  });

  await page.getByRole("button", { name: "로그아웃" }).click();
  const busy = page.getByRole("button", { name: "로그아웃하는 중" });
  await expect(busy).toHaveAttribute("aria-disabled", "true");
  await busy.click({ force: true });

  expect(sent).toHaveLength(1);
});
