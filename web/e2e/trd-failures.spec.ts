import { expect } from "@playwright/test";
import { failureNotices, setScript } from "./ai-steps";
import { test } from "./fixtures";
import { expectAlert } from "./signup-steps";
import { savedAnswers } from "./test-db";
import {
  analyze,
  analyzeButton,
  answerOf,
  cards,
  changePrd,
  openReadyTrd,
  techField,
  threeOptions,
  written,
} from "./trd-steps";

test("기술을 200자 넘게 적으면 그 칸에 고칠 것이 보이고, 줄이면 시작할 수 있다", async ({ page, qara }) => {
  await openReadyTrd(page, qara);
  await techField(page).fill("가".repeat(201));

  await analyzeButton(page).click();

  await expect(techField(page)).toHaveAccessibleDescription(/200자/);
  await expect(techField(page)).toBeFocused();
  await techField(page).fill("가".repeat(200));
  await analyze(page, qara, threeOptions([written("가".repeat(200))]));
});

test("보기에 없는 값을 보내면 답을 다시 고르라고 보인다", async ({ page, qara }) => {
  await openReadyTrd(page, qara);
  const target = page.getByLabel("무엇을 만드나요?");
  await target.evaluate((select) => select.append(new Option("없는 보기", "desktop")));
  await target.selectOption("없는 보기");

  await analyzeButton(page).click();

  await expectAlert(page, "보기에 없는 답이 있어 분석하지 못했어요", "답을 다시 고른 뒤");
  expect(await savedAnswers(page)).toEqual([]);
});

test("AI 호출이 실패하면 그 종류의 할 일이 보이고, 적은 답이 남아 다시 시작할 수 있다", async ({ page, qara }) => {
  await openReadyTrd(page, qara);
  await page.getByLabel("무엇을 만드나요?").selectOption("웹");
  await techField(page).fill("Gleam");

  for (const { kind, title, opensSettings } of failureNotices("AI 의 답이 끝까지 오지 않았어요")) {
    await setScript(qara.server, { chunks: [answerOf(threeOptions())], failure: { kind } });
    await analyzeButton(page).click();
    await expectAlert(page, title, "다시");
    await expect(page.getByRole("link", { name: "AI 설정 열기" })).toHaveCount(opensSettings ? 1 : 0);
  }

  expect(await savedAnswers(page)).toEqual([]);
  await expect(page.getByLabel("무엇을 만드나요?")).toHaveValue("web");
  await expect(techField(page)).toHaveValue("Gleam");
  await analyze(page, qara, threeOptions([written("Gleam")]));
});

test("PRD 가 바뀌면 다시 분석하라고 보이고, 실패해도 이전 분석이 그대로 보인다", async ({ page, qara }) => {
  await openReadyTrd(page, qara);
  await techField(page).fill("Gleam");
  await analyze(page, qara, threeOptions([written("Gleam")]));

  await changePrd(page, qara);

  await expectAlert(page, "PRD가 바뀌었어요", "다시 분석해 주세요.");
  await expect(techField(page)).toHaveValue("Gleam");
  await expect(cards(page)).toHaveCount(3);
  // 사용자가 적은 기술이 빠진 답은 두 번 다 점검에 걸린다.
  const uneven = [...threeOptions().slice(0, 1), ...threeOptions([written("Gleam")]).slice(1)];
  await setScript(qara.server, { chunks: [answerOf(uneven)] });
  await analyzeButton(page).click();
  await expectAlert(page, "AI 의 답으로 안을 만들 수 없어요", "PRD 분석 시작을 다시 눌러 주세요.");
  await expect(cards(page)).toHaveCount(3);

  await setScript(qara.server, { chunks: [answerOf(threeOptions([written("Gleam")]))] });
  await analyzeButton(page).click();
  await expect(analyzeButton(page)).toHaveCount(0);
  await expect(page.getByText("PRD가 바뀌었어요")).toHaveCount(0);
  await expect(cards(page)).toHaveCount(3);
});
