import { expect } from "@playwright/test";
import { agreements, buttonOf, discarded } from "./agreement-steps";
import { release, setScript } from "./ai-steps";
import { expectAgreementsRead, expectConversationRead, lines } from "./conversation-steps";
import { test } from "./fixtures";
import { documentOf, expectWriting, makeButton, openReadyPrototype, versions } from "./prototype-steps";
import { openStage } from "./recheck-steps";
import { expectAlert } from "./signup-steps";

test("답이 문서의 끝 없이 오면 버전 없이 할 일이 보이고, 다시 눌러 만들 수 있다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: ["<!DOCTYPE html><html><body>달력"] });

  await makeButton(page).click();

  await expectAlert(page, "프로토타입이 끝까지 오지 않았어요", "프로토타입 만들기를 다시 눌러 주세요.");
  await expect(versions(page)).toHaveCount(0);
  await expect(page.getByRole("main")).not.toContainText("bad_format");

  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await makeButton(page).click();
  await expect(versions(page)).toHaveText(/^버전 1/);
  await expect(page.getByText("프로토타입이 끝까지 오지 않았어요")).toHaveCount(0);
});

/** AI 호출이 실패한 종류마다 보이는 알림. */
const KIND_TITLES = {
  not_configured: "AI 연결에 필요한 값이 맞지 않아요",
  cli_unavailable: "구독으로 쓰는 AI 프로그램을 실행하지 못했어요",
  rate_limited: "AI 의 사용 한도에 걸렸어요",
  truncated: "프로토타입이 끝까지 오지 않았어요",
  other: "AI 의 답을 받지 못했어요",
};

for (const [kind, title] of Object.entries(KIND_TITLES)) {
  test(`AI 가 ${kind} 로 실패하면 버전도 AI 의 말도 없이, 그 종류의 할 일이 보인다`, async ({ page, qara }) => {
    await openReadyPrototype(page, qara);
    await expect(lines(page)).toHaveCount(1);
    const before = await lines(page).allTextContents();
    await setScript(qara.server, { chunks: [documentOf("달력")], failure: { kind } });

    await makeButton(page).click();

    await expectAlert(page, title, "다시");
    await expect(page.getByRole("main")).not.toContainText(kind);
    const inSettings = ["not_configured", "cli_unavailable"].includes(kind);
    await expect(page.getByRole("link", { name: "AI 설정 열기" })).toHaveCount(inSettings ? 1 : 0);
    await expect(makeButton(page)).toBeEnabled();
    await page.reload();
    await expect(makeButton(page)).toBeEnabled();
    await expect(lines(page)).toHaveText(before);
  });
}

test("다른 창에서 먼저 만들었으면 그 버전이 보인다", async ({ page, qara, context }) => {
  await openReadyPrototype(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await makeButton(other).click();
  await expect(versions(other)).toHaveCount(1);
  await setScript(qara.server, { chunks: [documentOf("표")] });

  await makeButton(page).click();

  await expect(versions(page)).toHaveText([/^버전 1/]);
  await expect(lines(page)).toHaveText([/^AI버전 1 이 생겼습니다/]);
});

test("다른 창에서 만드는 중이면 끝난 뒤에 새로 고치라고 알린다", async ({ page, qara, context }) => {
  await openReadyPrototype(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());
  await setScript(qara.server, { chunks: [documentOf("달력")], hold: true });
  await makeButton(other).click();
  await expectWriting(other);

  await makeButton(page).click();

  await expectAlert(page, "다른 창에서 이미 만드는 중이에요", "끝난 뒤 이 화면을 새로 고쳐 주세요.");
  await release(qara.server);
  await expect(versions(other)).toHaveCount(1);
});

test("다른 창에서 문제정의의 합의를 버렸으면 화면을 새로 고치라고 알린다", async ({ page, qara, context }) => {
  await openReadyPrototype(page, qara);
  const other = await context.newPage();
  await other.goto(page.url());
  await openStage(other, 1, "문제정의");
  await buttonOf(agreements(other), "하나", "버리기").click();
  await expect(discarded(other)).toHaveCount(1);

  await makeButton(page).click();

  await expectAlert(page, "문제정의에 합의가 없어 만들지 못했어요", "화면을 새로 고쳐 주세요.");
});

test("서버가 꺼져 있으면 연결하지 못했다는 것과 할 일이 보인다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  // 읽는 중에 서버를 끄면 그것도 실패해, 제목이 같은 알림이 하나 더 뜬다.
  await expectConversationRead(page);
  await expectAgreementsRead(page);
  await qara.server.stop();

  await makeButton(page).click();

  await expectAlert(page, "서버에 연결하지 못했어요", "프로토타입 만들기를 다시 눌러 주세요.");
  await expect(makeButton(page)).toBeEnabled();
});
