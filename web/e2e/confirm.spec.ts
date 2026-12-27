import { expect, type Locator, type Page } from "@playwright/test";
import {
  agreedLabel,
  agreements,
  agreeTo,
  buttonOf,
  expectSentences,
  openWithProposals,
} from "./agreement-steps";
import { say } from "./conversation-steps";
import { test } from "./fixtures";
import { instanceLinks, stageLinks } from "./instance-steps";
import { expectAlert, heading } from "./signup-steps";

/** 이 이름의 단계를 확정하는 버튼. */
function confirmButton(page: Page, stage: string): Locator {
  return page.getByRole("button", { name: `${stage} 확정하기` });
}

test("합의가 있는 단계를 확정하면 단계 막대가 바뀌고 다음 단계로 넘어간다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");

  await confirmButton(page, "문제인식").click();

  await expect(heading(page, "문제정의 대화")).toBeVisible();
  const states = [/문제인식확정/, /문제정의진행 중/, /대기/, /대기/, /대기/, /대기/];
  await expect(stageLinks(page)).toHaveText(states);
});

/** 단계를 확정하는 버튼이 꺼져 있고, 무엇을 하면 되는지가 버튼의 설명으로 보인다. */
async function expectBlocked(page: Page, stage: string, todo: string): Promise<void> {
  await expect(confirmButton(page, stage)).toBeDisabled();
  await expect(confirmButton(page, stage)).toHaveAccessibleDescription(todo);
  await expect(page.getByText(todo)).toBeVisible();
}

const AGREE_FIRST = "합의를 하나 이상 남기면 확정할 수 있습니다.";

test("합의가 없거나 모두 버렸으면 확정하는 버튼이 꺼져 있고 할 일이 보인다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await expectBlocked(page, "문제인식", AGREE_FIRST);

  await agreeTo(page, "하나");
  await expect(confirmButton(page, "문제인식")).toBeEnabled();
  await expect(page.getByText(AGREE_FIRST)).toHaveCount(0);

  await buttonOf(agreements(page), "하나", "버리기").click();
  await expectBlocked(page, "문제인식", AGREE_FIRST);
});

test("앞 단계를 확정하지 않았으면 합의가 있어도 버튼이 꺼져 있고 할 일이 보인다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await stageLinks(page).nth(1).click();
  await expect(heading(page, "문제정의 대화")).toBeVisible();
  await say(page, "모임장이요");
  await agreeTo(page, "하나");

  await expectBlocked(page, "문제정의", "먼저 문제인식 단계를 확정해 주세요.");
});

test("확정한 단계로 돌아가면 대화와 합의가 그대로 있고, 확정했다고 보이며 버튼은 없다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await confirmButton(page, "문제인식").click();
  await expect(heading(page, "문제정의 대화")).toBeVisible();

  await stageLinks(page).first().click();

  await expect(page.getByText("확정한 단계입니다.")).toBeVisible();
  await expect(confirmButton(page, "문제인식")).toHaveCount(0);
  await expect(agreedLabel(page, "하나")).toBeVisible();
  await expectSentences(agreements(page), ["✓하나"]);
});

test("확정한 뒤 뒤로 가도 확정하기 전의 화면이 보이지 않는다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await stageLinks(page).nth(1).click();
  await expect(heading(page, "문제정의 대화")).toBeVisible();
  await stageLinks(page).first().click();
  await agreeTo(page, "하나");
  await confirmButton(page, "문제인식").click();
  await expect(heading(page, "문제정의 대화")).toBeVisible();

  await page.goBack();

  await expect(page.getByText("확정한 단계입니다.")).toBeVisible();
  await expect(stageLinks(page).first()).toHaveText(/문제인식확정/);
});

/** 서버가 확정을 이렇게 거절하게 한다. */
async function refuseConfirm(page: Page, status: number, body: object): Promise<void> {
  await page.route("**/confirm", (route) => route.fulfill({ status, json: body }));
}

test("확정하지 못하면 까닭과 할 일이 보이고, 다시 누를 수 있다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await refuseConfirm(page, 500, { error: "internal" });

  await confirmButton(page, "문제인식").click();

  await expectAlert(page, "단계를 확정하지 못했어요", "확정하기를 다시 눌러 주세요.");
  await page.unroute("**/confirm");
  await confirmButton(page, "문제인식").click();
  await expect(heading(page, "문제정의 대화")).toBeVisible();
});

test("다른 창에서 합의를 버려 거절되면 화면을 새로 고치라고 알린다", async ({ page, qara, context }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  const other = await context.newPage();
  await other.goto(page.url());
  await buttonOf(agreements(other), "하나", "버리기").click();
  await expectBlocked(other, "문제인식", AGREE_FIRST);

  await confirmButton(page, "문제인식").click();

  await expectAlert(page, "다른 창에서 바뀐 내용이 있어 확정하지 못했어요", "화면을 새로 고쳐 주세요.");
});

test("서버를 껐다 켜도 단계 막대와 목록에 확정한 것이 그대로 보인다", async ({ page, qara, startServer }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await confirmButton(page, "문제인식").click();
  await expect(heading(page, "문제정의 대화")).toBeVisible();
  await page.getByRole("link", { name: "목록으로" }).click();
  await expect(instanceLinks(page)).toHaveText(/문제정의 · 진행 중/);

  await qara.server.stop();
  await startServer(undefined, qara.server.port);
  await page.reload();

  await expect(instanceLinks(page)).toHaveText(/문제정의 · 진행 중/);
  await instanceLinks(page).click();
  await expect(stageLinks(page).first()).toHaveText(/문제인식확정/);
});

/** 디자인 시스템의 대표 색 `--color-primary` 와 화면 바탕 `--color-bg`. */
const [PRIMARY, BACKGROUND] = ["rgb(47, 103, 105)", "rgb(252, 251, 249)"];

test("작업 화면의 대표 버튼은 확정하는 버튼 하나이고, 결과물 자리의 바탕과 구별된다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await expect(confirmButton(page, "문제인식")).toHaveCSS("color", PRIMARY);
  await expect(confirmButton(page, "문제인식")).toHaveCSS("background-color", BACKGROUND);

  const names = await page.getByRole("button").evaluateAll(
    (buttons, primary) =>
      buttons.filter((one) => getComputedStyle(one).color === primary).map((one) => one.textContent),
    PRIMARY,
  );
  expect(names).toEqual(["문제인식 확정하기"]);
});

test("문제정의까지 확정하면 아직 쓸 수 없는 프로토타입 단계가 열리고, 확정하는 버튼은 없다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await confirmButton(page, "문제인식").click();
  await expect(heading(page, "문제정의 대화")).toBeVisible();
  await say(page, "모임장이요");
  await agreeTo(page, "하나");

  await confirmButton(page, "문제정의").click();

  await expect(heading(page, "프로토타입 대화")).toBeVisible();
  await expect(page.getByText("아직 쓸 수 없는 단계입니다.")).toBeVisible();
  await expect(stageLinks(page).nth(2)).toHaveText(/프로토타입진행 중/);
  await expect(page.getByRole("button", { name: /확정하기/ })).toHaveCount(0);
});

test("확정했다는 답이 도중에 끊기면 할 일이 보이고, 다시 눌러 넘어갈 수 있다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await page.route("**/confirm", async (route) => {
    await route.fetch();
    await route.fulfill({ status: 200, body: '{"id":' });
  });

  await confirmButton(page, "문제인식").click();

  await expectAlert(page, "서버에 연결하지 못했어요", "확정하기를 다시 눌러 주세요.");
  await page.unroute("**/confirm");
  await confirmButton(page, "문제인식").click();
  await expect(heading(page, "문제정의 대화")).toBeVisible();
});
