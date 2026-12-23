import { expect } from "@playwright/test";
import { test } from "./processes";

for (const path of ["/", "/signup", "/login", "/recovery-code"]) {
  test(`서버가 꺼져 있으면 ${path} 에서 다른 화면으로 보내지 않고 할 일을 알려 준다`, async ({
    page,
    startServer,
    startWeb,
  }) => {
    const server = await startServer();
    const web = await startWeb(server.port);
    await server.stop();

    await page.goto(`http://127.0.0.1:${web.port}${path}`);

    const alert = page.getByRole("alert").filter({ hasText: "서버에 연결하지 못했어요" });
    await expect(alert).toContainText("scripts/dev-servers.sh start");
    await expect(page).toHaveURL(`http://127.0.0.1:${web.port}${path}`);
  });
}

for (const path of ["/", "/signup", "/login", "/recovery-code"]) {
  test(`DB 가 꺼져 있으면 ${path} 에서 다른 화면으로 보내지 않고 DB 를 켜는 명령을 알려 준다`, async ({
    page,
    startServer,
    startWeb,
  }) => {
    // 1번 포트에는 아무것도 없다.
    const server = await startServer("postgres://qara:qara@127.0.0.1:1/qara");
    const web = await startWeb(server.port);

    await page.goto(`http://127.0.0.1:${web.port}${path}`);

    const alert = page.getByRole("alert").filter({ hasText: "DB 에 연결하지 못했어요" });
    await expect(alert).toContainText("docker compose up -d --wait");
    await expect(page).toHaveURL(`http://127.0.0.1:${web.port}${path}`);
  });
}
