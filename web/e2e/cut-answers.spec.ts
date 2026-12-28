import { expect, type Page } from "@playwright/test";
import {
  agreements,
  agreeTo,
  buttonOf,
  discarded,
  expectSentences,
  openWithProposals,
  proposal,
} from "./agreement-steps";
import { test } from "./fixtures";
import {
  createButton,
  fillForm,
  instanceLinks,
  openForm,
  READING_CLUB,
  stageLinks,
} from "./instance-steps";
import { confirm, openStage } from "./recheck-steps";
import { expectAlert, newEmail, signUp } from "./signup-steps";

/** 이 주소로 보낸 것을 서버가 처리한 뒤, 그 답이 도중에 끊기게 한다. 읽기는 그대로 둔다. */
async function cutAnswers(page: Page, url: string): Promise<void> {
  await page.route(url, async (route) => {
    if (route.request().method() === "GET") return route.continue();
    await route.fetch();
    return route.fulfill({ status: 200, body: '{"id":' });
  });
}

test("합의했다는 답이 도중에 끊기면 할 일이 보이고, 다시 눌러도 합의는 하나다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await cutAnswers(page, "**/stages/problem/agreements");

  await proposal(page, "하나").click();

  await expectAlert(page, "서버에 연결하지 못했어요", "제안을 다시 눌러 주세요.");
  await page.unroute("**/stages/problem/agreements");
  await proposal(page, "하나").click();
  await expectSentences(agreements(page), ["✓하나"]);
  await page.reload();
  await expectSentences(agreements(page), ["✓하나"]);
});

test("확정한 단계의 합의를 버렸다는 답이 끊긴 뒤 다시 버리면, 확정이 풀린 것이 보인다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await confirm(page, "문제인식", "문제정의");
  await openStage(page, 0, "문제인식");
  await cutAnswers(page, "**/agreements/*");

  await buttonOf(agreements(page), "하나", "버리기").click();

  await expectAlert(page, "서버에 연결하지 못했어요", "버리기를 다시 눌러 주세요.");
  await page.unroute("**/agreements/*");
  await buttonOf(agreements(page), "하나", "버리기").click();
  await expectSentences(discarded(page), ["하나"]);
  await expect(stageLinks(page).first()).toHaveText(/문제인식진행 중/);
});

test("합의를 고쳤다는 답이 도중에 끊기면 적은 글이 남고, 다시 저장할 수 있다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await buttonOf(agreements(page), "하나", "고치기").click();
  await cutAnswers(page, "**/agreements/*");

  await page.getByLabel("합의 문장").fill("고친 문장");
  await page.getByRole("button", { name: "저장" }).click();

  await expectAlert(page, "서버에 연결하지 못했어요", "저장을 다시 눌러 주세요.");
  await expect(page.getByLabel("합의 문장")).toHaveValue("고친 문장");
  await page.unroute("**/agreements/*");
  await page.getByRole("button", { name: "저장" }).click();
  await expectSentences(agreements(page), ["✓고친 문장"]);
});

test("인스턴스를 만들었다는 답이 도중에 끊기면 목록에 만든 인스턴스가 보인다", async ({ page, qara }) => {
  await signUp(page, qara.web.url, newEmail());
  await openForm(page);
  await fillForm(page, READING_CLUB);
  await cutAnswers(page, "**/api/instances");

  await createButton(page).click();

  await expect(instanceLinks(page)).toHaveText([/독서 모임/]);
  await instanceLinks(page).click();
  await expect(page.getByRole("button", { name: "답 다시 받기" })).toBeVisible();
});
