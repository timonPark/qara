import { expect, type Locator } from "@playwright/test";
import { test } from "./fixtures";
import { openNewInstance } from "./instance-steps";
import { openStage } from "./recheck-steps";
import { savedAnswers } from "./test-db";
import { analyze, analyzeButton, cards, openReadyTrd, techField, threeOptions, written } from "./trd-steps";

/** 고르는 질문과 그 보기들. 이슈의 표와 같다. 첫 보기는 답하지 않은 것이다. */
const QUESTIONS = {
  "무엇을 만드나요?": ["고르지 않음", "웹", "모바일 앱", "웹과 모바일 앱"],
  "누가 만드나요?": ["고르지 않음", "혼자, AI 코딩 도구와 함께", "여러 명이 함께"],
  "얼마나 많이 쓰나요?": ["모르겠어요", "수십 명까지", "수백~수천 명", "그보다 많음"],
  "무엇이 가장 중요한가요?": [
    "모르겠어요",
    "빨리 만들기",
    "아는 기술로 만들기",
    "관리하기 쉬움",
    "사용자가 늘어도 버팀",
    "보안과 비용",
  ],
} as const;

test("PRD 를 확정하지 않았으면 분석 버튼이 꺼져 있고 이유가 보인다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);

  await openStage(page, 4, "TRD");

  await expect(analyzeButton(page)).toBeDisabled();
  await expect(analyzeButton(page)).toHaveAccessibleDescription(/먼저 .+ 단계를 확정해 주세요\./);
});

test("다섯 질문이 보이고, 하나도 답하지 않아도 카드 세 장이 나온다", async ({ page, qara }) => {
  await openReadyTrd(page, qara);
  for (const [question, choices] of Object.entries(QUESTIONS)) {
    await expect(page.getByLabel(question).getByRole("option")).toHaveText([...choices]);
  }
  await expect(techField(page)).toHaveValue("");

  await analyze(page, qara);

  const empty = { target: null, builder: null, scale: null, priority: null, required_tech: null };
  expect(await savedAnswers(page)).toEqual([empty]);
  await expect(page.getByRole("radio", { checked: true })).toHaveCount(0);
  await expect(analyzeButton(page)).toHaveCount(0);
  const [light, strong] = [cards(page).nth(0), cards(page).nth(1)];
  await expect(light).toContainText("가벼운 안");
  await expect(light).toContainText("서버따로 두지 않음");
  await expect(light).not.toContainText("추가 저장소");
  await expect(strong).toContainText("화면Next.js");
  await expect(strong).toContainText("서버Java / Spring Boot");
  await expect(strong).toContainText("기본 저장소PostgreSQL");
  await expect(strong).toContainText("추가 저장소Redis: 목록을 빨리 보여 줍니다");
});

test("고른 답과 적은 기술이 그대로 저장되고, 그 기술은 세 카드에 내가 적은 것으로 보인다", async ({ page, qara }) => {
  await openReadyTrd(page, qara);
  await page.getByLabel("무엇을 만드나요?").selectOption("웹");
  await page.getByLabel("누가 만드나요?").selectOption("혼자, AI 코딩 도구와 함께");
  await page.getByLabel("얼마나 많이 쓰나요?").selectOption("수백~수천 명");
  await page.getByLabel("무엇이 가장 중요한가요?").selectOption("보안과 비용");
  await techField(page).fill(" Gleam 을 써 봤어요");

  await analyze(page, qara, threeOptions([written("Gleam")]));

  const required_tech = " Gleam 을 써 봤어요";
  const picked = { target: "web", builder: "solo", scale: "medium", priority: "security_cost" };
  expect(await savedAnswers(page)).toEqual([{ ...picked, required_tech }]);
  for (const index of [0, 1, 2]) {
    await expect(cards(page).nth(index)).toContainText("Gleam (직접 적은 기술)");
  }
});

/** 이 요소들이 놓인 세로 자리. 같은 줄에 있으면 모두 같다. */
async function topsOf(elements: Locator): Promise<ReadonlySet<number>> {
  const tops = await elements.evaluateAll((found) => found.map((one) => one.getBoundingClientRect().top));
  return new Set(tops);
}

test("넓은 화면에서는 세 카드가 나란히, 좁은 화면에서는 위아래로 놓이고 옆으로 넘치지 않는다", async ({ page, qara }) => {
  await openReadyTrd(page, qara);
  expect((await topsOf(page.getByRole("combobox"))).size).toBe(2);
  await analyze(page, qara);

  expect((await topsOf(cards(page))).size).toBe(1);

  await page.setViewportSize({ width: 390, height: 844 });
  expect((await topsOf(cards(page))).size).toBe(3);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});
