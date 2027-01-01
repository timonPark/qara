import { expect } from "@playwright/test";
import { agreements, agreeTo, proposal } from "./agreement-steps";
import { aiCalls, setScript } from "./ai-steps";
import { draft, expectCalls, expectLines, lines, say, sendButton } from "./conversation-steps";
import { test } from "./fixtures";
import {
  documentOf,
  expectWriting,
  giveFeedback,
  makeButton,
  openMadePrototype,
  openReadyPrototype,
  retryButton,
  versions,
} from "./prototype-steps";
import { rewrite } from "./recheck-steps";

test("버전이 있을 때 보낸 말은 피드백이 되어, 그 말이 적힌 새 버전이 맨 위에 생긴다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  const before = await lines(page).allTextContents();

  await giveFeedback(page, qara, "달력을 키워 주세요", documentOf("큰 달력"));

  await expect(versions(page)).toHaveText([
    /^버전 2피드백 반영: 달력을 키워 주세요/,
    /^버전 1문제정의에서 합의한 것으로 만듦/,
  ]);
  await expectLines(page, [
    ...before,
    "나달력을 키워 주세요",
    "AI버전 2 가 생겼습니다. 열어 보고, 고칠 점이 있으면 말해 주세요.",
  ]);
});

test("버전이 생기면 입력창이 고칠 점을 적으라고 안내하고, 빈 글은 보내지지 않는다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await expect(draft(page)).not.toHaveAccessibleDescription(/새 버전을 만듭니다/);

  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await makeButton(page).click();

  await expect(draft(page)).toHaveAccessibleDescription(/^보낸 말을 반영해 새 버전을 만듭니다\./);
  await expect(draft(page)).toHaveAttribute("placeholder", "고칠 점을 말해 주세요");
  const sent: string[] = [];
  page.on("request", (request) => sent.push(request.method()));
  await say(page, "  \n ");
  await expectCalls(qara.server, 3);
  expect(sent).not.toContain("POST");
  await expect(versions(page)).toHaveCount(1);
});

test("피드백을 반영하는 동안 진행이 보이고, 다시 보낼 수 없다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await setScript(qara.server, { chunks: ["가".repeat(1234)], hold: true });

  await say(page, "키워 주세요");

  const status = page.getByRole("status").filter({ hasText: "피드백을 반영해 새 버전을 만드는 중입니다." });
  await expect(status).toContainText("이 화면을 벗어나면 멈춥니다.");
  await expect(page.getByText("지금까지 1,234자를 받았습니다.")).toBeVisible();
  await expect(page.getByText("AI 의 답을 기다리는 중입니다.")).toHaveCount(0);
  await expect(retryButton(page)).toHaveCount(0);
  await expect(page.getByRole("button", { name: "기다리는 중" })).toBeDisabled();
  await draft(page).fill("또 보낼 말");
  await draft(page).press("Enter");
  await expect(draft(page)).toHaveValue("또 보낼 말");
  await expectCalls(qara.server, 4);
});

test("도중에 새로 고치면 피드백만 남고, 그 피드백으로 다시 만들 수 있다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await setScript(qara.server, { chunks: [documentOf("큰 달력")], hold: true });
  await say(page, "키워 주세요");
  await expectWriting(page);

  await page.reload();

  await expect.poll(async () => (await aiCalls(qara.server)).at(-1)?.stopped).toBe(true);
  await expect(lines(page).last()).toHaveText("나키워 주세요");
  await expect(versions(page)).toHaveCount(1);
  await expect(page.getByRole("button", { name: "답 다시 받기" })).toHaveCount(0);
  await setScript(qara.server, { chunks: [documentOf("큰 달력")] });
  await retryButton(page).click();
  await expect(versions(page)).toHaveCount(2);
  await expect(lines(page).filter({ hasText: "키워 주세요" })).toHaveCount(1);
  await expect(retryButton(page)).toHaveCount(0);
});

test("버전이 생긴 뒤에도 합의를 고칠 수 있고, 남아 있는 제안도 누를 수 있다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: ["그렇군요.", "\n[제안] 달력 화면"] });
  await say(page, "달력이요");
  await expect(proposal(page, "달력 화면")).toBeVisible();
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await makeButton(page).click();
  await expect(versions(page)).toHaveCount(1);

  await agreeTo(page, "달력 화면");
  await rewrite(page, "달력 화면", "표 화면");

  await expect(agreements(page)).toHaveCount(1);
  await expect(versions(page)).toHaveCount(1);
});

test("서버를 껐다 켜도 버전과 피드백이 그대로다", async ({ page, qara, restartServer }) => {
  await openMadePrototype(page, qara, "달력");
  await giveFeedback(page, qara, "키워 주세요", documentOf("큰 달력"));
  await expect(versions(page)).toHaveCount(2);

  await restartServer();
  await page.reload();

  await expect(versions(page)).toHaveText([/^버전 2피드백 반영: 키워 주세요/, /^버전 1/]);
  await expect(sendButton(page)).toBeEnabled();
});
