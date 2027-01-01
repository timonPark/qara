import { expect, type Page } from "@playwright/test";
import { STAGE_NAMES, type StageKind } from "../app/stages";
import { agreements, agreeTo, buttonOf, openWithProposals } from "./agreement-steps";
import { say } from "./conversation-steps";
import type { Qara } from "./fixtures";
import { stageLinks } from "./instance-steps";
import { heading } from "./signup-steps";

/** 연 단계를 확정하고, 다음 단계가 열릴 때까지 기다린다. */
export async function confirm(page: Page, stage: string, next: string): Promise<void> {
  await page.getByRole("button", { name: `${stage} 확정하기` }).click();
  await expect(heading(page, `${next} 대화`)).toBeVisible();
}

/** 연 단계를 화면 밖에서 확정하고 다음 단계를 주소로 연다. 넘어온 것이 아니라 다음 단계의 첫 버전이 저절로 만들어지지 않는다. */
export async function confirmAside(page: Page, stage: StageKind, next: StageKind): Promise<void> {
  const { origin, pathname } = new URL(page.url());
  const instance = pathname.split("/").slice(0, 3).join("/");
  const confirmed = await page.request.post(`${origin}/api${instance}/stages/${stage}/confirm`, { data: {} });
  expect(confirmed.ok()).toBe(true);
  await page.goto(`${origin}${instance}/${next}`);
  await expect(heading(page, `${STAGE_NAMES[next]} 대화`)).toBeVisible();
}

/** 단계 막대에서 이 순서의 단계를 연다. */
export async function openStage(page: Page, index: number, name: string): Promise<void> {
  await stageLinks(page).nth(index).click();
  await expect(heading(page, `${name} 대화`)).toBeVisible();
}

/** 이 합의의 문장을 고친다. */
export async function rewrite(page: Page, from: string, to: string): Promise<void> {
  await buttonOf(agreements(page), from, "고치기").click();
  await page.getByRole("textbox", { name: "합의 문장" }).fill(to);
  await page.getByRole("button", { name: "저장", exact: true }).click();
  await expect(agreements(page).filter({ hasText: to })).toBeVisible();
}

/** 문제인식을 확정하고, 확정하지 않은 문제정의에 합의를 하나 남긴 데까지 간다. 문제정의가 열려 있다. */
export async function agreeInDefinition(page: Page, qara: Qara): Promise<void> {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await confirm(page, "문제인식", "문제정의");
  await say(page, "모임장이요");
  await agreeTo(page, "하나");
}
