import { expect } from "@playwright/test";
import { agreements, buttonOf, discarded } from "./agreement-steps";
import { setScript } from "./ai-steps";
import { expectLines, lines } from "./conversation-steps";
import { test } from "./fixtures";
import { openReadyPrd } from "./prd-steps";
import { documentOf, openMadePrototype, remakeButton, versions } from "./prototype-steps";
import { openStage, rewrite } from "./recheck-steps";
import { expectAlert } from "./signup-steps";
import { markRecheck } from "./test-db";

/** 문제정의가 바뀌었다는 안내. */
const CHANGED = "문제정의 단계의 합의가 바뀌었어요";

test("다시 만드는 버튼을 누르면, 앞 단계 내용으로 다시 만들었다고 적힌 새 버전이 생기고 AI 의 말만 는다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  const before = await lines(page).allTextContents();
  await setScript(qara.server, { chunks: [documentOf("표")] });

  await expect(page.getByText("이미 반영한 피드백도 함께 담습니다.")).toBeVisible();

  await remakeButton(page).click();

  await expect(versions(page)).toHaveText([
    /^버전 2앞 단계 내용으로 다시 만듦/,
    /^버전 1문제정의에서 합의한 것으로 만듦/,
  ]);
  await expectLines(page, [
    ...before,
    "AI버전 2 가 생겼습니다. 열어 보고, 고칠 점이 있으면 말해 주세요.",
  ]);
});

test("다시 확인이 표시된 확정한 단계에서 다시 만들면, 표시가 바로 사라지고 확정은 그대로다", async ({ page, qara }) => {
  await openReadyPrd(page, qara);
  await openStage(page, 1, "문제정의");
  await rewrite(page, "하나", "고친 것");
  await openStage(page, 2, "프로토타입");
  await expect(page.getByText(CHANGED)).toBeVisible();
  await expect(page.getByText("✓ 확정한 단계입니다.")).toHaveCount(0);
  await setScript(qara.server, { chunks: [documentOf("표")] });

  await remakeButton(page).click();

  await expect(versions(page)).toHaveCount(2);
  await expect(page.getByText(CHANGED)).toHaveCount(0);
  await expect(page.getByText("✓ 확정한 단계입니다.")).toBeVisible();
});

test("문제정의에 합의가 없으면 다시 만드는 버튼이 꺼지고 까닭이 보인다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await openStage(page, 1, "문제정의");
  await buttonOf(agreements(page), "하나", "버리기").click();
  await expect(discarded(page)).toHaveCount(1);

  await openStage(page, 2, "프로토타입");

  await expect(versions(page)).toHaveCount(1);
  await expect(remakeButton(page)).toBeDisabled();
  const why = "문제정의 단계에 합의를 하나 이상 남기면 다시 만들 수 있습니다.";
  await expect(remakeButton(page)).toHaveAccessibleDescription(why);
  await expect(page.getByText(why)).toBeVisible();
});

test("다시 만들지 못하면 버튼 곁에 까닭이 보이고 다시 확인이 남으며, 다시 눌러 만들 수 있다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await markRecheck(page, "prototype", "definition:agreement");
  await setScript(qara.server, { chunks: ["잘린 답"] });
  await remakeButton(page).click();
  await expectAlert(page, "프로토타입이 끝까지 오지 않았어요", "문제정의로 다시 만들기를 다시 눌러 주세요.");
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await remakeButton(page).click();
  await expectAlert(page, "바뀐 것이 없어 새 버전을 만들지 않았어요", "그대로 두어도 되면 확정해 주세요.");
  await setScript(qara.server, { chunks: [documentOf("표")], failure: { kind: "rate_limited" } });
  await remakeButton(page).click();
  await expectAlert(page, "AI 의 사용 한도에 걸렸어요", "다시");

  await expect(versions(page)).toHaveCount(1);
  await expect(page.getByText(CHANGED)).toBeVisible();
  await setScript(qara.server, { chunks: [documentOf("표")] });
  await remakeButton(page).click();
  await expect(versions(page)).toHaveCount(2);
  await expect(page.getByText("AI 의 사용 한도에 걸렸어요")).toHaveCount(0);
  await expect(page.getByText(CHANGED)).toHaveCount(0);
});

test("다시 만드는 동안 진행이 보이고, 다시 누르거나 말을 보내거나 확정할 수 없다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await setScript(qara.server, { chunks: ["가".repeat(1234)], hold: true });

  await remakeButton(page).click();

  const status = page.getByRole("status").filter({ hasText: "지금의 합의로 프로토타입을 다시 만드는 중입니다." });
  await expect(status).toContainText("다른 화면을 봐도 계속 만듭니다.");
  await expect(page.getByText("지금까지 1,234자를 받았습니다.")).toHaveCount(1);
  await expect(page.getByText("피드백을 반영해 새 버전을 만드는 중입니다.")).toHaveCount(0);
  await expect(remakeButton(page)).toBeDisabled();
  await expect(page.getByText("프로토타입을 만드는 동안에는 말을 보낼 수 없습니다.")).toBeVisible();
  const confirmButton = page.getByRole("button", { name: "프로토타입 확정하기" });
  await expect(confirmButton).toBeDisabled();
});
