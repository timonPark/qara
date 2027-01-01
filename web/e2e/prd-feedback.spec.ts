import { expect } from "@playwright/test";
import { aiCalls, setScript } from "./ai-steps";
import { draft, expectLines, lines, say, sendButton } from "./conversation-steps";
import { test } from "./fixtures";
import { confirmPrdButton, openWrittenPrd, prd, prdAbout, prdVersion, unfoldingButton } from "./prd-steps";
import { expectWriting, giveFeedback, retryButton } from "./prototype-steps";

test("PRD 가 있을 때 보낸 말은 피드백이 되어, 다시 쓴 PRD 전체가 보이고 검토해 달라는 말이 남는다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  const before = await lines(page).allTextContents();

  await giveFeedback(page, qara, "총무가 쓰게 해 주세요", prdAbout("총무가 쓰는 웹앱을 만든다."));

  await expect(prd(page)).toContainText("총무가 쓰는 웹앱을 만든다.");
  await expect(prd(page).getByRole("heading")).toHaveCount(9);
  await expectLines(page, [
    ...before,
    "나총무가 쓰게 해 주세요",
    "AI버전 2 가 생겼습니다. PRD 를 출력했으니 검토해 주세요. 고칠 점은 대화창에 적어 주시고, 없으면 확정해 주세요.",
  ]);
});

test("PRD 가 생기면 입력창이 고칠 점을 적으라고 안내한다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);

  await expect(draft(page)).toHaveAttribute("placeholder", "고칠 점을 말해 주세요");
  await expect(draft(page)).toHaveAccessibleDescription(/^보낸 말을 최신 버전에 반영해 PRD 전체를 다시 씁니다\./);
});

test("다시 쓰는 동안 진행이 보이고, 말을 보내거나 확정할 수 없다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await setScript(qara.server, { chunks: ["가".repeat(1234)], hold: true });

  await say(page, "줄여 주세요");

  const status = page.getByRole("status").filter({ hasText: "피드백을 반영해 PRD 전체를 다시 쓰는 중입니다." });
  await expect(status).toContainText("이 화면을 벗어나면 멈춥니다.");
  await expect(page.getByText("지금까지 1,234자를 받았습니다.")).toBeVisible();
  await expect(page.getByText("PRD 를 쓰는 동안에는 말을 보낼 수 없습니다.")).toBeVisible();
  await expect(page.getByRole("button", { name: "기다리는 중" })).toBeDisabled();
  await expect(confirmPrdButton(page)).toBeDisabled();
  await expect(confirmPrdButton(page)).toHaveAccessibleDescription("PRD 를 다 쓴 뒤에 확정할 수 있습니다.");
  await expect(prd(page)).toBeVisible();
});

test("도중에 새로 고치면 피드백만 남고, 그 피드백으로 다시 쓸 수 있다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  const shorter = prdAbout("짧은 웹앱을 만든다.");
  await setScript(qara.server, { chunks: [shorter], hold: true });
  await say(page, "줄여 주세요");
  await expectWriting(page);

  await page.reload();

  await expect.poll(async () => (await aiCalls(qara.server)).at(-1)?.stopped).toBe(true);
  await expect(lines(page).last()).toHaveText("나줄여 주세요");
  await setScript(qara.server, { chunks: [shorter] });
  await retryButton(page).click();
  await expect(prd(page)).toContainText("짧은 웹앱을 만든다.");
  await expect(lines(page).filter({ hasText: "줄여 주세요" })).toHaveCount(1);
  await expect(retryButton(page)).toHaveCount(0);
});

test("확정한 뒤 피드백으로 새 버전이 생기면 확정이 풀려 다시 확정할 수 있다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await confirmPrdButton(page).click();
  await expect(prd(page)).toContainText("✓ 확정");
  await unfoldingButton(page, "대화로 돌아가기").click();

  await giveFeedback(page, qara, "줄여 주세요", prdAbout("짧은 웹앱을 만든다."));

  await expect(prd(page)).toContainText("짧은 웹앱을 만든다.");
  await expect(prd(page)).toContainText("○ 검토 중");
  await expect(confirmPrdButton(page)).toBeEnabled();
});

test("서버를 껐다 켜도 PRD 의 버전과 피드백이 그대로 보인다", async ({ page, qara, restartServer }) => {
  await openWrittenPrd(page, qara);
  await giveFeedback(page, qara, "줄여 주세요", prdAbout("짧은 웹앱을 만든다."));
  await expect(prdVersion(page, 2)).toBeChecked();

  await restartServer();
  await page.reload();

  await expect(prd(page)).toContainText("짧은 웹앱을 만든다.");
  await expect(prdVersion(page, 2)).toHaveAccessibleName(/피드백 반영: 줄여 주세요/);
  await expect(lines(page).filter({ hasText: "줄여 주세요" })).toHaveCount(1);
  await expect(sendButton(page)).toBeEnabled();
});
