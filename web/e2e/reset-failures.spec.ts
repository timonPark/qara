import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { openResetWithAccount, submitReset } from "./reset-steps";

test("바꾸는 순간 서버에 연결하지 못하면 할 일을 알려 주고 넣은 값은 남아 있다", async ({ page, qara }) => {
  const input = await openResetWithAccount(page, qara.web.url);
  await qara.server.stop();

  await submitReset(page, input);

  const alert = page.getByRole("alert").filter({ hasText: "서버에 연결하지 못했어요" });
  await expect(alert).toContainText("비밀번호 바꾸기를 다시 눌러 주세요");
  await expect(alert).not.toContainText("새로 고쳐");
  await expect(page.getByLabel("복구 코드")).toHaveValue(input.code);
});
