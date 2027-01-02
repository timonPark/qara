import { expect, type Locator, type Page } from "@playwright/test";
import {
  agreedLabel,
  agreements,
  agreeTo,
  buttonOf,
  discarded,
  openWithProposals,
  proposal,
} from "./agreement-steps";
import { API_KEY, openAiSettings, openWithKey, setScript } from "./ai-steps";
import { draft, expectCalls, expectLines, expectStarted, sendButton, SHORT_ANSWER, STARTED } from "./conversation-steps";
import { test } from "./fixtures";
import { codeFrom } from "./inbox";
import { instanceLinks, openNewInstance, READING_CLUB, stageLinks } from "./instance-steps";
import { openLoginWithAccount } from "./login-steps";
import {
  CONCLUSION,
  downloadPrdButton,
  downloadPrototypeButton,
  openConfirmedPrd,
  openReadyPrd,
  openWrittenPrd,
  prd,
  prdAbout,
  prdOf,
  prdVersion,
  unfoldingButton,
  writeButton,
} from "./prd-steps";
import {
  giveFeedback,
  documentOf,
  inside,
  makeButton,
  openButton,
  openMadePrototype,
  openPrototype,
  openReadyPrototype,
  versionChoice,
} from "./prototype-steps";
import { NEW_PASSWORD } from "./reset-steps";
import { heading, newEmail, PASSWORD, signUp } from "./signup-steps";
import { analyzeButton, answerOf, cards, openReadyTrd, techField, threeOptions } from "./trd-steps";

/** Tab 을 눌러 그 요소로 가고, 현재 위치가 테두리로 보이는지 확인한다. */
async function tabTo(page: Page, target: Locator): Promise<void> {
  await page.keyboard.press("Tab");
  await expect(target).toBeFocused();
  await expect(target).toHaveCSS("outline-style", "solid");
}

test("회원가입 화면을 키보드만으로 쓸 수 있다", async ({ page, qara }) => {
  await page.goto(`${qara.web.url}/signup`);
  const typed = { 이메일: newEmail(), 비밀번호: PASSWORD, "비밀번호 확인": PASSWORD };

  for (const [label, value] of Object.entries(typed)) {
    await tabTo(page, page.getByLabel(label, { exact: true }));
    await page.keyboard.insertText(value);
  }
  await tabTo(page, page.getByRole("button", { name: "가입하기" }));
  await page.keyboard.press("Enter");

  await expect(heading(page, "내 앱")).toBeVisible();
});

test("로그인과 로그아웃을 키보드만으로 할 수 있다", async ({ page, qara }) => {
  const email = await openLoginWithAccount(page, qara.web.url);

  await tabTo(page, page.getByLabel("이메일"));
  await page.keyboard.insertText(email);
  await tabTo(page, page.getByLabel("비밀번호"));
  await page.keyboard.insertText(PASSWORD);
  await tabTo(page, page.getByRole("button", { name: "로그인" }));
  await page.keyboard.press("Enter");
  await expect(heading(page, "내 앱")).toBeVisible();

  await tabTo(page, page.getByRole("button", { name: "로그아웃" }));
  await page.keyboard.press("Enter");
  await expect(heading(page, "로그인")).toBeVisible();
});

test("비밀번호 초기화를 키보드만으로 할 수 있다", async ({ page, qara }) => {
  const email = await openLoginWithAccount(page, qara.web.url);
  await page.goto(`${qara.web.url}/reset-password`);
  await tabTo(page, page.getByLabel("이메일"));
  await page.keyboard.insertText(email);
  await page.keyboard.press("Enter");

  await expect(page.getByLabel("코드")).toBeFocused();
  await page.keyboard.insertText(await codeFrom(qara.inbox, email));
  await tabTo(page, page.getByRole("button", { name: "확인" }));
  await page.keyboard.press("Enter");

  await expect(page.getByLabel("새 비밀번호", { exact: true })).toBeFocused();
  await page.keyboard.insertText(NEW_PASSWORD);
  await tabTo(page, page.getByLabel("새 비밀번호 확인"));
  await page.keyboard.insertText(NEW_PASSWORD);
  await page.keyboard.press("Enter");

  await expect(heading(page, "내 앱")).toBeVisible();
});

/** Tab 을 눌러 그 카드로 가고, 현재 위치가 카드의 테두리로 보이는지 확인한다. */
async function tabToCard(page: Page, name: string): Promise<void> {
  await page.keyboard.press("Tab");
  await expect(page.getByRole("radio", { name })).toBeFocused();
  const card = page.locator("label").filter({ has: page.getByRole("radio", { name }) });
  await expect(card).toHaveCSS("outline-style", "solid");
}

test("AI 설정에서 저장과 연결 확인을 키보드만으로 할 수 있다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);

  await tabTo(page, page.getByRole("link", { name: "돌아가기" }));
  await tabToCard(page, "Claude");
  await tabToCard(page, "구독");
  await page.keyboard.press("ArrowDown");
  await expect(page.getByRole("radio", { name: "API" })).toBeChecked();
  await tabTo(page, page.getByLabel("API 키"));
  await page.keyboard.insertText(API_KEY);
  await page.keyboard.press("Enter");
  await expect(page.getByText("저장했습니다.")).toBeVisible();

  await tabTo(page, page.getByRole("button", { name: "키 지우기" }));
  await tabTo(page, page.getByLabel("모델 이름"));
  await tabTo(page, page.getByRole("button", { name: "저장", exact: true }));
  await tabTo(page, page.getByRole("button", { name: "연결 확인" }));
  await page.keyboard.press("Enter");
  await expect(page.getByText("연결됐습니다.")).toBeVisible();
});

test("AI 설정에서 설치와 로그인을 키보드만으로 다시 확인할 수 있다", async ({ page, qara, cli }) => {
  await cli.uninstall();
  await openAiSettings(page, qara.web.url);
  const docs = page.getByRole("link", { name: "공식 문서에서 설치하는 방법 보기" });
  await expect(docs).toBeVisible();
  await page.getByRole("radio", { name: "구독" }).focus();

  await tabTo(page, docs);
  await cli.install();
  const again = page.getByRole("button", { name: "설치와 로그인 다시 확인" });
  await tabTo(page, again);
  await page.keyboard.press("Enter");

  await expect(page.getByText("✓ Claude Code 가 설치돼 있습니다.")).toBeVisible();
  await expect(again).toBeFocused();
});

test("AI 설정에서 키보드로 키를 지우면 초점이 키 입력창으로 간다", async ({ page, qara }) => {
  await openWithKey(page, qara.web.url);
  const key = page.getByLabel("API 키");
  await key.focus();

  await tabTo(page, page.getByRole("button", { name: "키 지우기" }));
  await page.keyboard.press("Enter");

  await expect(key).toBeFocused();
  await expect(key).toHaveAccessibleDescription(/저장된 키가 없습니다/);
});

test("답변 수준을 키보드만으로 바꿀 수 있다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  await page.getByRole("button", { name: "연결 확인" }).focus();
  const saved = page.waitForResponse("**/api/ai/levels");

  for (const stage of ["프로토타입", "PRD"]) await tabToLevel(page, stage, "기본");
  await page.keyboard.press("ArrowRight");
  await expect(levelRadio(page, "PRD", "깊게")).toBeFocused();
  expect((await saved).status()).toBe(204);
  for (const { stage, level } of [
    { stage: "TRD", level: "깊게" },
    { stage: "디자인", level: "기본" },
  ]) {
    await tabToLevel(page, stage, level);
  }

  await page.reload();
  await expect(levelRadio(page, "PRD", "깊게")).toBeChecked();
});

/** 이 단계의 이 수준. */
function levelRadio(page: Page, stage: string, name: string): Locator {
  return page.getByRole("group", { name: stage, exact: true }).getByRole("radio", { name });
}

/** Tab 을 눌러 그 단계에 골라져 있는 수준으로 가고, 현재 위치가 테두리로 보이는지 확인한다. */
async function tabToLevel(page: Page, stage: string, name: string): Promise<void> {
  await page.keyboard.press("Tab");
  await expect(levelRadio(page, stage, name)).toBeFocused();
  const cards = page.getByRole("group", { name: stage, exact: true }).locator("label");
  await expect(cards.filter({ hasText: name })).toHaveCSS("outline-style", "solid");
}

test("인스턴스를 키보드만으로 만들 수 있고, 취소하면 초점이 돌아온다", async ({ page, qara }) => {
  await signUp(page, qara.web.url, newEmail());
  const open = page.getByRole("button", { name: "새 인스턴스" });
  await tabTo(page, page.getByRole("button", { name: "로그아웃" }));
  await tabTo(page, page.getByRole("link", { name: "AI 설정" }));
  await tabTo(page, open);
  await page.keyboard.press("Enter");
  await expect(page.getByLabel("앱 이름")).toBeFocused();
  for (let presses = 0; presses < 3; presses += 1) await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(open).toBeFocused();

  await page.keyboard.press("Enter");
  await page.keyboard.insertText(READING_CLUB.name);
  await tabTo(page, page.getByLabel("지금 불편한 점"));
  await page.keyboard.insertText(READING_CLUB.why);
  await tabTo(page, page.getByRole("button", { name: "인스턴스 만들기" }));
  await page.keyboard.press("Enter");

  await expect(heading(page, READING_CLUB.name)).toBeVisible();
});

test("단계 막대를 키보드만으로 옮겨 다닐 수 있다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await page.getByRole("link", { name: "AI 설정" }).focus();
  for (const index of [0, 1, 2]) await tabTo(page, stageLinks(page).nth(index));

  await page.keyboard.press("Enter");
  await expect(heading(page, "프로토타입 대화")).toBeVisible();

  await expect(stageLinks(page).nth(2)).toBeFocused();
  await tabTo(page, stageLinks(page).nth(3));
});

test("연 단계를 다시 누른 뒤 다른 길로 열면 초점을 옮기지 않는다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await stageLinks(page).first().click();
  await expect(page).toHaveURL(/\/problem$/);
  await stageLinks(page).first().click();
  await page.getByRole("link", { name: "목록으로" }).click();

  await instanceLinks(page).click();

  await expect(heading(page, "문제인식 대화")).toBeVisible();
  await expect(stageLinks(page).first()).not.toBeFocused();
});

test("AI 와의 대화를 키보드만으로 할 수 있다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await expectStarted(page);
  await stageLinks(page).last().focus();

  await tabTo(page, page.getByRole("log"));
  await tabTo(page, draft(page));
  await page.keyboard.insertText("주말마다요");
  await tabTo(page, sendButton(page));
  await page.keyboard.press("Enter");

  await expectLines(page, [...STARTED, "나주말마다요", `AI${SHORT_ANSWER}`]);
});

test("제안을 키보드만으로 합의로 남길 수 있고, 초점이 그대로 있다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await page.getByRole("log").focus();

  await tabTo(page, proposal(page, "하나"));
  await page.keyboard.press("Enter");

  await expect(agreedLabel(page, "하나")).toBeFocused();
  await expect(agreements(page)).toHaveCount(1);
});

test("합의를 키보드만으로 고치고 버리고 되살릴 수 있다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await sendButton(page).focus();
  const rewrite = buttonOf(agreements(page), "하나", "고치기");
  await tabTo(page, rewrite);
  await page.keyboard.press("Enter");
  await expect(page.getByLabel("합의 문장")).toBeFocused();
  await tabTo(page, page.getByRole("button", { name: "저장" }));
  await tabTo(page, page.getByRole("button", { name: "취소" }));
  await page.keyboard.press("Enter");
  await expect(rewrite).toBeFocused();

  await tabTo(page, buttonOf(agreements(page), "하나", "버리기"));
  await page.keyboard.press("Enter");
  await expect(buttonOf(discarded(page), "하나", "되살리기")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(rewrite).toBeFocused();
});

test("답을 받지 못했을 때 답 다시 받기와 AI 설정 열기를 키보드만으로 누를 수 있다", async ({ page, qara }) => {
  await setScript(qara.server, { failure: { kind: "not_configured" } });
  await openNewInstance(page, qara.web.url);
  const openSettings = page.getByRole("link", { name: "AI 설정 열기" });
  await expect(openSettings).toBeVisible();
  await page.getByRole("log").focus();

  await tabTo(page, openSettings);
  await tabTo(page, page.getByRole("button", { name: "답 다시 받기" }));
  await setScript(qara.server, { chunks: ["받다 만"], failure: { kind: "not_configured" } });
  await page.keyboard.press("Enter");
  await expectCalls(qara.server, 2);
  await expect(openSettings).toBeVisible();
  await expect(page.getByRole("button", { name: "답 다시 받기" })).toBeFocused();
  await setScript(qara.server, { chunks: [SHORT_ANSWER] });
  await page.keyboard.press("Enter");
  await expectStarted(page);
  await tabTo(page, draft(page));
});

test("AI 설정 열기를 키보드로 누르면 AI 설정 화면이 열린다", async ({ page, qara }) => {
  await setScript(qara.server, { failure: { kind: "cli_unavailable" } });
  await openNewInstance(page, qara.web.url);
  await page.getByRole("link", { name: "AI 설정 열기" }).focus();

  await page.keyboard.press("Enter");

  await expect(heading(page, "AI 설정")).toBeVisible();
});

test("단계를 키보드만으로 확정하면 초점이 새로 연 단계로 간다", async ({ page, qara }) => {
  await openWithProposals(page, qara, "하나");
  await agreeTo(page, "하나");
  await buttonOf(agreements(page), "하나", "버리기").focus();

  await tabTo(page, page.getByRole("button", { name: "문제인식 확정하기" }));
  await page.keyboard.press("Enter");

  await expect(heading(page, "문제정의 대화")).toBeVisible();
  await expect(stageLinks(page).nth(1)).toBeFocused();
});

/** 대화에서 Tab 으로 입력창과 보내기를 거쳐 말을 보낸다. */
async function sayByKeyboard(page: Page, body: string): Promise<void> {
  await page.getByRole("log").focus();
  await tabTo(page, draft(page));
  await page.keyboard.insertText(body);
  await tabTo(page, sendButton(page));
  await page.keyboard.press("Enter");
}

test("프로토타입 단계의 입력창, 이름표, 합의 목록을 키보드만으로 오간다", async ({ page, qara }) => {
  await openPrototype(page, qara, "달력 화면");
  await sayByKeyboard(page, "달력이요");
  await expect(proposal(page, "달력 화면")).toBeVisible();

  await page.getByRole("log").focus();
  await tabTo(page, proposal(page, "달력 화면"));
  await page.keyboard.press("Enter");
  await expect(agreedLabel(page, "달력 화면")).toBeFocused();
  // 이름표는 저장을 기다리지 않고 바뀌므로, 목록에 나타난 뒤에 옮겨 간다.
  await expect(agreements(page)).toHaveCount(1);
  await tabTo(page, draft(page));
  await tabTo(page, sendButton(page));
  await tabTo(page, makeButton(page));
  for (const name of ["고치기", "버리기"]) {
    await tabTo(page, buttonOf(agreements(page), "달력 화면", name));
  }
  await page.keyboard.press("Enter");

  await expect(buttonOf(discarded(page), "달력 화면", "되살리기")).toBeFocused();
});

test("프로토타입을 키보드만으로 만들고, 열어 눌러 보고, 돌아올 수 있다", async ({ page, qara }) => {
  await openReadyPrototype(page, qara);
  await setScript(qara.server, { chunks: [documentOf("<button>날짜 고르기</button>")] });
  await sendButton(page).focus();

  await tabTo(page, makeButton(page));
  await page.keyboard.press("Enter");
  // 만드는 버튼은 사라지므로, 다음에 할 일인 여는 버튼이 초점을 받는다.
  await expect(openButton(page, 1)).toBeFocused();
  await page.keyboard.press("Enter");
  const back = page.getByRole("button", { name: "돌아가기" });
  await expect(back).toBeFocused();
  await expect(inside(page).getByRole("button")).toBeVisible();
  await page.keyboard.press("Tab");
  await expect(inside(page).getByRole("button", { name: "날짜 고르기" })).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(back).toBeFocused();
  await page.keyboard.press("Enter");

  await expect(openButton(page, 1)).toBeFocused();
});

test("버전 목록과 보기 창의 버전 고르기를 키보드만으로 오간다", async ({ page, qara }) => {
  await openMadePrototype(page, qara, "<h1>첫 화면</h1>");
  await setScript(qara.server, { chunks: [documentOf("<h1>둘째 화면</h1>")] });
  await sayByKeyboard(page, "키워 주세요");
  await expect(openButton(page, 2)).toBeVisible();

  await tabTo(page, openButton(page, 2));
  await tabTo(page, openButton(page, 1));
  await page.keyboard.press("Enter");
  const back = page.getByRole("button", { name: "돌아가기" });
  await expect(back).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await expect(versionChoice(page, 1)).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(versionChoice(page, 2)).toBeChecked();
  await expect(inside(page).getByRole("heading", { name: "둘째 화면" })).toBeVisible();
  await page.keyboard.press("Escape");

  await expect(openButton(page, 1)).toBeFocused();
});

test("PRD 를 키보드만으로 쓰고 확정하면 초점이 결과 문서로 간다", async ({ page, qara }) => {
  await openReadyPrd(page, qara);
  await setScript(qara.server, { chunks: [prdOf()] });
  await page.getByRole("log").focus();

  await tabTo(page, writeButton(page));
  await page.keyboard.press("Enter");
  await expect(prd(page)).toBeFocused();
  await tabTo(page, page.getByRole("button", { name: "PRD 확정하기" }));
  await page.keyboard.press("Enter");

  await expect(prd(page).getByText("✓ 확정")).toBeVisible();
  await expect(prd(page)).toBeFocused();
});

test("PRD 의 이전 버전을 키보드만으로 골라 읽는다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  await giveFeedback(page, qara, "줄여 주세요", prdAbout("짧은 웹앱을 만든다."));
  await expect(prdVersion(page, 2)).toBeChecked();

  await tabTo(page, prdVersion(page, 2));
  await page.keyboard.press("ArrowDown");

  await expect(prdVersion(page, 1)).toBeChecked();
  await expect(prdVersion(page, 1)).toBeFocused();
  await expect(prd(page)).toContainText(CONCLUSION);
});

test("확정한 PRD 의 내려받기와 대화로 돌아가기를 키보드만으로 누른다", async ({ page, qara }) => {
  await openConfirmedPrd(page, qara);

  for (const button of [downloadPrototypeButton(page), downloadPrdButton(page)]) {
    await tabTo(page, button);
    await Promise.all([page.waitForEvent("download"), page.keyboard.press("Enter")]);
    await expect(button).toBeFocused();
  }
  await tabTo(page, unfoldingButton(page, "대화로 돌아가기"));
  await page.keyboard.press("Space");

  await expect(unfoldingButton(page, "전체 화면으로 보기")).toBeFocused();
  await expect(page.getByLabel("보낼 말")).toBeVisible();
});

test("TRD 의 질문, 분석 버튼, 추천 카드를 키보드만으로 오간다", async ({ page, qara }) => {
  await openReadyTrd(page, qara);
  await setScript(qara.server, { chunks: [answerOf(threeOptions())] });
  await stageLinks(page).last().focus();

  for (const question of ["무엇을 만드나요?", "누가 만드나요?", "얼마나 많이 쓰나요?", "무엇이 가장 중요한가요?"]) {
    await tabTo(page, page.getByLabel(question));
  }
  await tabTo(page, techField(page));
  await tabTo(page, analyzeButton(page));
  await page.keyboard.press("Enter");
  await expect(cards(page)).toHaveCount(3);
  // 분석 버튼은 사라지므로, 나온 카드들의 제목이 초점을 받는다.
  await expect(heading(page, "추천하는 TRD 3종")).toBeFocused();
  await tabToCard(page, "가벼운 안");
  await page.keyboard.press("ArrowDown");

  await expect(page.getByRole("radio", { name: "튼튼한 안" })).toBeChecked();
});
