import { release, setScript } from "./ai-steps";
import { expectCalls, expectLines, expectStarted, say, STARTED } from "./conversation-steps";
import { test } from "./fixtures";
import { openNewInstance, READING_CLUB } from "./instance-steps";

test("인스턴스를 만들고 넘어오면 불편한 점이 첫 말로 보이고, AI 가 한 번 답한다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);

  await expectStarted(page);
  await expectCalls(qara.server, 1);
});

test("그 뒤에 화면을 열 때는 마지막 말이 내 것이어도 AI 를 부르지 않는다", async ({ page, qara }) => {
  await setScript(qara.server, { failure: { kind: "other" } });
  await openNewInstance(page, qara.web.url);
  await expectCalls(qara.server, 1);

  await page.reload();
  await expectLines(page, [`나${READING_CLUB.why}`]);
  await page.goto(`${page.url()}/problem`);
  await expectLines(page, [`나${READING_CLUB.why}`]);

  // 부른다면 대화를 보여 준 바로 뒤다. 조금 기다린 뒤에도 그대로인지 본다.
  await page.waitForTimeout(300);
  await expectCalls(qara.server, 1);
});

test("말을 보내면 바로 보이고, 답은 끝나기 전에 앞 조각부터 보인다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  await expectStarted(page);
  await setScript(qara.server, { chunks: ["언제 "], hold: true });

  await say(page, "주말마다요");

  await expectLines(page, [...STARTED, "나주말마다요", "AI언제"]);
  await expectCalls(qara.server, 2);
  await release(qara.server);
  await expectLines(page, [...STARTED, "나주말마다요", "AI언제"]);
  await page.reload();
  await expectLines(page, [...STARTED, "나주말마다요", "AI언제"]);
});
