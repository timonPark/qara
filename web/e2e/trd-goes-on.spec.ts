import { expect } from "@playwright/test";
import { release } from "./ai-steps";
import { test } from "./fixtures";
import { countCalls, isLastCallStopped, stopButton } from "./making-steps";
import { openStage } from "./recheck-steps";
import { savedAnswers } from "./test-db";
import { analyze, analyzeButton, cards, expectAnalyzing, holdAnalysis, openReadyTrd, techField } from "./trd-steps";

test("분석하는 동안 새로 고치거나 다른 단계를 보고 와도 이어지고, 끝나면 하나가 저장된다", async ({ page, qara }) => {
  await openReadyTrd(page, qara);
  await holdAnalysis(page, qara);

  await page.reload();
  await expectAnalyzing(page);
  await openStage(page, 1, "문제정의");
  await openStage(page, 4, "TRD");
  await expectAnalyzing(page);

  await release(qara.server);
  await expect(cards(page)).toHaveCount(3);
  expect(await savedAnswers(page)).toHaveLength(1);
});

test("키보드로 멈추면 아무것도 남지 않고, 적은 답과 초점이 남아 다시 시작할 수 있다", async ({ page, qara }) => {
  await openReadyTrd(page, qara);
  await techField(page).fill("아직 모르겠어요");
  await holdAnalysis(page, qara);
  const calls = await countCalls(qara);

  await stopButton(page).press("Enter");

  await expect(stopButton(page)).toHaveCount(0);
  await expect(analyzeButton(page)).toBeFocused();
  await expect(page.getByRole("alert").filter({ hasText: /./ })).toHaveCount(0);
  expect(await isLastCallStopped(qara)).toBe(true);
  expect(await countCalls(qara)).toBe(calls);
  expect(await savedAnswers(page)).toEqual([]);
  await expect(techField(page)).toHaveValue("아직 모르겠어요");
  await analyze(page, qara);
});

test("다른 창에서 이미 분석하는 중이면 그것이 이어서 보인다", async ({ page, qara, context }) => {
  await openReadyTrd(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());
  await expect(analyzeButton(other)).toBeEnabled();
  await holdAnalysis(page, qara);

  // 거절되기 전에 풀어 주면 먼저 시작한 분석이 끝나, 이 창이 새 분석을 시작한다.
  const refused = other.waitForResponse("**/trd/analyses");
  await analyzeButton(other).click();
  expect((await refused).status()).toBe(409);

  await expectAnalyzing(other);
  await release(qara.server);
  for (const window of [page, other]) await expect(cards(window)).toHaveCount(3);
});
