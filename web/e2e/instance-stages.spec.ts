import { expect } from "@playwright/test";
import type { FakeAnswer } from "./fake-axum";
import { test } from "./fixtures";
import { instanceLinks, openNewInstance, STAGES, stageLinks } from "./instance-steps";
import { heading } from "./signup-steps";

const KINDS = ["problem", "definition", "prototype", "prd", "trd", "design"] as const;

test("단계 막대에서 누른 단계가 열리고, 그 주소를 새로 열어도 같다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  const instanceUrl = page.url();
  await expect(stageLinks(page).and(page.locator("[aria-current]"))).toHaveText(/문제인식/);

  for (const [index, name] of STAGES.entries()) {
    await stageLinks(page).nth(index).click();
    await expect(page).toHaveURL(`${instanceUrl}/${KINDS[index]}`);
    await expect(heading(page, `${name} 대화`)).toBeVisible();
    await page.reload();
    await expect(heading(page, `${name} 결과물`)).toBeVisible();
    await expect(stageLinks(page).and(page.locator("[aria-current]"))).toHaveText(new RegExp(name));
  }
});

/** 이 상태의 단계들이 있는 인스턴스. 진행 단계는 서버가 준 것을 쓴다. */
function instanceWith(states: readonly string[], current: object | null): object {
  const stages = KINDS.map((kind, index) => ({ kind, state: states[index] }));
  return { id: 1, name: "독서 모임", created_at: "2026-12-25T00:00:00Z", current, stages };
}

/** 이 인스턴스 하나를 가진 계정으로 로그인한 서버의 답. */
function answerWith(instance: object): FakeAnswer {
  return {
    status: 404,
    body: "{}",
    bodies: {
      "/auth/me": '{"email":"a@example.com"}',
      "/instances": JSON.stringify([instance]),
      "/instances/1": JSON.stringify(instance),
    },
  };
}

test.describe("앞 단계가 바뀐 인스턴스", () => {
  const states = ["confirmed", "recheck", "waiting", "waiting", "waiting", "waiting"];
  const current = { kind: "definition", state: "recheck" };
  test.use({ fakeAnswer: answerWith(instanceWith(states, current)) });

  test("상태를 글자로 보여 주고, 진행 단계를 연다", async ({ page, fakeAxum, startWeb }) => {
    const web = await startWeb(fakeAxum.port);
    await page.goto(web.url);

    await expect(instanceLinks(page)).toHaveText(/문제정의 · 다시 확인/);
    await instanceLinks(page).click();

    await expect(heading(page, "문제정의 대화")).toBeVisible();
    const shown = [/확정/, /다시 확인/, /대기/, /대기/, /대기/, /대기/];
    await expect(stageLinks(page)).toHaveText(shown);
  });
});

test.describe("여섯 단계를 모두 확정한 인스턴스", () => {
  const states = KINDS.map(() => "confirmed");
  test.use({ fakeAnswer: answerWith(instanceWith(states, null)) });

  test("그렇다고 보여 주고, 디자인 단계를 연다", async ({ page, fakeAxum, startWeb }) => {
    const web = await startWeb(fakeAxum.port);
    await page.goto(web.url);

    await expect(instanceLinks(page)).toHaveText(/여섯 단계 모두 확정/);
    await instanceLinks(page).click();

    await expect(heading(page, "디자인 대화")).toBeVisible();
  });
});
