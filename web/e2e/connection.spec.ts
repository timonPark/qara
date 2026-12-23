import { expect } from "@playwright/test";
import { test, UNREACHABLE_DB } from "./fixtures";

const PATHS = ["/", "/login", "/signup", "/reset-password", "/recovery-code"];

for (const path of PATHS) {
  test(`서버가 꺼져 있으면 ${path} 에 머물며 할 일을 알려 준다`, async ({
    page,
    startServer,
    startWeb,
  }) => {
    const server = await startServer();
    const web = await startWeb(server.port);
    await server.stop();

    await page.goto(web.url + path);

    const alert = page.getByRole("alert").filter({ hasText: "서버에 연결하지 못했어요" });
    await expect(alert).toContainText("scripts/dev-servers.sh start");
    await expect(page).toHaveURL(web.url + path);
  });
}

for (const path of PATHS) {
  test(`DB 가 꺼져 있으면 ${path} 에 머물며 할 일을 알려 준다`, async ({
    page,
    startServer,
    startWeb,
  }) => {
    const server = await startServer(UNREACHABLE_DB);
    const web = await startWeb(server.port);

    await page.goto(web.url + path);

    const alert = page.getByRole("alert").filter({ hasText: "DB 에 연결하지 못했어요" });
    await expect(alert).toContainText("docker compose up -d --wait");
    await expect(page).toHaveURL(web.url + path);
  });
}
