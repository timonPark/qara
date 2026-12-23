import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { newEmail, signUp, start, submitUntil } from "./signup-steps";

test("시작하는 순간 서버에 연결하지 못해도 코드는 남아 있고 할 일이 보인다", async ({ page, qara }) => {
  const code = await signUp(page, qara.web.url, newEmail());
  await qara.server.stop();

  await start(page);

  const alert = page.getByRole("alert").filter({ hasText: "서버에 연결하지 못했어요" });
  await expect(alert).toContainText("시작하기를 다시 눌러 주세요");
  await expect(alert).not.toContainText("새로 고쳐");
  await expect(page.getByText(code)).toBeVisible();
});

for (const { button, api, title } of [
  { button: "가입하기", api: "signup", title: "가입하지 못했어요" },
  { button: "시작하기", api: "login", title: "로그인하지 못했어요" },
] as const) {
  test(`뜻밖의 이유로 막히면 ${button}를 다시 누르라고 알려 준다`, async ({ page, qara }) => {
    await page.route(`**/api/auth/${api}`, (route) =>
      route.fulfill({ status: 500, json: { error: "internal" } }),
    );
    await submitUntil(page, qara.web.url, button);

    const alert = page.getByRole("alert").filter({ hasText: title });
    await expect(alert).toContainText(`${button}를 다시 눌러 주세요`);
  });
}

test("가입하는 순간 DB 에 연결하지 못하면 DB 를 켜는 명령을 알려 준다", async ({ page, qara }) => {
  await page.route("**/api/auth/signup", (route) =>
    route.fulfill({ status: 503, json: { error: "db_unavailable" } }),
  );
  await submitUntil(page, qara.web.url, "가입하기");

  const alert = page.getByRole("alert").filter({ hasText: "DB 에 연결하지 못했어요" });
  await expect(alert).toContainText("가입하기를 다시 눌러 주세요");
});

for (const body of ["", "{}"]) {
  test(`가입의 답 "${body}" 에서 코드를 읽지 못하면 버튼이 멈추지 않고 알려 준다`, async ({
    page,
    qara,
  }) => {
    await page.route("**/api/auth/signup", (route) => route.fulfill({ status: 201, body }));

    await submitUntil(page, qara.web.url, "가입하기");

    await expect(page.getByRole("alert").filter({ hasText: "가입하지 못했어요" })).toBeVisible();
    await expect(page.getByRole("button", { name: "가입하기" })).toBeVisible();
  });
}
