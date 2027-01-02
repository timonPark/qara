import { expect, type Locator, type Page } from "@playwright/test";
import { setScript } from "./ai-steps";
import type { Qara } from "./fixtures";
import { stageLinks } from "./instance-steps";
import { countCalls } from "./making-steps";
import {
  confirmPrdButton,
  downloadPrdButton,
  openConfirmedPrd,
  prdAbout,
  prdVersion,
  unfoldingButton,
} from "./prd-steps";
import { giveFeedback } from "./prototype-steps";
import { openStage } from "./recheck-steps";

/** 구성에 든 기술 하나. */
type Technology = {
  readonly candidate: string | null;
  readonly name: string;
  readonly from_user: boolean;
};

/** AI 가 보내는 안 하나. */
export type Option = {
  readonly name: string;
  readonly composition: {
    readonly screen: Technology | null;
    readonly mobile: readonly Technology[];
    readonly server: readonly Technology[];
    readonly base_storage: Technology;
    readonly extra_storages: readonly (Technology & { readonly reason: string })[];
    readonly others: readonly Technology[];
  };
};

/** 후보인 기술. */
function known(name: string): Technology {
  return { candidate: name, name, from_user: false };
}

/** 후보에 없는, 사용자가 적은 기술. */
export function written(name: string): Technology {
  return { candidate: null, name, from_user: true };
}

/** 구성이 서로 다른 안 3종. `others` 는 세 안 모두에 더할, 사용자가 적은 기술이다. */
export function threeOptions(others: readonly Technology[] = []): readonly Option[] {
  const redis = { ...known("Redis"), reason: "목록을 빨리 보여 줍니다" };
  const rest = { screen: known("Next.js"), mobile: [], server: [], extra_storages: [], others };
  const light = { ...rest, base_storage: known("SQLite") };
  const strong = {
    ...rest,
    server: [known("Java / Spring Boot")],
    base_storage: known("PostgreSQL"),
    extra_storages: [redis],
  };
  const fast = { ...rest, server: [known("Go / Gin")], base_storage: known("MySQL") };
  return [
    { name: "가벼운 안", composition: light },
    { name: "튼튼한 안", composition: strong },
    { name: "빠른 안", composition: fast },
  ];
}

/** 이 안들을 담은 AI 의 답. */
export function answerOf(options: readonly Option[]): string {
  return JSON.stringify({ options });
}

/** 분석을 시작하는 버튼. */
export function analyzeButton(page: Page): Locator {
  return page.getByRole("button", { name: "PRD 분석 시작" });
}

/** 꼭 써야 하거나 익숙한 기술을 적는 입력창. */
export function techField(page: Page): Locator {
  return page.getByLabel("꼭 써야 하거나 익숙한 기술");
}

/** 추천 카드들. */
export function cards(page: Page): Locator {
  return page.getByRole("group", { name: "추천하는 TRD 3종" }).locator("label");
}

/** PRD 를 확정한 새 인스턴스의, 아직 분석하지 않은 TRD 단계를 연다. */
export async function openReadyTrd(page: Page, qara: Qara): Promise<void> {
  await openConfirmedPrd(page, qara);
  await openStage(page, 4, "TRD");
  await expect(analyzeButton(page)).toBeEnabled();
}

/** AI 가 이 안들을 답하게 하고 분석을 시작해, 카드 세 장이 보일 때까지 기다린다. */
export async function analyze(page: Page, qara: Qara, options = threeOptions()): Promise<void> {
  await setScript(qara.server, { chunks: [answerOf(options)] });
  await analyzeButton(page).click();
  await expect(cards(page)).toHaveCount(3);
}

/** 분석이 도는 중인 데까지 간다. AI 의 답은 풀어 줄 때까지 오지 않는다. */
export async function holdAnalysis(page: Page, qara: Qara, options = threeOptions()): Promise<void> {
  await setScript(qara.server, { chunks: [answerOf(options)], hold: true });
  const calls = await countCalls(qara);
  await analyzeButton(page).click();
  await expectAnalyzing(page);
  // 누르자마자 분석하는 중으로 보인다. 서버가 AI 를 부르기 전에 멈추거나 풀어 주지 않게 기다린다.
  await expect.poll(() => countCalls(qara)).toBe(calls + 1);
}

/** 분석하는 중이라는 것이 글로 보이고, 버튼은 누를 수 없다. */
export async function expectAnalyzing(page: Page): Promise<void> {
  await expect(page.getByRole("status").filter({ hasText: "PRD 를 분석하는 중입니다." })).toBeVisible();
  await expect(analyzeButton(page)).toBeDisabled();
}

/** TRD 단계에서 PRD 단계로 가, 피드백으로 새 버전을 만들어 확정하고 돌아온다. */
export async function changePrd(page: Page, qara: Qara): Promise<void> {
  await stageLinks(page).nth(3).click();
  await unfoldingButton(page, "대화로 돌아가기").click();
  await giveFeedback(page, qara, "줄여 주세요", prdAbout("짧은 웹앱을 만든다."));
  await expect(prdVersion(page, 2)).toBeChecked();
  await confirmPrdButton(page).click();
  await expect(downloadPrdButton(page)).toBeVisible();
  await openStage(page, 4, "TRD");
}
