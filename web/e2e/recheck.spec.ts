import { expect, type Page } from "@playwright/test";
import { agreements, agreeTo, buttonOf, openWithProposals } from "./agreement-steps";
import { say } from "./conversation-steps";
import { test } from "./fixtures";
import { instanceLinks, stageLinks } from "./instance-steps";
import { heading } from "./signup-steps";

/** 연 단계를 확정하고, 다음 단계가 열릴 때까지 기다린다. */
async function confirm(page: Page, stage: string, next: string): Promise<void> {
  await page.getByRole("button", { name: `${stage} 확정하기` }).click();
  await expect(heading(page, `${next} 대화`)).toBeVisible();
}

/** 단계 막대에서 이 순서의 단계를 연다. */
async function openStage(page: Page, index: number, name: string): Promise<void> {
  await stageLinks(page).nth(index).click();
  await expect(heading(page, `${name} 대화`)).toBeVisible();
}

/** 이 합의의 문장을 고친다. */
async function rewrite(page: Page, from: string, to: string): Promise<void> {
  await buttonOf(agreements(page), from, "고치기").click();
  await page.getByRole("textbox", { name: "합의 문장" }).fill(to);
  await page.getByRole("button", { name: "저장", exact: true }).click();
  await expect(agreements(page).filter({ hasText: to })).toBeVisible();
}

test("확정한 단계의 합의를 고치면 뒤 단계가 단계 막대와 목록에 다시 확인으로 보인다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await confirm(page, "문제인식", "문제정의");
  await say(page, "모임장이요");
  await agreeTo(page, "하나");
  await confirm(page, "문제정의", "프로토타입");
  await openStage(page, 0, "문제인식");

  await rewrite(page, "하나", "고친 것");

  const states = [/문제인식확정/, /문제정의다시 확인/, /대기/, /대기/, /대기/, /대기/];
  await expect(stageLinks(page)).toHaveText(states);
  await page.getByRole("link", { name: "목록으로" }).click();
  await expect(instanceLinks(page)).toHaveText(/문제정의 · 다시 확인/);
});

test("확정한 단계의 마지막 합의를 버리면 그 단계가 진행 중으로 돌아가고, 확정하는 버튼이 다시 보인다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await confirm(page, "문제인식", "문제정의");
  await openStage(page, 0, "문제인식");

  await buttonOf(agreements(page), "하나", "버리기").click();

  await expect(stageLinks(page).first()).toHaveText(/문제인식진행 중/);
  await expect(stageLinks(page).nth(1)).toHaveText(/문제정의대기/);
  await expect(page.getByRole("button", { name: "문제인식 확정하기" })).toBeDisabled();
});

test("확정한 단계에는 내용을 바꾸면 어떻게 되는지도 보인다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await confirm(page, "문제인식", "문제정의");

  await openStage(page, 0, "문제인식");

  await expect(page.getByText("바꾸면 이미 해 둔 뒤 단계에 다시 확인이 표시됩니다.")).toBeVisible();
});

test("확정하지 않은 뒤 단계에도 합의가 있으면 다시 확인이 보인다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await confirm(page, "문제인식", "문제정의");
  await say(page, "모임장이요");
  await agreeTo(page, "하나");
  await openStage(page, 0, "문제인식");

  await rewrite(page, "하나", "고친 것");

  await expect(stageLinks(page).nth(1)).toHaveText(/문제정의다시 확인/);
});

test("서버를 껐다 켜도 단계 막대와 목록에 다시 확인이 그대로 보인다", async ({ page, qara, startServer }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await confirm(page, "문제인식", "문제정의");
  await say(page, "모임장이요");
  await agreeTo(page, "하나");
  await openStage(page, 0, "문제인식");
  await rewrite(page, "하나", "고친 것");
  await expect(stageLinks(page).nth(1)).toHaveText(/문제정의다시 확인/);
  await page.getByRole("link", { name: "목록으로" }).click();
  await expect(instanceLinks(page)).toHaveText(/문제정의 · 다시 확인/);

  await qara.server.stop();
  await startServer(undefined, qara.server.port);
  await page.reload();

  await expect(instanceLinks(page)).toHaveText(/문제정의 · 다시 확인/);
  await instanceLinks(page).click();
  await expect(stageLinks(page).nth(1)).toHaveText(/문제정의다시 확인/);
});
