import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { createButton, fillForm, instanceLinks, openForm, READING_CLUB } from "./instance-steps";
import { expectFieldError, newEmail, signUp } from "./signup-steps";

for (const { problem, input, label, message } of [
  {
    problem: "이름이 빈칸뿐이면",
    input: { ...READING_CLUB, name: "  " },
    label: "앱 이름",
    message: "앱 이름을 적어 주세요.",
  },
  {
    problem: "이름이 100자를 넘으면",
    input: { ...READING_CLUB, name: "가".repeat(101) },
    label: "앱 이름",
    message: "앱 이름을 100자 이하로 줄여 주세요.",
  },
  {
    problem: "불편한 점이 빈칸뿐이면",
    input: { ...READING_CLUB, why: " \n " },
    label: "지금 불편한 점",
    message: "지금 불편한 점을 적어 주세요. 한 문장이어도 됩니다.",
  },
]) {
  test(`${problem} 만들지 않고 무엇을 고칠지 알려 준다`, async ({ page, qara }) => {
    await signUp(page, qara.web.url, newEmail());
    await openForm(page);
    await fillForm(page, input);

    await createButton(page).click();

    await expectFieldError(page, label, message);
    // 적은 글은 그대로 남아, 틀린 것만 고치면 된다.
    await expect(page.getByLabel("앱 이름")).toHaveValue(input.name);
    await expect(page.getByLabel("지금 불편한 점")).toHaveValue(input.why);
    await page.reload();
    await expect(page.getByText("아직 인스턴스가 없습니다.")).toBeVisible();
    await expect(instanceLinks(page)).toHaveCount(0);
  });
}
