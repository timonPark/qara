import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { SENDER } from "./inbox";
import { openCodeStep, openPasswordStep, requestCode, submitCode, submitNewPassword } from "./reset-steps";
import { newEmail } from "./signup-steps";

/** 메일 서버에 로그인할 때 보내는, base64 로 바꾼 계정. */
const SENDER_LOGIN = Buffer.from(`\0${SENDER.address}\0${SENDER.password}`).toString("base64");

for (const { error, title, todo } of [
  {
    error: "mail_not_configured",
    title: "메일을 보낼 계정이 없어요",
    todo: ".env 에 MAIL_ADDRESS 와 MAIL_APP_PASSWORD 를 넣고 서버를 다시 켠 뒤 코드 보내기를 다시 눌러 주세요.",
  },
  {
    error: "mail_unavailable",
    title: "메일을 보내지 못했어요",
    todo: "인터넷 연결과 .env 의 메일 계정을 확인한 뒤 코드 보내기를 다시 눌러 주세요.",
  },
]) {
  test(`${error} 면 할 일을 알려 주고 이메일은 남아 있다`, async ({ page, qara }) => {
    const email = newEmail();
    await page.route("**/api/auth/reset-code", (route) =>
      route.fulfill({ status: 503, json: { error } }),
    );

    await requestCode(page, qara.web.url, email);

    const alert = page.getByRole("alert").filter({ hasText: title });
    await expect(alert).toContainText(todo);
    await expect(page.getByLabel("이메일")).toHaveValue(email);
  });
}

test("바꾸는 순간 서버에 연결하지 못하면 할 일을 알려 주고 넣은 값은 남아 있다", async ({ page, qara }) => {
  await openPasswordStep(page, qara);
  await qara.server.stop();

  await submitNewPassword(page, "새 비밀번호 5678");

  const alert = page.getByRole("alert").filter({ hasText: "서버에 연결하지 못했어요" });
  await expect(alert).toContainText("비밀번호 바꾸기를 다시 눌러 주세요");
  await expect(page.getByLabel("새 비밀번호 확인")).toHaveValue("새 비밀번호 5678");
});

test("다시 보내지 못하면 알려 주고, 앞서 받은 코드는 그대로 쓸 수 있다", async ({ page, qara }) => {
  const { code } = await openCodeStep(page, qara);
  qara.inbox.goDown();

  await page.getByRole("button", { name: "코드 다시 보내기" }).click();
  const alert = page.getByRole("alert").filter({ hasText: "메일을 보내지 못했어요" });
  await expect(alert).toContainText("앞서 받은 코드는 그대로 쓸 수 있습니다.");
  await submitCode(page, code);

  await expect(page.getByLabel("새 비밀번호", { exact: true })).toBeVisible();
  // 메일 서버가 거절해도 앱 비밀번호가 로그에 남지 않는다.
  expect(qara.server.output).toContain("메일을 보내지 못했다");
  expect(qara.server.output).not.toContain(SENDER.password);
  expect(qara.server.output).not.toContain(SENDER_LOGIN);
});
