import { expect } from "@playwright/test";
import { draft, expectCalls, expectLines, expectStarted, say, SHORT_ANSWER } from "./conversation-steps";
import { test } from "./fixtures";
import { openNewInstance, stageLinks } from "./instance-steps";

const OPENING =
  "AI이 앱이 누구에게 도움이 되면 좋을지, 무엇이 달라지면 문제가 풀렸다고 할 수 있을지 함께 정리해 봅시다. 먼저 떠오르는 것부터 적어 주세요.";

test("빈 문제정의에는 정해 둔 첫 말이 보이고, 확정하기 전에도 대화할 수 있다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await expectStarted(page);
  await stageLinks(page).nth(1).click();
  await expectLines(page, [OPENING]);
  await expectCalls(qara.server, 1);

  await say(page, "모임장이요");

  const talked = [OPENING, "나모임장이요", `AI${SHORT_ANSWER}`];
  await expectLines(page, talked);
  await page.goBack();
  await expectStarted(page);
  await page.goForward();
  await expectLines(page, talked);
  await expectCalls(qara.server, 2);
});

test("뒤의 네 단계에는 입력창 대신 아직 쓸 수 없다는 안내가 있다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  for (const index of [2, 3, 4, 5]) {
    await stageLinks(page).nth(index).click();
    await expect(stageLinks(page).nth(index)).toHaveAttribute("aria-current", /.+/);
    await expect(page.getByText("아직 쓸 수 없는 단계입니다.")).toBeVisible();
    await expect(draft(page)).toHaveCount(0);
  }
});
