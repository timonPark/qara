import { expect, type Page } from "@playwright/test";
import { aiCalls, release, setScript } from "./ai-steps";
import { draft, expectLines } from "./conversation-steps";
import { test } from "./fixtures";
import { mainButtons, openNewInstance } from "./instance-steps";
import { CONCLUSION, openReadyPrd, openWrittenPrd, prd, prdOf, writeButton } from "./prd-steps";
import { expectWriting } from "./prototype-steps";
import { openStage } from "./recheck-steps";

/** 글자의 크기와 굵기. */
async function fontOf(page: Page, text: string): Promise<string> {
  const found = prd(page).getByText(text, { exact: true });
  return found.evaluate((one) => `${getComputedStyle(one).fontSize} ${getComputedStyle(one).fontWeight}`);
}

test("앞 단계를 확정하지 않았으면 쓰는 버튼이 꺼져 있고 까닭이 보인다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await openStage(page, 3, "PRD");

  await expect(writeButton(page)).toBeDisabled();
  await expect(writeButton(page)).toHaveAccessibleDescription("먼저 문제인식 단계를 확정해 주세요.");
  await expect(page.getByText("아직 쓸 수 없는 단계입니다.")).toHaveCount(0);
});

test("버전이 없으면 입력창 대신 PRD 를 먼저 쓰라는 안내가 보인다", async ({ page, qara }) => {
  await openReadyPrd(page, qara);

  await expect(page.getByText("PRD 를 먼저 써 주세요.")).toBeVisible();
  await expect(draft(page)).toHaveCount(0);
  expect(await mainButtons(page)).toEqual(["PRD 쓰기"]);
});

test("쓰면 PRD 전체가 결과 문서로 보이고 대화에 검토해 달라는 말이 남는다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);

  await expect(prd(page)).toContainText("○ 검토 중");
  await expect(prd(page).getByRole("heading")).toHaveCount(9);
  await expect(prd(page).getByRole("cell", { name: "날짜를 고른다" })).toBeVisible();
  await expect(prd(page).getByRole("listitem").filter({ hasText: "몇 명까지인가" })).toBeVisible();
  expect(await fontOf(page, CONCLUSION)).toBe("28px 500");
  expect(await fontOf(page, "배경과 문제")).toBe("20px 500");
  expect(await fontOf(page, "날짜를 못 정한다.")).toBe("16px 400");
  await expect(writeButton(page)).toHaveCount(0);
  const asked = "PRD 를 출력했으니 검토해 주세요. 고칠 점은 대화창에 적어 주시고, 없으면 확정해 주세요.";
  await expectLines(page, [`AI버전 1 이 생겼습니다. ${asked}`]);
  await expect(draft(page)).toHaveCount(0);
});

test("쓰는 동안 받은 만큼이 보이고 버튼은 눌리지 않는다", async ({ page, qara }) => {
  await openReadyPrd(page, qara);
  await setScript(qara.server, { chunks: [prdOf()], hold: true });

  await writeButton(page).click();

  await expect(page.getByRole("status").filter({ hasText: "PRD 를 쓰는 중입니다." })).toBeVisible();
  await expectWriting(page);
  await expect(writeButton(page)).toBeDisabled();
  await expect(page.getByText("PRD 를 먼저 써 주세요.")).toHaveCount(0);
  await release(qara.server);
  await expect(prd(page)).toBeVisible();
});

test("쓰는 도중에 새로 고치면 버전이 생기지 않고, 다시 쓸 수 있다", async ({ page, qara }) => {
  await openReadyPrd(page, qara);
  await setScript(qara.server, { chunks: [prdOf()], hold: true });
  await writeButton(page).click();
  await expectWriting(page);

  await page.reload();

  await expect.poll(async () => (await aiCalls(qara.server)).at(-1)?.stopped).toBe(true);
  await expect(writeButton(page)).toBeEnabled();
  await setScript(qara.server, { chunks: [prdOf()] });
  await writeButton(page).click();
  await expect(prd(page)).toBeVisible();
});

test("서버를 껐다 켜도 PRD 가 그대로 보인다", async ({ page, qara, restartServer }) => {
  await openWrittenPrd(page, qara);

  await restartServer();
  await page.reload();

  await expect(prd(page)).toContainText(CONCLUSION);
});
