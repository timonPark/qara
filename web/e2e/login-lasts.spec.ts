import { chromium, expect, type Page } from "@playwright/test";
import { test, UNREACHABLE_DB } from "./fixtures";
import { logInWithNewAccount } from "./login-steps";
import { heading } from "./signup-steps";

/** 사용자 폴더 하나로 브라우저를 켜서 쓰고, 끝나면 완전히 끈다. */
async function inBrowser<Outcome>(
  profile: string,
  use: (page: Page) => Promise<Outcome>,
): Promise<Outcome> {
  const context = await chromium.launchPersistentContext(profile);
  try {
    return await use(await context.newPage());
  } finally {
    await context.close();
  }
}

test("브라우저를 껐다 켜도 첫 화면이 그대로 열린다", async ({ qara }, testInfo) => {
  const profile = testInfo.outputPath("profile");
  const email = await inBrowser(profile, (page) => logInWithNewAccount(page, qara.web.url));

  await inBrowser(profile, async (page) => {
    await page.goto(qara.web.url);
    await expect(page.getByText(email)).toBeVisible();
  });
});

test("DB 가 끊겨도 로그인 화면으로 가지 않고, 다시 이어지면 로그인된 첫 화면이 나온다", async ({
  page,
  qara,
  startServer,
}) => {
  const email = await logInWithNewAccount(page, qara.web.url);
  await qara.server.stop();
  const cutOff = await startServer(UNREACHABLE_DB, qara.server.port);

  await page.reload();
  const alert = page.getByRole("alert").filter({ hasText: "DB 에 연결하지 못했어요" });
  await expect(alert).toContainText("docker compose up -d --wait");
  await expect(heading(page, "내 앱")).toBeVisible();

  await cutOff.stop();
  await startServer(undefined, qara.server.port);
  await page.reload();
  await expect(page.getByText(email)).toBeVisible();
});

test("서버가 모르는 로그인 쿠키면 로그인 화면이 나온다", async ({ page, context, qara }) => {
  await context.addCookies([{ name: "qara_session", value: "expired", url: qara.web.url }]);

  await page.goto(qara.web.url);

  await expect(heading(page, "로그인")).toBeVisible();
});
