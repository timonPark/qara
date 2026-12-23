import { expect } from "@playwright/test";
import type { FakeAnswer } from "./fake-axum";
import { test } from "./fixtures";
import { expectAlert, heading, newEmail, signUp } from "./signup-steps";

test("첫 화면에서 AI 설정으로 가면 Claude 와 API 가 골라져 있다", async ({ page, qara }) => {
  await signUp(page, qara.web.url, newEmail());

  await page.getByRole("link", { name: "AI 설정" }).click();

  await expect(heading(page, "AI 설정")).toBeVisible();
  await expect(page).toHaveURL(`${qara.web.url}/settings/ai`);
  await expect(page.getByRole("radio")).toHaveCount(2);
  await expect(page.getByRole("radio", { name: "Claude" })).toBeChecked();
  await expect(page.getByRole("radio", { name: "API" })).toBeChecked();
  await page.getByRole("link", { name: "돌아가기" }).click();
  await expect(heading(page, "내 앱")).toBeVisible();
});

test("로그인하지 않고 AI 설정을 열면 로그인 화면이 나온다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/settings/ai`);

  await expect(heading(page, "로그인")).toBeVisible();
});

/** 연결 목록에 Claude 와 OpenAI 가 있고, Claude 에만 키를 저장한 설정. */
const TWO_PROVIDERS = {
  provider: "claude",
  available: ["claude", "openai"].map((provider) => ({
    provider,
    methods: [{ method: "api", supports_level: false }],
  })),
  connections: [
    { provider: "claude", method: "api", has_api_key: true, model: "my-model", base_url: null },
  ],
};

const TWO_PROVIDERS_ANSWER: FakeAnswer = {
  status: 404,
  body: "{}",
  bodies: { "/auth/me": '{"email":"a@example.com"}', "/ai/settings": JSON.stringify(TWO_PROVIDERS) },
};

/** 고를 수 있는 AI 가 둘인 서버로 돌리는 테스트. */
const testWithTwo = test.extend({ fakeAnswer: TWO_PROVIDERS_ANSWER });

testWithTwo("고르는 대로 저장하고, 그 AI 의 연결 정보를 보여 준다", async ({ page, fakeAxum, startWeb }) => {
  const web = await startWeb(fakeAxum.port);
  await page.goto(`${web.url}/settings/ai`);
  await expect(page.getByLabel("모델 이름")).toHaveValue("my-model");

  await page.getByRole("radio", { name: "OpenAI" }).check();

  await expect(page.getByRole("radio", { name: "OpenAI" })).toBeChecked();
  await expect(page.getByLabel("모델 이름")).toHaveValue("");
  await expect(page.getByLabel("API 키")).toHaveAccessibleDescription(/저장된 키가 없습니다/);
  const puts = (): readonly unknown[] =>
    fakeAxum.requests.filter(({ method }) => method === "PUT").map(({ url }) => url);
  await expect.poll(puts).toEqual(["/ai/settings"]);
});

testWithTwo("바꾸지 못하면 고르기 전으로 두고 할 일을 알려 준다", async ({ page, fakeAxum, startWeb }) => {
  const web = await startWeb(fakeAxum.port);
  await page.route("**/api/ai/settings", (route) =>
    route.fulfill({ status: 500, json: { error: "internal" } }),
  );
  await page.goto(`${web.url}/settings/ai`);

  await page.getByRole("radio", { name: "OpenAI" }).click();

  await expectAlert(page, "AI 를 바꾸지 못했어요", "다시 골라 주세요");
  await expect(page.getByRole("radio", { name: "Claude" })).toBeChecked();
});

testWithTwo("고른 AI 를 저장하는 동안에는 연결 확인을 할 수 없다", async ({ page, fakeAxum, startWeb }) => {
  const web = await startWeb(fakeAxum.port);
  await page.route("**/api/ai/settings", async (route) => {
    await expect(page.getByRole("button", { name: "연결 확인" })).toBeDisabled();
    await route.continue();
  });
  await page.goto(`${web.url}/settings/ai`);

  await page.getByRole("radio", { name: "OpenAI" }).check();

  await expect.poll(() => fakeAxum.requests.some(({ method }) => method === "PUT")).toBe(true);
  await expect(page.getByRole("button", { name: "연결 확인" })).toBeEnabled();
});
