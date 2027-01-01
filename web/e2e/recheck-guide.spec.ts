import { expect } from "@playwright/test";
import {
  agreedLabel,
  agreements,
  agreeTo,
  buttonOf,
  expectSentences,
  openWithProposals,
} from "./agreement-steps";
import { say } from "./conversation-steps";
import { mainButtons, openNewInstance, stageLinks } from "./instance-steps";
import { agreeInDefinition, confirm, confirmAside, openStage, rewrite } from "./recheck-steps";
import { test } from "./fixtures";
import { expectAlert } from "./signup-steps";
import { markRecheck } from "./test-db";

test("확정한 단계의 합의를 고치면 다시 확인이 표시된 단계와 할 일을 알린다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await confirm(page, "문제정의", "프로토타입");
  await openStage(page, 0, "문제인식");

  await rewrite(page, "하나", "고친 것");

  await expectAlert(page, "문제정의 단계에 다시 확인을 표시했어요", "살펴보고 확정해 주세요.");
});

test("다시 확인이 표시된 단계의 합의를 고치면, 뒤 단계보다 그 단계를 먼저 확정하라고 알린다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await confirmAside(page, "definition", "prototype");
  await say(page, "달력이요");
  await agreeTo(page, "하나");
  await openStage(page, 0, "문제인식");
  await rewrite(page, "하나", "고친 것");
  await openStage(page, 1, "문제정의");

  await rewrite(page, "하나", "맞춰 고친 것");

  const todo = "문제정의 단계를 확정한 뒤 살펴봐 주세요.";
  await expectAlert(page, "프로토타입 단계에 다시 확인을 표시했어요", todo);
});

/** 확정이 풀린 문제인식을 먼저 확정하라는 할 일. */
const AFTER_CONFIRM =
  "문제정의 단계에 다시 확인을 표시했어요. 문제인식 단계를 확정한 뒤 살펴봐 주세요.";

test("확정한 단계의 마지막 합의를 버리면 확정이 풀렸다는 것도 함께 알린다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await openStage(page, 0, "문제인식");

  await buttonOf(agreements(page), "하나", "버리기").click();

  await expectAlert(page, "문제인식 단계의 확정이 풀렸어요", AFTER_CONFIRM);
});

test("확정만 풀리고 표시된 단계가 없으면 다시 확인은 말하지 않는다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await confirm(page, "문제인식", "문제정의");
  await openStage(page, 0, "문제인식");

  await buttonOf(agreements(page), "하나", "버리기").click();

  await expectAlert(page, "문제인식 단계의 확정이 풀렸어요", "내용을 다시 정하고 확정해 주세요.");
  await expect(page.getByRole("main").getByRole("alert")).not.toContainText("다시 확인");
});

test("달라진 것이 없는 변경에는 알리지 않고, 앞서 알린 것도 거둔다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await rewrite(page, "하나", "확정하기 전에 고친 것");
  await expect(page.getByRole("main").getByRole("alert")).toHaveCount(0);

  await openStage(page, 0, "문제인식");
  await rewrite(page, "하나", "고친 것");
  await expectAlert(page, "문제정의 단계에 다시 확인을 표시했어요");
  await rewrite(page, "고친 것", "고친 것");

  await expect(page.getByRole("main").getByRole("alert")).toHaveCount(0);
});

test("좁은 화면에서는 어디를 보고 있어도 알림이 창 안에 보인다", async ({ page, qara }) => {
  await page.setViewportSize({ width: 390, height: 600 });
  await agreeInDefinition(page, qara);
  await openStage(page, 0, "문제인식");

  await rewrite(page, "하나", "고친 것");
  await page.evaluate(() => window.scrollTo(0, 0));

  await expect(page.getByRole("main").getByRole("alert")).toBeInViewport({ ratio: 1 });
});

test("확정한 단계의 대화에서 제안을 합의로 남겨도 알린다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나", "둘");
  await agreeTo(page, "하나");
  await confirm(page, "문제인식", "문제정의");
  await say(page, "모임장이요");
  await agreeTo(page, "하나");
  await openStage(page, 0, "문제인식");

  await agreeTo(page, "둘");

  await expectAlert(page, "문제정의 단계에 다시 확인을 표시했어요");
});

test("다시 확인이 표시된 단계를 열면 무엇이 바뀌었는지와 할 일이 보이고, 대화와 합의는 그대로다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await openStage(page, 0, "문제인식");
  await rewrite(page, "하나", "고친 것");

  await openStage(page, 1, "문제정의");

  await expectAlert(page, "문제인식 단계의 합의가 바뀌었어요", "이 단계의 내용을 살펴보고 확정해 주세요.");
  await expect(agreedLabel(page, "하나")).toBeVisible();
  await expectSentences(agreements(page), ["✓하나"]);
});

test("앞 단계의 버전이 바뀌어 표시된 단계에도 단계의 이름과 바뀐 것이 보인다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await markRecheck(page, "trd", "prd:version");

  await openStage(page, 4, "TRD");

  await expectAlert(page, "PRD 단계의 버전이 바뀌었어요", "이 단계의 내용을 살펴보고 확정해 주세요.");
});

test("앞 단계에서 고른 안이 바뀌어 표시된 단계에도 단계의 이름과 바뀐 것이 보인다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await markRecheck(page, "design", "trd:option");

  await openStage(page, 5, "디자인");

  await expectAlert(page, "TRD 단계에서 고른 안이 바뀌었어요", "이 단계의 내용을 살펴보고 확정해 주세요.");
});

test("화면이 모르는 이유로 표시된 단계에도 앞 단계가 바뀐 것과 할 일이 보인다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await markRecheck(page, "prd", "prototype:unknown");

  await openStage(page, 3, "PRD");

  await expectAlert(page, "앞 단계의 내용이 바뀌었어요", "이 단계의 내용을 살펴보고 확정해 주세요.");
});

test("다시 확인이 표시된 단계를 다시 확정하면 확정으로 보이고 안내가 사라진다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await confirm(page, "문제정의", "프로토타입");
  await openStage(page, 0, "문제인식");
  await rewrite(page, "하나", "고친 것");
  await openStage(page, 1, "문제정의");
  await expectAlert(page, "문제인식 단계의 합의가 바뀌었어요");

  await confirm(page, "문제정의", "프로토타입");

  await expect(stageLinks(page).nth(1)).toHaveText(/문제정의확정/);
  await openStage(page, 1, "문제정의");
  await expect(page.getByText("확정한 단계입니다.")).toBeVisible();
  await expect(page.getByRole("main").getByRole("alert")).toHaveCount(0);
});

test("확정한 적이 없는 단계도 다시 확인이 표시된 채로 확정할 수 있다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await openStage(page, 0, "문제인식");
  await rewrite(page, "하나", "고친 것");
  await openStage(page, 1, "문제정의");
  await expectAlert(page, "문제인식 단계의 합의가 바뀌었어요");

  await confirm(page, "문제정의", "프로토타입");

  await expect(stageLinks(page).nth(1)).toHaveText(/문제정의확정/);
  await openStage(page, 1, "문제정의");
  await expect(page.getByText("확정한 단계입니다.")).toBeVisible();
  await expect(page.getByRole("main").getByRole("alert")).toHaveCount(0);
});

test("앞 단계의 확정이 풀려 있으면 확정하는 버튼이 꺼져 있고 앞 단계를 먼저 확정하라고 보인다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await openStage(page, 0, "문제인식");
  await buttonOf(agreements(page), "하나", "버리기").click();
  await expectAlert(page, "문제인식 단계의 확정이 풀렸어요");

  await openStage(page, 1, "문제정의");

  await expectAlert(page, "문제인식 단계의 합의가 바뀌었어요");
  await expect(page.getByRole("button", { name: "문제정의 확정하기" })).toBeDisabled();
  await expect(page.getByText("먼저 문제인식 단계를 확정해 주세요.")).toBeVisible();
});

test("서버를 껐다 켜도 표시된 단계의 안내가 그대로 보인다", async ({ page, qara, restartServer }) => {
  await agreeInDefinition(page, qara);
  await openStage(page, 0, "문제인식");
  await rewrite(page, "하나", "고친 것");
  await openStage(page, 1, "문제정의");

  await restartServer();
  await page.reload();

  await expectAlert(page, "문제인식 단계의 합의가 바뀌었어요", "이 단계의 내용을 살펴보고 확정해 주세요.");
});

test("다시 확인이 표시된 단계에서도 대표 버튼은 확정하는 버튼 하나다", async ({ page, qara }) => {
  await agreeInDefinition(page, qara);
  await openStage(page, 0, "문제인식");
  await rewrite(page, "하나", "고친 것");

  await openStage(page, 1, "문제정의");

  await expect(page.getByRole("button", { name: "문제정의 확정하기" })).toBeEnabled();
  expect(await mainButtons(page)).toEqual(["문제정의 확정하기"]);
});
