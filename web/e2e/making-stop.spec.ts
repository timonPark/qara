import { expect } from "@playwright/test";
import { setScript } from "./ai-steps";
import { lines, say } from "./conversation-steps";
import { test } from "./fixtures";
import { isLastCallStopped, stopButton } from "./making-steps";
import { openWrittenPrd, prd, prdAbout } from "./prd-steps";
import {
  documentOf,
  expectWriting,
  makeButton,
  openMadePrototype,
  openReadyPrototype,
  remakeButton,
  retryButton,
  versions,
} from "./prototype-steps";
import { expectAlert } from "./signup-steps";

test("키보드로 멈추면 AI 가 멈추고 알림 없이 다시 시작할 수 있으며, 초점이 만드는 버튼에 간다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")], hold: true });
  await makeButton(page).click();
  await expectWriting(page);

  await stopButton(page).press("Enter");

  await expect(stopButton(page)).toHaveCount(0);
  await expect(makeButton(page)).toBeFocused();
  expect(await isLastCallStopped(qara)).toBe(true);
  await expect(page.getByRole("alert").filter({ hasText: /./ })).toHaveCount(0);
  await expect(versions(page)).toHaveCount(0);
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await makeButton(page).click();
  await expect(versions(page)).toHaveText([/^버전 1/]);
});

test("확정한 PRD 를 피드백으로 쓰다가 멈추면 확정은 그대로고, 그 피드백으로 다시 쓸 수 있다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await page.getByRole("button", { name: "PRD 확정하기" }).click();
  await expect(prd(page)).toContainText("✓ 확정");
  await page.getByRole("button", { name: "대화로 돌아가기" }).click();
  const shorter = prdAbout("짧은 웹앱을 만든다.");
  await setScript(qara.server, { chunks: [shorter], hold: true });
  await say(page, "줄여 주세요");
  await expectWriting(page);

  await stopButton(page).click();

  await expect(retryButton(page)).toBeFocused();
  await expect(prd(page)).toContainText("✓ 확정");
  await expect(lines(page).last()).toHaveText("나줄여 주세요");
  await setScript(qara.server, { chunks: [shorter] });
  await retryButton(page).click();
  await expect(prd(page)).toContainText("짧은 웹앱을 만든다.");
});

test("돌아온 화면에서도 멈출 수 있고, 보고 있던 다른 창도 멈춘 것으로 바뀐다", async ({ page, qara, context }) => {
  await openMadePrototype(page, qara, "달력");
  await setScript(qara.server, { chunks: [documentOf("표")], hold: true });
  await remakeButton(page).click();
  await expectWriting(page);
  const other = await context.newPage();
  await other.goto(page.url());
  await expectWriting(other);

  await stopButton(other).click();

  await expect(remakeButton(other)).toBeFocused();
  for (const window of [page, other]) {
    await expect(remakeButton(window)).toBeEnabled();
    await expect(window.getByRole("alert").filter({ hasText: /./ })).toHaveCount(0);
    await expect(versions(window)).toHaveCount(1);
  }
});

test("멈추지 못했으면 까닭과 할 일이 보이고, 만들기는 이어진다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")], hold: true });
  await makeButton(page).click();
  await expectWriting(page);
  await page.route("**/stages/prototype/making", (route) => route.abort());

  await stopButton(page).click();

  await expectAlert(page, "서버에 연결하지 못했어요", "멈추기를 다시 눌러 주세요.");
  await expectWriting(page);
  await page.unroute("**/stages/prototype/making");
  await stopButton(page).click();
  await expect(makeButton(page)).toBeEnabled();
});
