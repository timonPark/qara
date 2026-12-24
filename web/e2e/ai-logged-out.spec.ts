import { expect } from "@playwright/test";
import { openAiSettings, openWithKey } from "./ai-steps";
import { test } from "./fixtures";
import { heading } from "./signup-steps";

test("그사이 로그아웃됐으면 AI 를 고를 때 로그인 화면이 나온다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  await page.context().clearCookies();
  // AI 를 고르면 그 AI 의 CLI 상태도 읽는다. 그쪽이 대신 로그인 화면을 열지 않게 막는다.
  await page.route("**/api/ai/cli/**", (route) => route.abort());

  await page.getByRole("radio", { name: "OpenAI" }).click();

  await expect(heading(page, "로그인")).toBeVisible();
});

test("그사이 로그아웃됐으면 답변 수준을 고를 때 로그인 화면이 나온다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  await page.context().clearCookies();

  await page.getByRole("group", { name: "PRD", exact: true }).getByRole("radio", { name: "깊게" }).click();

  await expect(heading(page, "로그인")).toBeVisible();
});

test("그사이 로그아웃됐으면 키를 지울 때 로그인 화면이 나온다", async ({ page, qara }) => {
  await openWithKey(page, qara.web.url);
  // 저장한 뒤 화면을 새로 받는 일이 끝나기 전에 로그아웃하면, 그쪽이 대신 로그인 화면을 연다.
  await page.reload();
  await page.context().clearCookies();

  await page.getByRole("button", { name: "키 지우기" }).click();

  await expect(heading(page, "로그인")).toBeVisible();
});

test("그사이 로그아웃됐으면 CLI 를 다시 확인할 때 로그인 화면이 나온다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  await page.context().clearCookies();

  await page.getByRole("button", { name: "설치와 로그인 다시 확인" }).click();

  await expect(heading(page, "로그인")).toBeVisible();
});
