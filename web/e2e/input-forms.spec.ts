import { expect, type Page } from "@playwright/test";
import { type Qara, test } from "./fixtures";
import { openForm } from "./instance-steps";
import { submitLogin } from "./login-steps";
import { openCodeStep, openPasswordStep } from "./reset-steps";
import { newEmail, PASSWORD, signUp } from "./signup-steps";

type OpenForm = (page: Page, qara: Qara) => Promise<unknown>;

/** 이 주소의 화면을 연다. */
function openPath(path: string): OpenForm {
  return (page, qara) => page.goto(qara.web.url + path);
}

/** 새 인스턴스의 폼에는 로그아웃 폼이 함께 있어, 그쪽도 함께 본다. */
async function openNewInstanceForm(page: Page, qara: Qara): Promise<void> {
  await signUp(page, qara.web.url, newEmail());
  await openForm(page);
}

const FORMS: Readonly<Record<string, OpenForm>> = {
  로그인: openPath("/login"),
  회원가입: openPath("/signup"),
  "초기화의 이메일": openPath("/reset-password"),
  "초기화의 코드": openCodeStep,
  "초기화의 새 비밀번호": openPasswordStep,
  "새 인스턴스": openNewInstanceForm,
};

// 스크립트가 켜지기 전에 보내도 넣은 값이 주소에 붙지 않는다.
for (const [name, open] of Object.entries(FORMS)) {
  test(`${name} 폼은 post 로 보낸다`, async ({ page, qara }) => {
    await open(page, qara);

    const forms = await page.locator("form").all();
    expect(forms.length).toBeGreaterThan(0);
    for (const form of forms) await expect(form).toHaveAttribute("method", "post");
  });
}

for (const { name, note } of [
  { name: "초기화의 이메일", note: /^가입한 이메일로 비밀번호를 다시 정할 코드를 보냅니다\./ },
  { name: "초기화의 코드", note: /^\S+ 로 가입했다면 숫자 6자리 코드가 메일로 갑니다\./ },
  { name: "초기화의 새 비밀번호", note: /^바꾸면 로그인해 있던 다른 브라우저는 모두 로그아웃됩니다\./ },
]) {
  test(`${name} 폼은 안내 글로 시작한다`, async ({ page, qara }) => {
    await FORMS[name](page, qara);

    await expect(page.locator("form")).toHaveText(note);
  });
}

test("폼을 보내는 중에는 그렇다고 보이고, 다시 눌러도 한 번만 보낸다", async ({ page, qara }) => {
  const sent: string[] = [];
  await page.route("**/api/auth/login", (route) => {
    sent.push(route.request().url());
  });
  await page.goto(`${qara.web.url}/login`);

  await submitLogin(page, newEmail(), PASSWORD);
  const busy = page.getByRole("button", { name: "로그인하는 중" });
  await expect(busy).toHaveAttribute("aria-disabled", "true");
  await busy.click({ force: true });

  expect(sent).toHaveLength(1);
});
