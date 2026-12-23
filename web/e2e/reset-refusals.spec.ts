import { expect } from "@playwright/test";
import { test } from "./fixtures";
import {
  openCodeStep,
  openPasswordStep,
  requestCode,
  submitCode,
  submitNewPassword,
} from "./reset-steps";
import { expectFieldError, heading } from "./signup-steps";

for (const email of ["", "name@example"]) {
  test(`이메일이 "${email}" 이면 그 칸에 무엇을 넣을지 알려 준다`, async ({ page, qara }) => {
    await requestCode(page, qara.web.url, email);

    await expectFieldError(page, "이메일", "이메일 주소를 확인해 주세요. 예: name@example.com");
  });
}

test("코드를 비워 두면 그 칸에 무엇을 넣을지 알려 준다", async ({ page, qara }) => {
  await openCodeStep(page, qara);

  await submitCode(page, "");

  await expectFieldError(page, "코드", "메일로 받은 숫자 6자리를 입력해 주세요.");
});

test("새 비밀번호가 짧거나 서로 다르면 알려 주고, 고치면 바뀐다", async ({ page, qara }) => {
  await openPasswordStep(page, qara);

  await submitNewPassword(page, "1234567");
  await expectFieldError(page, "새 비밀번호", "비밀번호를 8자 이상으로 정해 주세요.");
  await submitNewPassword(page, "새 비밀번호 5678", "다른 비밀번호");
  await expectFieldError(page, "새 비밀번호 확인", "두 비밀번호가 서로 다릅니다.");
  await submitNewPassword(page);

  await expect(heading(page, "내 앱")).toBeVisible();
});

test("새 비밀번호를 정하는 사이 코드를 못 쓰게 되면 코드 칸으로 돌아가 알려 준다", async ({
  page,
  qara,
}) => {
  await openPasswordStep(page, qara);
  await page.route("**/api/auth/reset", (route) =>
    route.fulfill({ status: 401, json: { error: "invalid_code" } }),
  );

  await submitNewPassword(page);

  await expectFieldError(page, "코드", "코드가 맞지 않거나 쓸 수 있는 시간이 지났습니다.");
});
