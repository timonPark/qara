import { expect } from "@playwright/test";
import { agreements, agreeTo, buttonOf, discarded, expectSentences } from "./agreement-steps";
import { setScript } from "./ai-steps";
import { expectCalls, expectLines, expectStarted, say } from "./conversation-steps";
import { test } from "./fixtures";
import { openNewInstance } from "./instance-steps";
import { openPrototype } from "./prototype-steps";
import { openStage, rewrite } from "./recheck-steps";
import { expectAlert } from "./signup-steps";

/** 빈 프로토타입 단계에 AI 의 말 모양으로 보이는 첫 말. */
const OPENING =
  "AI프로토타입에 무엇을 담을지 함께 정리해 봅시다. 꼭 있어야 하는 화면이나 그 화면에서 하고 싶은 일을 떠오르는 대로 적어 주세요.";

test("프로토타입 단계를 열면 정해 둔 첫 말과 합의 목록이 보이고, AI 를 부르지 않는다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await expectStarted(page);

  await openStage(page, 2, "프로토타입");

  await expectLines(page, [OPENING]);
  await expect(page.getByText("아직 합의한 것이 없습니다.")).toBeVisible();
  await expect(page.getByText("아직 쓸 수 없는 단계입니다.")).toHaveCount(0);
  await expect(page.getByRole("button", { name: /확정하기/ })).toHaveCount(0);
  await expectCalls(qara.server, 1);
});

test("첫 말을 보내면 첫 말, 내 말, 답이 차례로 남고, 합의를 고치고 버리고 되살릴 수 있다", async ({ page, qara }) => {
  await openPrototype(page, qara, "달력 화면", "채팅 화면");
  await say(page, "달력이요");
  await expectLines(page, [OPENING, "나달력이요", "AI그렇군요.○달력 화면○채팅 화면"]);

  await agreeTo(page, "달력 화면", "채팅 화면");
  await rewrite(page, "달력 화면", "날짜를 고르는 달력 화면");
  await buttonOf(agreements(page), "채팅 화면", "버리기").click();
  await expectSentences(agreements(page), ["✓날짜를 고르는 달력 화면"]);
  await expectSentences(discarded(page), ["채팅 화면"]);

  await buttonOf(discarded(page), "채팅 화면", "되살리기").click();
  await expectSentences(agreements(page), ["✓날짜를 고르는 달력 화면", "✓채팅 화면"]);
});

test("서버를 껐다 켜도 프로토타입 단계의 대화와 합의가 그대로다", async ({ page, qara, restartServer }) => {
  await openPrototype(page, qara, "달력 화면", "채팅 화면");
  await say(page, "달력이요");
  await agreeTo(page, "달력 화면", "채팅 화면");
  await buttonOf(agreements(page), "채팅 화면", "버리기").click();
  await expect(discarded(page)).toHaveCount(1);

  await restartServer();
  await page.reload();

  await expectLines(page, [OPENING, "나달력이요", "AI그렇군요.✓달력 화면○채팅 화면"]);
  await expectSentences(agreements(page), ["✓달력 화면"]);
  await expectSentences(discarded(page), ["채팅 화면"]);
});

test("답을 받지 못하면 내 말만 남고 할 일이 보이며, 다시 받으면 답이 온다", async ({ page, qara }) => {
  await openPrototype(page, qara);
  await setScript(qara.server, { chunks: ["받다 만"], failure: { kind: "rate_limited" } });
  await say(page, "달력이요");
  await expectAlert(page, "AI 의 사용 한도에 걸렸어요");
  await expectLines(page, [OPENING, "나달력이요"]);
  await setScript(qara.server, { chunks: ["네"] });

  await page.getByRole("button", { name: "답 다시 받기" }).click();

  await expectLines(page, [OPENING, "나달력이요", "AI네"]);
});
