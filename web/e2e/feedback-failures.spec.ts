import { expect } from "@playwright/test";
import { agreements, buttonOf, discarded } from "./agreement-steps";
import { release, setScript } from "./ai-steps";
import { draft, expectAgreementsRead, expectCalls, lines, say } from "./conversation-steps";
import { test } from "./fixtures";
import {
  documentOf,
  expectWriting,
  giveFeedback,
  makeButton,
  openButton,
  openMadePrototype,
  openReadyPrototype,
  retryButton,
  versions,
} from "./prototype-steps";
import { openStage } from "./recheck-steps";
import { expectAlert } from "./signup-steps";

test("답이 끝까지 오지 않으면 피드백만 남고 할 일이 보이며, 같은 글을 다시 보내면 버전이 생긴다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");

  await giveFeedback(page, qara, "키워 주세요", "<html><body>잘린");

  await expectAlert(page, "프로토타입이 끝까지 오지 않았어요", "이 피드백으로 다시 만들기를 눌러 주세요.");
  await expect(versions(page)).toHaveCount(1);
  await expect(lines(page).last()).toHaveText("나키워 주세요");
  await giveFeedback(page, qara, "키워 주세요", documentOf("큰 달력"));
  await expect(versions(page)).toHaveText([/^버전 2피드백 반영: 키워 주세요/, /^버전 1/]);
  await expect(page.getByText("프로토타입이 끝까지 오지 않았어요")).toHaveCount(0);
});

test("AI 호출이 실패하면 그 까닭이 보이고, 누르면 그 피드백으로 다시 만든다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await setScript(qara.server, { chunks: [documentOf("큰")], failure: { kind: "rate_limited" } });
  await say(page, "키워 주세요");
  await expectAlert(page, "AI 의 사용 한도에 걸렸어요", "다시");
  await expect(retryButton(page)).toBeEnabled();

  await setScript(qara.server, { chunks: [documentOf("큰 달력")] });
  await retryButton(page).click();

  await expect(versions(page)).toHaveText([/^버전 2피드백 반영: 키워 주세요/, /^버전 1/]);
  await expect(page.getByText("AI 의 사용 한도에 걸렸어요")).toHaveCount(0);
});

test("다시 만들기를 키보드로 눌러 버전이 생기면, 그 버전을 여는 버튼에 초점이 간다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await giveFeedback(page, qara, "키워 주세요", "잘린 답");
  await expect(retryButton(page)).toBeEnabled();
  await setScript(qara.server, { chunks: [documentOf("큰 달력")] });
  await retryButton(page).focus();

  await page.keyboard.press("Enter");

  await expect(versions(page)).toHaveCount(2);
  await expect(retryButton(page)).toHaveCount(0);
  await expect(openButton(page, 2)).toBeFocused();
});

test("버전이 생긴 뒤 대화를 다시 읽지 못해도, 버전이 되지 않았다고 하지 않는다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await page.route("**/stages/prototype/messages", (route) => route.abort());

  await giveFeedback(page, qara, "키워 주세요", documentOf("큰 달력"));

  await expect(versions(page)).toHaveCount(2);
  await expect(page.getByText("만드는 동안에는 말을 보낼 수 없습니다.")).toHaveCount(0);
  await expect(retryButton(page)).toHaveCount(0);
});

test("남은 피드백을 다른 창에서 먼저 다시 만들었으면, 눌렀을 때 그 버전이 보인다", async ({ page, qara, context }) => {
  await openMadePrototype(page, qara, "달력");
  await giveFeedback(page, qara, "키워 주세요", "잘린 답");
  await expect(retryButton(page)).toBeEnabled();
  const other = await context.newPage();
  await other.goto(page.url());
  await setScript(qara.server, { chunks: [documentOf("큰 달력")] });
  await retryButton(other).click();
  await expect(versions(other)).toHaveCount(2);

  await retryButton(page).click();

  await expect(versions(page)).toHaveText([/^버전 2피드백 반영: 키워 주세요/, /^버전 1/]);
  await expect(retryButton(page)).toHaveCount(0);
  await expect(page.getByRole("main").getByRole("alert")).toHaveCount(0);
});

test("똑같은 화면이 오면 바뀐 것이 없었다고 알린다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");

  await giveFeedback(page, qara, "키워 주세요", documentOf("달력"));

  await expectAlert(page, "바뀐 것이 없어 새 버전을 만들지 않았어요", "이 피드백으로 다시 만들기를 눌러 주세요.");
  await expect(versions(page)).toHaveCount(1);
  await expect(page.getByRole("main")).not.toContainText("unchanged");
});

test("문제정의의 합의를 모두 버렸으면, 피드백은 남고 합의를 남기라고 알린다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  await openStage(page, 1, "문제정의");
  await buttonOf(agreements(page), "하나", "버리기").click();
  await expect(discarded(page)).toHaveCount(1);
  await openStage(page, 2, "프로토타입");
  await expect(versions(page)).toHaveCount(1);

  await say(page, "키워 주세요");

  await expectAlert(page, "문제정의에 합의가 없어 만들지 못했어요", "문제정의 단계에 합의를 하나 이상 남긴 뒤");
  await expect(lines(page).last()).toHaveText("나키워 주세요");
  await expect(draft(page)).toHaveValue("");
  await expect(retryButton(page)).toBeEnabled();
});

test("다른 창에서 만드는 중이면 보내지지 않고, 적은 말이 입력창에 남는다", async ({ page, qara, context }) => {
  await openMadePrototype(page, qara, "달력");
  const other = await context.newPage();
  await other.goto(page.url());
  await expect(versions(other)).toHaveCount(1);
  await setScript(qara.server, { chunks: [documentOf("큰 달력")], hold: true });
  await say(other, "먼저");
  await expectWriting(other);

  await say(page, "나중");

  await expectAlert(page, "다른 창에서 이미 만드는 중이에요", "끝난 뒤 보내기를 다시 눌러 주세요.");
  await expect(draft(page)).toHaveValue("나중");
  await expect(lines(page).last()).toHaveText("나먼저");
  await expectWriting(page);
  await expectAlert(page, "다른 창에서 이미 만드는 중이에요");
  await expect(retryButton(page)).toHaveCount(0);
  await release(qara.server);
  await expect(versions(other)).toHaveCount(2);
});

test("다른 창에서 버전이 생겼으면 말이 AI 에 가지 않고, 적은 말을 둔 채 피드백을 받는 화면이 된다", async ({ page, qara, context }) => {
  await openReadyPrototype(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await makeButton(other).click();
  await expect(versions(other)).toHaveCount(1);

  await say(page, "달력을 키워 주세요");

  await expect(versions(page)).toHaveCount(1);
  await expect(draft(page)).toHaveValue("달력을 키워 주세요");
  await expect(draft(page)).toHaveAccessibleDescription(/새 버전을 만듭니다/);
  await expect(lines(page)).toHaveText([/^AI버전 1 이 생겼습니다/]);
  await expectCalls(qara.server, 3);
  await giveFeedback(page, qara, "달력을 키워 주세요", documentOf("큰 달력"));
  await expect(versions(page)).toHaveCount(2);
});

test("서버가 꺼져 있으면 연결하지 못했다는 것이 보이고, 적은 말이 입력창에 남는다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "달력");
  // 버전이 생기면 화면이 단계의 상태도 다시 읽는다. 그것이 끝난 화면에서 시작한다.
  await page.reload();
  await expect(versions(page)).toHaveCount(1);
  await expect(lines(page)).not.toHaveCount(0);
  await expectAgreementsRead(page);
  await qara.server.stop();

  await say(page, "키워 주세요");

  await expectAlert(page, "서버에 연결하지 못했어요", "보내기를 다시 눌러 주세요.");
  await expect(draft(page)).toHaveValue("키워 주세요");
});
