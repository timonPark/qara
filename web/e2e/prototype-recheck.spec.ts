import { expect, type Page } from "@playwright/test";
import { release, setScript } from "./ai-steps";
import { type Qara, test } from "./fixtures";
import { documentOf, expectWriting, makeButton, versions } from "./prototype-steps";
import { agreeInDefinition, confirmAside, openStage, rewrite } from "./recheck-steps";
import { markRecheck } from "./test-db";

/** 앞 단계의 합의가 바뀌었다는 안내. */
const CHANGED = "문제정의 단계의 합의가 바뀌었어요";

/** 문제인식과 문제정의를 확정하고, 아직 버전이 없는 프로토타입 단계를 연다. */
async function openAfterConfirming(page: Page, qara: Qara): Promise<void> {
  await agreeInDefinition(page, qara);
  await confirmAside(page, "definition", "prototype");
  await expect(makeButton(page)).toBeEnabled();
}

test("만드는 사이에 다른 창에서 앞 단계의 합의를 고치면, 버전이 생기면서 다시 확인이 바로 보인다", async ({ page, qara, context }) => {
  await openAfterConfirming(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")], hold: true });
  await makeButton(page).click();
  await expectWriting(page);
  const other = await context.newPage();
  await other.goto(page.url());
  await openStage(other, 1, "문제정의");
  await rewrite(other, "하나", "고친 것");

  await release(qara.server);

  await expect(versions(page)).toHaveCount(1);
  await expect(page.getByText(CHANGED)).toBeVisible();
});

test("다시 확인이 표시된 단계에서 첫 버전을 만들면 표시가 바로 사라진다", async ({ page, qara }) => {
  await openAfterConfirming(page, qara);
  await markRecheck(page, "prototype", "definition:agreement");
  await expect(page.getByText(CHANGED)).toBeVisible();
  await setScript(qara.server, { chunks: [documentOf("달력")] });

  await makeButton(page).click();

  await expect(versions(page)).toHaveCount(1);
  await expect(page.getByText(CHANGED)).toBeHidden();
});
