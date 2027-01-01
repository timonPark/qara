import { expect } from "@playwright/test";
import { release, setScript } from "./ai-steps";
import { lines } from "./conversation-steps";
import { test } from "./fixtures";
import { openReadyPrd, prd, prdOf, writeButton } from "./prd-steps";
import { expectWriting } from "./prototype-steps";
import { openStage, rewrite } from "./recheck-steps";
import { expectAlert } from "./signup-steps";

/** PRD 로 쓸 수 없는 답. */
const BROKEN = {
  "마지막 절이 빠진 답": prdOf().split("## 확인이 필요한 것")[0] ?? "",
  "첫 줄이 제목이 아닌 답": `PRD 입니다.\n${prdOf()}`,
  "빈 답": "",
};

for (const [name, answer] of Object.entries(BROKEN)) {
  test(`${name}이면 버전 없이 할 일이 보이고, 다시 눌러 쓸 수 있다`, async ({ page, qara }) => {
    await openReadyPrd(page, qara);
    await setScript(qara.server, { chunks: [answer] });

    await writeButton(page).click();

    await expectAlert(page, "AI 의 답을 PRD 로 쓸 수 없어요", "PRD 쓰기를 다시 눌러 주세요.");
    await expect(prd(page)).toHaveCount(0);
    await setScript(qara.server, { chunks: [prdOf()] });
    await writeButton(page).click();
    await expect(prd(page)).toBeVisible();
    await expect(page.getByText("AI 의 답을 PRD 로 쓸 수 없어요")).toHaveCount(0);
  });
}

/** AI 호출이 실패한 종류마다 보이는 알림. */
const KIND_TITLES = {
  not_configured: "AI 연결에 필요한 값이 맞지 않아요",
  cli_unavailable: "구독으로 쓰는 AI 프로그램을 실행하지 못했어요",
  rate_limited: "AI 의 사용 한도에 걸렸어요",
  truncated: "PRD 가 끝까지 오지 않았어요",
  other: "AI 의 답을 받지 못했어요",
};

test("AI 호출이 실패하면 버전 없이 그 종류의 할 일이 보인다", async ({ page, qara }) => {
  await openReadyPrd(page, qara);

  for (const [kind, title] of Object.entries(KIND_TITLES)) {
    await setScript(qara.server, { chunks: [prdOf()], failure: { kind } });
    await writeButton(page).click();
    await expectAlert(page, title, "다시");
    const inSettings = ["not_configured", "cli_unavailable"].includes(kind);
    await expect(page.getByRole("link", { name: "AI 설정 열기" })).toHaveCount(inSettings ? 1 : 0);
  }

  await page.reload();
  await expect(writeButton(page)).toBeEnabled();
  await expect(lines(page)).toHaveCount(0);
});

test("보낼 내용이 너무 길면 다른 AI 를 고르러 갈 수 있다", async ({ page, qara }) => {
  await openReadyPrd(page, qara);
  const failure = { kind: "other", detail: "input_too_long" };
  await setScript(qara.server, { chunks: [], failure });

  await writeButton(page).click();

  await expectAlert(page, "AI 에 보낼 내용이 너무 길어요", "AI 설정 열기");
});

test("다른 창에서 앞 단계를 바꿨으면 쓰지 못한 까닭이 보인다", async ({ page, qara, context }) => {
  await openReadyPrd(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());
  await openStage(other, 1, "문제정의");
  await rewrite(other, "하나", "고친 것");

  await writeButton(page).click();

  await expectAlert(page, "앞 단계가 확정돼 있지 않아 쓰지 못했어요", "화면을 새로 고쳐 주세요.");
});

test("쓰는 사이에 다른 창에서 앞 단계를 바꾸면, PRD 가 나오면서 다시 확인이 바로 보인다", async ({ page, qara, context }) => {
  await openReadyPrd(page, qara);
  await setScript(qara.server, { chunks: [prdOf()], hold: true });
  await writeButton(page).click();
  await expectWriting(page);
  const other = await context.newPage();
  await other.goto(page.url());
  await openStage(other, 1, "문제정의");
  await rewrite(other, "하나", "고친 것");

  await release(qara.server);

  await expect(prd(page)).toContainText("다시 확인");
  await expect(page.getByText("문제정의 단계의 합의가 바뀌었어요")).toBeVisible();
});
