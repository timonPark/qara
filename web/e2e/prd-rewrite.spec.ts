import { expect, type Page } from "@playwright/test";
import { setScript } from "./ai-steps";
import { expectLines, lines } from "./conversation-steps";
import { type Qara, test } from "./fixtures";
import {
  CONCLUSION,
  confirmPrdButton,
  openWrittenPrd,
  prd,
  prdAbout,
  prdOf,
  prdVersion,
  rewriteButton,
} from "./prd-steps";
import { documentOf, giveFeedback, versions } from "./prototype-steps";
import { openStage, rewrite } from "./recheck-steps";
import { expectAlert } from "./signup-steps";
import { markRecheck } from "./test-db";

/** 프로토타입이 바뀌었다는 안내. */
const CHANGED = "프로토타입 단계의 버전이 바뀌었어요";

/** 앞 단계는 모두 확정돼 있고, 다시 확인이 표시된 PRD 단계를 연다. 확정하지 않은 PRD 다. */
async function openMarkedPrd(page: Page, qara: Qara): Promise<void> {
  await openWrittenPrd(page, qara);
  await markRecheck(page, "prd", "prototype:version");
  await expect(page.getByText(CHANGED)).toBeVisible();
  await expect(prd(page)).toBeVisible();
}

test("다시 확인이 표시되면 다시 쓰는 버튼이 보이고, 쓰면 새 버전이 생기며 표시와 버튼이 사라진다", async ({ page, qara }) => {
  await openMarkedPrd(page, qara);
  const before = await lines(page).allTextContents();
  await setScript(qara.server, { chunks: [prdAbout("총무가 쓰는 웹앱을 만든다.")] });

  await rewriteButton(page).click();

  await expect(prd(page)).toContainText("총무가 쓰는 웹앱을 만든다.");
  await expect(prdVersion(page, 2)).toHaveAccessibleName(/바뀐 앞 단계 내용으로 다시 씀/);
  await expect(prdVersion(page, 1)).toHaveAccessibleName(/프로토타입까지 정한 내용으로 씀/);
  await expect(rewriteButton(page)).toHaveCount(0);
  await expect(page.getByText(CHANGED)).toHaveCount(0);
  await expect(prd(page)).toContainText("○ 검토 중");
  await expectLines(page, [
    ...before,
    "AI버전 2 가 생겼습니다. PRD 를 출력했으니 검토해 주세요. 고칠 점은 대화창에 적어 주시고, 없으면 확정해 주세요.",
  ]);
});

test("확정한 PRD 를 다시 쓰면 확정이 풀리고, 표시가 없는 동안에는 다시 쓰는 버튼이 없다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await confirmPrdButton(page).click();
  await expect(prd(page)).toContainText("✓ 확정");
  await expect(rewriteButton(page)).toHaveCount(0);
  await openStage(page, 2, "프로토타입");
  await giveFeedback(page, qara, "키워 주세요", documentOf("큰 달력"));
  await expect(versions(page)).toHaveCount(2);
  await openStage(page, 3, "PRD");
  await expect(page.getByText(CHANGED)).toBeVisible();
  await setScript(qara.server, { chunks: [prdAbout("큰 달력을 쓰는 웹앱을 만든다.")] });

  await rewriteButton(page).focus();
  await page.keyboard.press("Enter");

  await expect(prd(page)).toContainText("큰 달력을 쓰는 웹앱을 만든다.");
  await expect(prd(page)).toContainText("○ 검토 중");
  await expect(rewriteButton(page)).toHaveCount(0);
  await expect(confirmPrdButton(page)).toBeEnabled();
  // 누른 버튼이 사라지므로 초점은 새 PRD 가 받는다.
  await expect(prd(page)).toBeFocused();
});

test("앞 단계를 다시 확정해야 하면 다시 쓰는 버튼이 꺼지고 까닭이 보인다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await openStage(page, 1, "문제정의");
  await rewrite(page, "하나", "고친 것");

  await openStage(page, 3, "PRD");

  await expect(rewriteButton(page)).toBeDisabled();
  await expect(rewriteButton(page)).toHaveAccessibleDescription("먼저 프로토타입 단계를 확정해 주세요.");
});

test("다시 쓰지 못하면 까닭이 보이고 PRD 와 다시 확인이 그대로이며, 다시 눌러 쓸 수 있다", async ({ page, qara }) => {
  await openMarkedPrd(page, qara);
  const retry = "바뀐 내용으로 다시 쓰기를 다시 눌러 주세요.";
  await setScript(qara.server, { chunks: ["# 독서 모임 PRD"] });
  await rewriteButton(page).click();
  await expectAlert(page, "AI 의 답을 PRD 로 쓸 수 없어요", retry);
  await setScript(qara.server, { chunks: [prdOf()] });
  await rewriteButton(page).click();
  await expectAlert(page, "바뀐 것이 없어 새 버전을 만들지 않았어요", "그대로 두어도 되면 확정해 주세요.");
  await setScript(qara.server, { chunks: [prdOf()], failure: { kind: "rate_limited" } });
  await rewriteButton(page).click();
  await expectAlert(page, "AI 의 사용 한도에 걸렸어요", "다시");

  await expect(prd(page)).toContainText(CONCLUSION);
  await expect(page.getByRole("radio")).toHaveCount(0);
  await expect(page.getByText(CHANGED)).toBeVisible();
  await setScript(qara.server, { chunks: [prdAbout("총무가 쓰는 웹앱을 만든다.")] });
  await rewriteButton(page).click();
  await expect(prd(page)).toContainText("총무가 쓰는 웹앱을 만든다.");
  await expect(page.getByRole("main").getByRole("alert")).toHaveCount(0);
});

test("서버를 껐다 켜도 다시 쓴 버전이 보이고, 지워진 다시 확인은 지워진 그대로다", async ({ page, qara, restartServer }) => {
  await openMarkedPrd(page, qara);
  await setScript(qara.server, { chunks: [prdAbout("총무가 쓰는 웹앱을 만든다.")] });
  await rewriteButton(page).click();
  await expect(rewriteButton(page)).toHaveCount(0);

  await restartServer();
  await page.reload();

  await expect(prd(page)).toContainText("총무가 쓰는 웹앱을 만든다.");
  await expect(prdVersion(page, 2)).toHaveAccessibleName(/바뀐 앞 단계 내용으로 다시 씀/);
  await expect(page.getByText(CHANGED)).toHaveCount(0);
  await expect(rewriteButton(page)).toHaveCount(0);
});
