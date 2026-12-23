import { expect } from "@playwright/test";
import { aiCalls, API_KEY, chooseMethod, openApiSettings, openWithKey, save } from "./ai-steps";
import { test } from "./fixtures";
import { expectAlert, expectFieldError, heading } from "./signup-steps";

test("키와 모델 이름을 저장하면 저장돼 있다는 것만 보이고, AI 는 부르지 않는다", async ({ page, qara }) => {
  await openApiSettings(page, qara.web.url);
  const key = page.getByLabel("API 키");
  await expect(key).toHaveAccessibleDescription(/저장된 키가 없습니다/);

  await key.fill(API_KEY);
  await page.getByLabel("모델 이름").fill("my-model");
  await save(page);

  for (const reopen of [async () => {}, () => page.reload()]) {
    await reopen();
    await expect(key).toHaveValue("");
    await expect(key).toHaveAccessibleDescription(/키가 저장돼 있습니다/);
    await expect(page.getByLabel("모델 이름")).toHaveValue("my-model");
    expect(await page.content()).not.toContain(API_KEY.slice(-6));
  }
  expect(await aiCalls(qara.server)).toEqual([]);
  expect(qara.server.output + qara.web.output).not.toContain(API_KEY.slice(-6));
});

test("키를 지우면 키만 없어지고, 그 자리에서 새 키를 넣을 수 있다", async ({ page, qara }) => {
  await openApiSettings(page, qara.web.url);
  await expect(page.getByRole("button", { name: "키 지우기" })).toHaveCount(0);
  await page.getByLabel("모델 이름").fill("my-model");
  await page.getByLabel("API 키").fill(API_KEY);
  await save(page);

  await page.getByRole("button", { name: "키 지우기" }).click();

  const key = page.getByLabel("API 키");
  await expect(key).toBeFocused();
  for (const reopen of [async () => {}, () => page.reload()]) {
    await reopen();
    await expect(key).toHaveAccessibleDescription(/저장된 키가 없습니다/);
    await expect(page.getByLabel("모델 이름")).toHaveValue("my-model");
    await expect(page.getByRole("button", { name: "키 지우기" })).toHaveCount(0);
  }
});

test("저장하는 도중에 키를 지우면 지운 것으로 보인다", async ({ page, qara }) => {
  await openWithKey(page, qara.web.url);
  await page.getByLabel("모델 이름").fill("my-model");
  await page.route("**/api/ai/connections/claude", async (route) => {
    const response = await route.fetch();
    await expect(page.getByLabel("API 키")).toHaveAccessibleDescription(/저장된 키가 없습니다/);
    await route.fulfill({ response });
  });
  await page.getByRole("button", { name: "저장", exact: true }).click();
  await page.getByRole("button", { name: "키 지우기" }).click();
  await expect(page.getByText("저장했습니다.")).toBeVisible();

  await expect(page.getByLabel("API 키")).toHaveAccessibleDescription(/저장된 키가 없습니다/);
});

test("저장한 뒤 키를 지우면 저장했다는 글이 사라진다", async ({ page, qara }) => {
  await openWithKey(page, qara.web.url);
  await expect(page.getByText("저장했습니다.")).toBeVisible();

  await page.getByRole("button", { name: "키 지우기" }).click();

  await expect(page.getByLabel("API 키")).toHaveAccessibleDescription(/저장된 키가 없습니다/);
  await expect(page.getByText("저장했습니다.")).toHaveCount(0);
});

test("키를 지우지 못하면 키는 남고 할 일을 알려 준다", async ({ page, qara }) => {
  await openWithKey(page, qara.web.url);
  // 저장한 뒤 화면을 새로 받는 일이 끝나기 전에 서버를 끄지 않는다.
  await page.reload();
  await qara.server.stop();

  await page.getByRole("button", { name: "키 지우기" }).click();

  await expectAlert(page, "서버에 연결하지 못했어요", "키 지우기를 다시 눌러 주세요");
  await expect(page.getByLabel("API 키")).toHaveAccessibleDescription(/키가 저장돼 있습니다/);
});

test("키 칸을 비우고 모델 이름만 바꾸면 저장된 키가 그대로다", async ({ page, qara }) => {
  await openWithKey(page, qara.web.url);
  await page.getByLabel("모델 이름").fill("other-model");
  await expect(page.getByText("저장했습니다.")).toHaveCount(0);
  await save(page);

  await page.reload();
  await expect(page.getByLabel("API 키")).toHaveAccessibleDescription(/키가 저장돼 있습니다/);
  await expect(page.getByLabel("모델 이름")).toHaveValue("other-model");
});

for (const { name, label, value, message } of [
  { name: "빈칸뿐인 키", label: "API 키", value: "   ", message: "API 키를 확인해 주세요" },
  { name: "300자를 넘는 키", label: "API 키", value: "k".repeat(301), message: "300자까지" },
  { name: "100자를 넘는 모델 이름", label: "모델 이름", value: "m".repeat(101), message: "100자까지" },
]) {
  test(`${name} 값은 저장되지 않고 고칠 것이 보인다`, async ({ page, qara }) => {
    await openApiSettings(page, qara.web.url);
    await page.getByLabel(label).fill(value);

    await page.getByRole("button", { name: "저장", exact: true }).click();

    await expectFieldError(page, label, message);
    await page.reload();
    await chooseMethod(page, "API");
    await expect(page.getByLabel("API 키")).toHaveAccessibleDescription(/저장된 키가 없습니다/);
    await expect(page.getByLabel("모델 이름")).toHaveValue("");
  });
}

for (const secretKey of ["", "모양이 틀린 비밀 키"]) {
  test(`비밀 키가 "${secretKey}" 여도 서버는 켜지고, 키 저장은 거절되며 할 일이 보인다`, async ({
    page,
    startServer,
    startWeb,
  }) => {
    const server = await startServer(undefined, undefined, { QARA_SECRET_KEY: secretKey });
    const web = await startWeb(server.port);
    await openApiSettings(page, web.url);
    await page.getByLabel("API 키").fill(API_KEY);

    await page.getByRole("button", { name: "저장", exact: true }).click();

    await expectAlert(page, "API 키를 보관할 비밀 키를 쓸 수 없어요", "QARA_SECRET_KEY");
    expect(server.output).toContain("QARA_SECRET_KEY");
    if (secretKey !== "") expect(server.output).not.toContain(secretKey);
    await page.reload();
    await chooseMethod(page, "API");
    await expect(page.getByLabel("API 키")).toHaveAccessibleDescription(/저장된 키가 없습니다/);
  });
}

test("그사이 로그아웃됐으면 저장할 때 로그인 화면이 나온다", async ({ page, qara }) => {
  await openApiSettings(page, qara.web.url);
  await page.context().clearCookies();

  await page.getByRole("button", { name: "저장", exact: true }).click();

  await expect(heading(page, "로그인")).toBeVisible();
});

test("저장하고 나갔다가 뒤로 와도 저장한 것이 보인다", async ({ page, qara }) => {
  await openApiSettings(page, qara.web.url);
  await page.getByLabel("API 키").fill(API_KEY);
  await save(page);
  await page.getByRole("link", { name: "돌아가기" }).click();
  await expect(heading(page, "내 앱")).toBeVisible();

  await page.goBack();

  await expect(page.getByLabel("API 키")).toHaveAccessibleDescription(/키가 저장돼 있습니다/);
});

test("구독으로 바꾸면 키와 모델 이름 없이 부르고, API 로 돌아오면 그대로 있다", async ({ page, qara }) => {
  await openApiSettings(page, qara.web.url);
  await page.getByLabel("API 키").fill(API_KEY);
  await page.getByLabel("모델 이름").fill("my-model");
  await save(page);

  await chooseMethod(page, "구독");
  await save(page);
  await page.reload();

  await expect(page.getByRole("radio", { name: "구독" })).toBeChecked();
  await page.getByRole("button", { name: "연결 확인" }).click();
  await expect(page.getByText("연결됐습니다.")).toBeVisible();
  expect(await aiCalls(qara.server)).toMatchObject([{ method: "subscription", model: null }]);
  await chooseMethod(page, "API");
  await expect(page.getByLabel("API 키")).toHaveAccessibleDescription(/키가 저장돼 있습니다/);
  await expect(page.getByLabel("모델 이름")).toHaveValue("my-model");
});

test("한 계정의 키와 모델 이름은 다른 계정에 보이지도 쓰이지도 않는다", async ({ page, qara }) => {
  await openApiSettings(page, qara.web.url);
  await page.getByLabel("API 키").fill(API_KEY);
  await page.getByLabel("모델 이름").fill("my-model");
  await save(page);
  await page.context().clearCookies();

  await openApiSettings(page, qara.web.url);

  await expect(page.getByLabel("API 키")).toHaveAccessibleDescription(/저장된 키가 없습니다/);
  await expect(page.getByLabel("모델 이름")).toHaveValue("");
  await save(page);
  await page.getByRole("button", { name: "연결 확인" }).click();
  await expectAlert(page, "저장된 API 키가 없어요");
  expect(await aiCalls(qara.server)).toEqual([]);
});
