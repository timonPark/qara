import { expect } from "@playwright/test";
import { expectStarted } from "./conversation-steps";
import { test } from "./fixtures";
import {
  createButton,
  createInstance,
  fillForm,
  instanceLinks,
  openForm,
  openNewInstance,
  READING_CLUB,
  stageLinks,
} from "./instance-steps";
import { heading, newEmail, signUp } from "./signup-steps";

test("인스턴스가 없으면 무엇을 하면 되는지 알려 준다", async ({ page, qara }) => {
  await signUp(page, qara.web.url, newEmail());

  await expect(page.getByText("아직 인스턴스가 없습니다.")).toContainText("새 인스턴스를 만들어 보세요");
  await expect(instanceLinks(page)).toHaveCount(0);
});

test("만들면 작업 화면으로 넘어가고, 문제인식이 진행 중이고 나머지는 대기다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);

  await expect(page).toHaveURL(/\/instances\/\d+$/);
  await expect(stageLinks(page)).toHaveText([
    /문제인식\s*진행 중/,
    /문제정의\s*대기/,
    /프로토타입\s*대기/,
    /PRD\s*대기/,
    /TRD\s*대기/,
    /디자인\s*대기/,
  ]);
  await expect(heading(page, "문제인식 대화")).toBeVisible();
  await expect(heading(page, "문제인식 결과물")).toBeVisible();
});

test("목록에는 늦게 만든 것부터 이름과 진행 단계가 보이고, 누르면 진행 단계가 열린다", async ({
  page,
  qara,
}) => {
  await openNewInstance(page, qara.web.url);
  await page.getByRole("link", { name: "목록으로" }).click();
  await createInstance(page, { name: "가계부", why: "영수증이 쌓여요" });

  // 만든 뒤의 뒤로 가기에서도 방금 만든 것이 목록에 있다.
  await page.goBack();

  await expect(instanceLinks(page)).toHaveText([
    /가계부\s*문제인식 · 진행 중/,
    /독서 모임\s*문제인식 · 진행 중/,
  ]);
  await instanceLinks(page).last().click();
  await expect(heading(page, "독서 모임")).toBeVisible();
  await expect(heading(page, "문제인식 대화")).toBeVisible();
});

test("만들기를 빠르게 두 번 눌러도 하나만 생긴다", async ({ page, qara }) => {
  await signUp(page, qara.web.url, newEmail());
  await openForm(page);
  await fillForm(page, READING_CLUB);

  await createButton(page).dblclick();

  await expect(heading(page, READING_CLUB.name)).toBeVisible();
  await page.goto(qara.web.url);
  await expect(instanceLinks(page)).toHaveCount(1);
});

test("이름에 태그를 넣어도 글자 그대로 보이고, 불편한 점의 줄바꿈은 그대로 보낸다", async ({ page, qara }) => {
  const input = { name: "<b>굵게</b> & <img src=x>", why: "첫 줄\n둘째 줄" };
  await signUp(page, qara.web.url, newEmail());
  const sent = page.waitForRequest("**/api/instances");

  await createInstance(page, input);

  expect((await sent).postDataJSON()).toEqual({ name: input.name, first_message: input.why });
  await page.goto(qara.web.url);
  await expect(instanceLinks(page)).toContainText(input.name);
});

test("서버를 껐다 켜도 목록과 작업 화면이 그대로다", async ({ page, qara, startServer }) => {
  await openNewInstance(page, qara.web.url);
  await expectStarted(page);
  const workspace = page.getByRole("main");
  const before = await workspace.innerText();

  await qara.server.stop();
  await startServer(undefined, qara.server.port);

  await page.reload();
  await expectStarted(page);
  expect(await workspace.innerText()).toBe(before);
  await page.getByRole("link", { name: "목록으로" }).click();
  await expect(instanceLinks(page)).toHaveText(/독서 모임\s*문제인식 · 진행 중/);
});

test("그사이 로그아웃됐으면 만들 때 로그인 화면이 나온다", async ({ page, qara }) => {
  await signUp(page, qara.web.url, newEmail());
  await openForm(page);
  await fillForm(page, READING_CLUB);
  await page.context().clearCookies();

  await createButton(page).click();

  await expect(heading(page, "로그인")).toBeVisible();
});
