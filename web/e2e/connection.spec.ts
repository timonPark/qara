import { expect } from "@playwright/test";
import { test } from "./processes";

test("서버와 DB 가 켜져 있으면 연결됐다고 보이고, 서버를 끄면 할 일을 알려 준다", async ({
  page,
  startServer,
  startWeb,
}) => {
  const server = await startServer();
  const web = await startWeb(server.port);

  await page.goto(`http://127.0.0.1:${web.port}`);
  await expect(page.getByText("서버와 DB 가 연결됐어요")).toBeVisible();

  await server.stop();
  await page.reload();
  const alert = page.getByRole("alert").filter({ hasText: "서버에 연결하지 못했어요" });
  await expect(alert).toContainText("scripts/dev-servers.sh start");
});

test("DB 가 꺼져 있으면 DB 를 켜는 명령을 알려 준다", async ({ page, startServer, startWeb }) => {
  // 1번 포트에는 아무것도 없다.
  const server = await startServer("postgres://qara:qara@127.0.0.1:1/qara");
  const web = await startWeb(server.port);

  await page.goto(`http://127.0.0.1:${web.port}`);

  const alert = page.getByRole("alert").filter({ hasText: "DB 에 연결하지 못했어요" });
  await expect(alert).toContainText("docker compose up -d --wait");
});
