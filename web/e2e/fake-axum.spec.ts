import { expect } from "@playwright/test";
import { test } from "./fixtures";

for (const path of ["/", "/login", "/signup", "/reset-password"]) {
  test(`로그인했는지 알 수 없으면 ${path} 에 머물며 알려 준다`, async ({
    page,
    fakeAxum,
    startWeb,
  }) => {
    const web = await startWeb(fakeAxum.port);

    await page.goto(web.url + path);

    const alert = page.getByRole("alert").filter({ hasText: "화면을 불러오지 못했어요" });
    await expect(alert).toContainText("새로 고쳐 주세요");
    await expect(page).toHaveURL(web.url + path);
  });
}

test("브라우저의 POST 에 실린 쿠키를 서버까지 넘긴다", async ({ request, fakeAxum, startWeb }) => {
  const web = await startWeb(fakeAxum.port);

  await request.post(`${web.url}/api/auth/login`, { headers: { cookie: "theme=dark" }, data: {} });

  const received = fakeAxum.requests.find(({ url }) => url === "/auth/login");
  expect(received?.headers.cookie).toBe("theme=dark");
});

test.describe("연결을 확인한 직후 DB 가 끊기면", () => {
  test.use({ fakeAnswer: { status: 503, body: '{"error":"db_unavailable"}' } });

  test("첫 화면이 DB 를 켜는 방법을 알려 준다", async ({ page, fakeAxum, startWeb }) => {
    const web = await startWeb(fakeAxum.port);

    await page.goto(web.url);

    const alert = page.getByRole("alert").filter({ hasText: "DB 에 연결하지 못했어요" });
    await expect(alert).toContainText("새로 고쳐 주세요");
  });
});
