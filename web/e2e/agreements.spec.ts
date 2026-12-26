import { expect } from "@playwright/test";
import {
  agreedLabel,
  agreements,
  agreeTo,
  buttonOf,
  discarded,
  expectSentences,
  openWithProposals,
  proposal,
} from "./agreement-steps";
import { setScript } from "./ai-steps";
import { expectLines, expectStarted, say, STARTED } from "./conversation-steps";
import { test } from "./fixtures";
import { openNewInstance, stageLinks } from "./instance-steps";

/** 디자인 시스템의 구역 바탕 `--color-surface` 와 강조 색 `--color-accent`. */
const [SURFACE, ACCENT] = ["rgb(244, 242, 238)", "rgb(246, 239, 216)"];

test("제안은 그 말 아래에 옅은 바탕과 빈 동그라미의 이름표로 보인다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await expectStarted(page);
  await setScript(qara.server, { chunks: ["그렇군요.\n[제안] 하나\n", "[제안] 둘"] });

  await say(page, "주말마다요");

  await expectLines(page, [...STARTED, "나주말마다요", "AI그렇군요.○하나○둘"]);
  for (const text of ["하나", "둘"]) {
    await expect(proposal(page, text)).toHaveCSS("background-color", SURFACE);
  }
});

test("제안을 누르면 그것만 노란 바탕과 체크로 바뀌고 합의 목록에 나타난다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나", "둘");
  await expect(page.getByText("아직 합의한 것이 없습니다.")).toBeVisible();

  await proposal(page, "둘").click();

  await expect(agreedLabel(page, "둘")).toHaveCSS("background-color", ACCENT);
  await expect(agreedLabel(page, "둘")).toHaveText("✓둘");
  await expectSentences(agreements(page), ["✓둘"]);
  await expect(page.getByText("아직 합의한 것이 없습니다.")).toHaveCount(0);
  await expect(proposal(page, "하나")).toHaveCSS("background-color", SURFACE);
});

test("버린 합의는 따로 보이고, 되살리면 원래 자리로 돌아온다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나", "둘");
  await agreeTo(page, "하나", "둘");
  await expect(discarded(page)).toHaveCount(0);

  await buttonOf(agreements(page), "하나", "버리기").click();

  await expectSentences(agreements(page), ["✓둘"]);
  await expectSentences(discarded(page), ["하나"]);
  await expect(proposal(page, "하나")).toHaveCSS("background-color", SURFACE);

  await buttonOf(discarded(page), "하나", "되살리기").click();

  await expectSentences(agreements(page), ["✓하나", "✓둘"]);
  await expect(discarded(page)).toHaveCount(0);
  await expect(agreedLabel(page, "하나")).toBeVisible();
});

test("합의의 문장을 고쳐 저장하면 목록만 바뀌고, 그만두면 그대로다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나", "둘");
  await agreeTo(page, "하나", "둘");
  const sentence = page.getByLabel("합의 문장");
  await buttonOf(agreements(page), "하나", "고치기").click();
  await expect(sentence).toHaveValue("하나");
  await sentence.fill("그만둘 문장");
  await page.getByRole("button", { name: "취소" }).click();
  await expectSentences(agreements(page), ["✓하나", "✓둘"]);

  await buttonOf(agreements(page), "하나", "고치기").click();
  await sentence.fill("고친\n문장");
  await page.getByRole("button", { name: "저장" }).click();

  await expectSentences(agreements(page), ["✓고친 문장", "✓둘"]);
  await expect(agreedLabel(page, "하나")).toBeVisible();
  await page.reload();
  await expectSentences(agreements(page), ["✓고친 문장", "✓둘"]);
  await expect(agreedLabel(page, "하나")).toBeVisible();
});

test("서버를 껐다 켜도 합의, 버린 합의, 누르지 않은 제안이 그대로다", async ({ page, qara, startServer }) => {
  await openWithProposals(page, qara, "하나", "둘", "셋");
  await agreeTo(page, "하나", "둘");
  await buttonOf(agreements(page), "둘", "버리기").click();
  await expect(discarded(page)).toHaveCount(1);

  await qara.server.stop();
  await startServer(undefined, qara.server.port);
  await page.reload();

  await expectSentences(agreements(page), ["✓하나"]);
  await expectSentences(discarded(page), ["둘"]);
  await expect(agreedLabel(page, "하나")).toBeVisible();
  for (const text of ["둘", "셋"]) await expect(proposal(page, text)).toBeVisible();
});

test("제안을 빠르게 두 번 눌러도 합의는 하나다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");

  await proposal(page, "하나").dblclick();

  await expectSentences(agreements(page), ["✓하나"]);
  await page.reload();
  await expectSentences(agreements(page), ["✓하나"]);
});

test("버린 합의가 나온 제안을 누르면 고친 문장 그대로 되살아난다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await buttonOf(agreements(page), "하나", "고치기").click();
  await page.getByLabel("합의 문장").fill("고친 문장");
  await page.getByRole("button", { name: "저장" }).click();
  await buttonOf(agreements(page), "고친 문장", "버리기").click();
  await expectSentences(discarded(page), ["고친 문장"]);

  await proposal(page, "하나").click();

  await expectSentences(agreements(page), ["✓고친 문장"]);
  await expect(discarded(page)).toHaveCount(0);
});

test("문제정의에서도 합의를 남기고, 두 단계의 합의는 섞이지 않는다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "인식에서 정함");
  await agreeTo(page, "인식에서 정함");
  await stageLinks(page).nth(1).click();
  await expect(page.getByText("아직 합의한 것이 없습니다.")).toBeVisible();
  await setScript(qara.server, { chunks: ["[제안] 정의에서 정함"] });
  await say(page, "모임장이요");

  await agreeTo(page, "정의에서 정함");

  await expectSentences(agreements(page), ["✓정의에서 정함"]);
  await stageLinks(page).first().click();
  await expectSentences(agreements(page), ["✓인식에서 정함"]);
});
