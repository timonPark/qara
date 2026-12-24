import { expect, type Locator, type Page, type Route } from "@playwright/test";
import { chooseMethod, openAiSettings, save } from "./ai-steps";
import { test } from "./fixtures";
import { expectAlert, heading } from "./signup-steps";

/** 이 단계의 답변 수준을 고르는 묶음. */
function levelsOf(page: Page, stage: string): Locator {
  return page.getByRole("group", { name: stage, exact: true });
}

/** 네 단계에 골라져 있는 수준이 이것인지 확인한다. */
async function expectLevels(page: Page, levels: Readonly<Record<string, string>>): Promise<void> {
  for (const [stage, level] of Object.entries(levels)) {
    await expect(levelsOf(page, stage).getByRole("radio", { name: level })).toBeChecked();
  }
}

const FIRST_LEVELS = { 프로토타입: "기본", PRD: "기본", TRD: "깊게", 디자인: "기본" } as const;

test("새 계정은 네 단계의 답변 수준을 고를 수 있고, TRD 만 깊게다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);

  await expectLevels(page, FIRST_LEVELS);
  for (const stage of Object.keys(FIRST_LEVELS)) {
    await expect(levelsOf(page, stage).getByRole("radio")).toHaveCount(2);
  }
  for (const stage of ["문제인식", "문제정의"]) await expect(levelsOf(page, stage)).toHaveCount(0);
});

/** 이 단계의 수준을 고르고, 저장될 때까지 기다린다. */
async function chooseLevel(page: Page, stage: string, level: string): Promise<void> {
  const saved = page.waitForResponse("**/api/ai/levels");
  await levelsOf(page, stage).getByRole("radio", { name: level }).check();
  expect((await saved).status()).toBe(204);
}

test("한 단계의 수준을 고르면 바로 저장되고, 나머지 단계는 그대로다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);

  await chooseLevel(page, "PRD", "깊게");

  for (const reopen of [async () => {}, () => page.reload()]) {
    await reopen();
    await expectLevels(page, { ...FIRST_LEVELS, PRD: "깊게" });
  }
});

test("저장하지 못하면 고르기 전으로 두고 할 일을 알려 준다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  await page.route("**/api/ai/levels", (route) =>
    route.fulfill({ status: 500, json: { error: "internal" } }),
  );

  await levelsOf(page, "디자인").getByRole("radio", { name: "깊게" }).click();

  await expectAlert(page, "디자인의 답변 수준을 바꾸지 못했어요", "다시 골라 주세요");
  await expectLevels(page, FIRST_LEVELS);
});

/** 답변 수준이 통하는 Claude 와, 통하지 않는 OpenAI 를 고를 수 있는 설정. */
const SETTINGS = {
  provider: "claude",
  available: [
    { provider: "claude", methods: [{ method: "api", supports_level: true }] },
    { provider: "openai", methods: [{ method: "api", supports_level: false }] },
  ],
  connections: [],
  levels: { prototype: "default", prd: "default", trd: "deep", design: "default" },
};

const testWithUnsupported = test.extend({
  fakeAnswer: {
    status: 404,
    body: "{}",
    bodies: { "/auth/me": '{"email":"a@example.com"}', "/ai/settings": JSON.stringify(SETTINGS) },
  },
});

testWithUnsupported("답변 수준이 통하지 않는 연결을 고르면 그렇다고 알리고, 수준은 그대로다", async ({
  page,
  fakeAxum,
  startWeb,
}) => {
  const web = await startWeb(fakeAxum.port);
  await page.goto(`${web.url}/settings/ai`);
  const notice = page.getByText("지금 연결에서는 답변 수준이 통하지 않습니다.");

  for (const { provider, count } of [
    { provider: "Claude", count: 0 },
    { provider: "OpenAI", count: 1 },
    { provider: "Claude", count: 0 },
  ]) {
    await page.getByRole("radio", { name: provider }).check();
    await expect(page.getByRole("radio", { name: provider })).toBeChecked();
    await expect(notice).toHaveCount(count);
    await expectLevels(page, FIRST_LEVELS);
  }
});

/** Claude 의 두 연결 방식 가운데 구독에서만 답변 수준이 통하는 설정. */
const TWO_METHODS = {
  ...SETTINGS,
  available: [
    {
      provider: "claude",
      methods: [
        { method: "subscription", supports_level: true },
        { method: "api", supports_level: false },
      ],
    },
  ],
};

const testWithTwoMethods = test.extend({
  fakeAnswer: {
    status: 404,
    body: "{}",
    bodies: {
      "/auth/me": '{"email":"a@example.com"}',
      "/ai/settings": JSON.stringify(TWO_METHODS),
      "/ai/connections/claude": "",
    },
  },
});

testWithTwoMethods("통하지 않는다는 안내는 저장한 연결 방식을 따른다", async ({ page, fakeAxum, startWeb }) => {
  const web = await startWeb(fakeAxum.port);
  await page.goto(`${web.url}/settings/ai`);
  const notice = page.getByText("지금 연결에서는 답변 수준이 통하지 않습니다.");

  await chooseMethod(page, "API");
  await expect(notice).toHaveCount(0);
  await save(page);

  await expect(notice).toBeVisible();
});

test("한 단계를 저장하는 동안 다른 단계를 골라도 둘 다 저장된다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  const saved: number[] = [];
  page.on("response", (response) => {
    if (response.url().endsWith("/api/ai/levels")) saved.push(response.status());
  });
  // 먼저 고른 것이 나중에 저장되게 붙잡아 둔다.
  const holdFirst = async (route: Route): Promise<void> => {
    await expect.poll(() => saved).toHaveLength(1);
    await route.continue();
  };
  await page.route("**/api/ai/levels", holdFirst, { times: 1 });

  await levelsOf(page, "PRD").getByRole("radio", { name: "깊게" }).check();
  await levelsOf(page, "디자인").getByRole("radio", { name: "깊게" }).check();
  await expect.poll(() => saved).toEqual([204, 204]);

  await page.reload();
  await expectLevels(page, { ...FIRST_LEVELS, PRD: "깊게", 디자인: "깊게" });
});

test("수준을 고르고 나갔다가 뒤로 와도 고른 것이 보인다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  await chooseLevel(page, "TRD", "기본");
  await page.getByRole("link", { name: "돌아가기" }).click();
  await expect(heading(page, "내 앱")).toBeVisible();

  await page.goBack();

  await expectLevels(page, { ...FIRST_LEVELS, TRD: "기본" });
});
