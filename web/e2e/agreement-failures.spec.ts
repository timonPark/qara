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
import { test } from "./fixtures";
import { expectAlert } from "./signup-steps";

test("합의로 기록하지 못하면 이름표가 제안으로 돌아가고 할 일이 보인다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  let refuse = (): void => undefined;
  const held = new Promise<void>((resolve) => (refuse = resolve));
  await page.route("**/stages/problem/agreements", async (route) => {
    await held;
    await route.fulfill({ status: 500 });
  });

  await proposal(page, "하나").click();
  await expect(agreedLabel(page, "하나")).toBeVisible();
  refuse();

  await expectAlert(page, "합의로 기록하지 못했어요", "제안을 다시 눌러 주세요.");
  await expect(proposal(page, "하나")).toBeVisible();
  await expect(agreements(page)).toHaveCount(0);

  await page.unroute("**/stages/problem/agreements");
  await proposal(page, "하나").click();
  await expectSentences(agreements(page), ["✓하나"]);
  await expect(page.getByText("합의로 기록하지 못했어요")).toHaveCount(0);
});

test("빈 문장과 500자가 넘는 문장은 저장되지 않고 무엇을 고칠지 보인다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await buttonOf(agreements(page), "하나", "고치기").click();
  const sentence = page.getByLabel("합의 문장");

  for (const { typed, guide } of [
    { typed: " \n ", guide: "합의 문장을 적어 주세요." },
    { typed: "가".repeat(501), guide: "합의 문장을 500자 이하로 줄여 주세요." },
  ]) {
    await sentence.fill(typed);
    await page.getByRole("button", { name: "저장" }).click();
    await expect(sentence).toHaveAccessibleDescription(new RegExp(guide));
    await expect(sentence).toBeFocused();
    await expect(sentence).toHaveValue(typed);
  }

  await sentence.fill("가".repeat(500));
  await page.getByRole("button", { name: "저장" }).click();
  await expectSentences(agreements(page), [`✓${"가".repeat(500)}`]);
});

test("다른 창에서 버린 합의를 고치면 까닭과 할 일이 보인다", async ({ page, qara, context }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await buttonOf(agreements(page), "하나", "고치기").click();
  const other = await context.newPage();
  await other.goto(page.url());
  await buttonOf(agreements(other), "하나", "버리기").click();
  await expect(discarded(other)).toHaveCount(1);

  await page.getByLabel("합의 문장").fill("고친 문장");
  await page.getByRole("button", { name: "저장" }).click();

  await expectAlert(page, "다른 창에서 버린 합의예요", "화면을 새로 고쳐 되살린 뒤 고쳐 주세요.");
});

test("합의를 불러오지 못하면 비어 있는 척하지 않고 알려 준다", async ({ page, qara }) => {
  await page.route("**/stages/problem/agreements", (route) => route.fulfill({ status: 500 }));
  await openWithProposals(page, qara, "하나");

  await expectAlert(page, "합의를 불러오지 못했어요", "화면을 새로 고쳐 주세요.");
  await expect(page.getByText("아직 합의한 것이 없습니다.")).toHaveCount(0);
});

test("버리지 못하면 합의가 그대로 있고 할 일이 보인다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await qara.server.stop();

  await buttonOf(agreements(page), "하나", "버리기").click();

  await expectAlert(page, "서버에 연결하지 못했어요", "버리기를 다시 눌러 주세요.");
  await expect(agreements(page)).toHaveCount(1);
  await expect(discarded(page)).toHaveCount(0);
  await expect(agreedLabel(page, "하나")).toBeVisible();
});

test("되살리지 못하면 버린 합의가 그대로 있고 할 일이 보인다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await buttonOf(agreements(page), "하나", "버리기").click();
  await page.route("**/agreements/*", (route) => route.fulfill({ status: 500 }));

  await buttonOf(discarded(page), "하나", "되살리기").click();

  await expectAlert(page, "합의를 되살리지 못했어요", "되살리기를 다시 눌러 주세요.");
  await expect(discarded(page)).toHaveCount(1);
  await expect(agreements(page)).toHaveCount(0);
});

test("고친 문장을 저장하지 못하면 적은 글이 남고 할 일이 보인다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await buttonOf(agreements(page), "하나", "고치기").click();
  await page.route("**/agreements/*", (route) => route.fulfill({ status: 500 }));

  await page.getByLabel("합의 문장").fill("고친 문장");
  await page.getByRole("button", { name: "저장" }).click();

  await expectAlert(page, "합의를 고치지 못했어요", "저장을 다시 눌러 주세요.");
  await expect(page.getByLabel("합의 문장")).toHaveValue("고친 문장");
});

test("버리는 동안에는 고치기를 열 수 없다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  const answers = Promise.withResolvers<void>();
  await page.route("**/agreements/*", async (route) => {
    await answers.promise;
    await route.continue();
  });

  await buttonOf(agreements(page), "하나", "버리기").click();
  await buttonOf(agreements(page), "하나", "고치기").click({ force: true });
  await expect(page.getByLabel("합의 문장")).toHaveCount(0);
  answers.resolve();

  await expectSentences(discarded(page), ["하나"]);
});
