import { expect } from "@playwright/test";
import { API_KEY, openWithKey } from "./ai-steps";
import { type FakeAnswer, startFakeAxum } from "./fake-axum";
import { test as base } from "./fixtures";
import type { LocalProcess } from "./local-process";
import { expectAlert } from "./signup-steps";

/** 온전히 끝나는 Claude 의 답. */
const SUCCESS = [
  { type: "content_block_delta", index: 0, delta: { type: "text_delta", text: "확인" } },
  { type: "message_delta", delta: { stop_reason: "end_turn" } },
  { type: "message_stop" },
]
  .map((event) => `data: ${JSON.stringify(event)}\n\n`)
  .join("");

type Fixtures = {
  /** 가짜 AI 를 끄고, 이 답을 하는 테스트용 서버를 Claude 대신 부르는 서버로 연결 확인을 누른다. 그 서버를 돌려준다. */
  readonly checkWithClaude: (answer: FakeAnswer) => Promise<LocalProcess>;
};

const test = base.extend<Fixtures>({
  checkWithClaude: async ({ page, qara, startServer }, use) => {
    const stops: (() => void)[] = [];
    await use(async (answer) => {
      // 어느 주소에든 정해 준 답을 하므로 Claude 대신으로도 쓴다.
      const claude = await startFakeAxum(answer);
      stops.push(claude.stop);
      await openWithKey(page, qara.web.url);
      // 저장한 뒤 화면이 새로 받는 것을 마친 다음에 서버를 바꾼다.
      await page.reload();
      await qara.server.stop();
      const env = { QARA_AI: "", QARA_TEST_AI_URL: `http://127.0.0.1:${claude.port}` };
      const server = await startServer(undefined, qara.server.port, env);
      await page.getByRole("button", { name: "연결 확인" }).click();
      return server;
    });
    stops.forEach((stop) => stop());
  },
});

test("Claude 가 답하면 연결됐다고 보인다", async ({ page, checkWithClaude }) => {
  await checkWithClaude({ status: 200, body: SUCCESS });

  await expect(page.getByText("연결됐습니다.")).toBeVisible();
});

test("Claude 의 오류에 키가 있어도 화면과 로그에 나오지 않는다", async ({ page, qara, checkWithClaude }) => {
  const error = { type: "api_error", message: `이상한 오류 ${API_KEY}` };
  const server = await checkWithClaude({ status: 500, body: JSON.stringify({ type: "error", error }) });

  await expectAlert(page, "AI 쪽에서 오류가 났어요", "잠시 뒤 다시");
  expect(await page.content()).not.toContain(API_KEY);
  expect(server.output).toContain("이상한 오류 [API 키]");
  expect(server.output + qara.web.output).not.toContain(API_KEY);
});

test("테스트용 서버의 주소가 이 컴퓨터가 아니면 서버가 켜지지 않는다", async ({ startServer }) => {
  const env = { QARA_TEST_AI_URL: "https://example.com" };
  await expect(startServer(undefined, undefined, env)).rejects.toThrow("QARA_TEST_AI_URL");
});
