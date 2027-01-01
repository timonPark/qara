import { expect } from "@playwright/test";
import { release, setScript } from "./ai-steps";
import { draft, lines, say } from "./conversation-steps";
import { test } from "./fixtures";
import { CONCLUSION, openWrittenPrd, prd, prdAbout, prdOf } from "./prd-steps";
import { expectWriting, giveFeedback, retryButton } from "./prototype-steps";
import { openStage, rewrite } from "./recheck-steps";
import { expectAlert } from "./signup-steps";

test("절이 빠진 답이면 피드백만 남고 PRD 는 그대로이며, 눌러서 다시 쓸 수 있다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  const broken = prdAbout("짧은 웹앱을 만든다.").split("## 확인이 필요한 것")[0] ?? "";

  await giveFeedback(page, qara, "줄여 주세요", broken);

  await expectAlert(page, "AI 의 답을 PRD 로 쓸 수 없어요", "이 피드백으로 다시 만들기를 눌러 주세요.");
  await expect(prd(page)).toContainText(CONCLUSION);
  await expect(lines(page).last()).toHaveText("나줄여 주세요");
  await setScript(qara.server, { chunks: [prdAbout("짧은 웹앱을 만든다.")] });
  await retryButton(page).focus();
  await page.keyboard.press("Enter");
  await expect(prd(page)).toContainText("짧은 웹앱을 만든다.");
  await expect(page.getByText("AI 의 답을 PRD 로 쓸 수 없어요")).toHaveCount(0);
  // 누른 버튼이 사라지므로 초점은 새 PRD 가 받는다.
  await expect(prd(page)).toBeFocused();
});

test("똑같은 PRD 가 오면 바뀐 것이 없었다고 알린다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);

  await giveFeedback(page, qara, "줄여 주세요", prdOf());

  await expectAlert(page, "바뀐 것이 없어 새 버전을 만들지 않았어요", "이 피드백으로 다시 만들기를 눌러 주세요.");
  await expect(page.getByRole("radio")).toHaveCount(0);
});

test("앞 단계에 다시 확인이 표시됐으면 피드백은 남고, 앞 단계를 먼저 확정하라고 알린다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await openStage(page, 1, "문제정의");
  await rewrite(page, "하나", "고친 것");
  await openStage(page, 3, "PRD");
  await expect(prd(page)).toBeVisible();

  await say(page, "줄여 주세요");

  await expectAlert(page, "앞 단계가 확정돼 있지 않아 쓰지 못했어요", "앞 단계를 먼저 모두 확정한 뒤");
  await expect(lines(page).last()).toHaveText("나줄여 주세요");
  await expect(draft(page)).toHaveValue("");
  await expect(prd(page)).toContainText(CONCLUSION);
});

test("다른 창에서 쓰는 중이면 보내지지 않고, 적은 말이 입력창에 남는다", async ({ page, qara, context }) => {
  await openWrittenPrd(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());
  await expect(prd(other)).toBeVisible();
  await setScript(qara.server, { chunks: [prdAbout("짧은 웹앱을 만든다.")], hold: true });
  await say(other, "먼저");
  await expectWriting(other);

  await say(page, "나중");

  await expectAlert(page, "다른 창에서 이미 만드는 중이에요", "끝난 뒤 보내기를 다시 눌러 주세요.");
  await expect(draft(page)).toHaveValue("나중");
  await release(qara.server);
  await expect(prd(other)).toContainText("짧은 웹앱을 만든다.");
});

test("새 버전이 생긴 뒤 다시 읽지 못해도, 그사이 적던 말은 남는다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await setScript(qara.server, { chunks: [prdAbout("짧은 웹앱을 만든다.")], hold: true });
  await say(page, "줄여 주세요");
  await expectWriting(page);
  await draft(page).fill("다음에 할 말");
  await page.route("**/stages/prd/versions", (route) =>
    route.fulfill({ status: 500, json: { error: "internal" } }),
  );

  await release(qara.server);

  await expectAlert(page, "PRD 를 불러오지 못했어요");
  await expect(page.getByText("PRD 를 불러오지 못해 말을 보낼 수 없습니다.")).toBeVisible();
  await expect(draft(page)).toHaveValue("다음에 할 말");
});
