import { expect, type Page } from "@playwright/test";
import { aiCalls, API_KEY, openAiSettings, openApiSettings, openWithKey, release, save, setScript } from "./ai-steps";
import { test } from "./fixtures";
import { expectAlert, heading } from "./signup-steps";

/** 연결 확인을 누른다. */
async function check(page: Page): Promise<void> {
  await page.getByRole("button", { name: "연결 확인" }).click();
}

test("연결 확인은 도는 중임을 보이고, 되면 연결됐다고 알리며, 한 번만 부른다", async ({ page, qara }) => {
  await openWithKey(page, qara.web.url);
  await setScript(qara.server, { chunks: ["하나"], hold: true });

  await check(page);
  const busy = page.getByRole("button", { name: "확인하는 중" });
  await expect(busy).toHaveAttribute("aria-disabled", "true");
  await expect(page.getByRole("status").getByText("AI 의 답을 기다리는 중입니다.")).toBeVisible();
  await busy.click({ force: true });
  await release(qara.server);

  await expect(page.getByRole("status").getByText("연결됐습니다.")).toBeVisible();
  expect(await aiCalls(qara.server)).toHaveLength(1);
});

test("저장하지 않은 값이 있으면 보내지 않고 먼저 저장하라고 알려 준다", async ({ page, qara }) => {
  await openWithKey(page, qara.web.url);
  for (const label of ["모델 이름", "API 키"]) {
    await page.getByLabel(label).fill("아직 저장하지 않음");
    await check(page);
    await expectAlert(page, "저장하지 않은 값이 있어요", "저장을 먼저 누른 뒤");
    await page.getByLabel(label).fill("");
  }
  expect(await aiCalls(qara.server)).toEqual([]);

  await check(page);
  await expect(page.getByText("연결됐습니다.")).toBeVisible();
});

test("설정을 다시 저장하면 앞서 확인한 결과는 사라진다", async ({ page, qara }) => {
  await openWithKey(page, qara.web.url);
  await check(page);
  await expect(page.getByText("연결됐습니다.")).toBeVisible();

  await page.getByLabel("모델 이름").fill("other-model");
  await save(page);

  await expect(page.getByText("연결됐습니다.")).toHaveCount(0);
});

test("API 로 저장하고 키를 넣지 않았으면 AI 를 부르지 않고 키를 넣으라고 알려 준다", async ({ page, qara }) => {
  await openApiSettings(page, qara.web.url);
  await save(page);

  await check(page);

  await expectAlert(page, "저장된 API 키가 없어요", "API 키를 넣고 저장한 뒤");
  expect(await aiCalls(qara.server)).toEqual([]);
});

test("비밀 키가 바뀌면 죽지 않고 키를 다시 넣으라고 알려 준다", async ({ page, qara, startServer }) => {
  await openWithKey(page, qara.web.url);
  await page.reload();
  await qara.server.stop();
  const otherKey = Buffer.alloc(32, "b").toString("base64");
  await startServer(undefined, qara.server.port, { QARA_SECRET_KEY: otherKey });

  await check(page);
  await expectAlert(page, "저장된 API 키를 읽지 못했어요", "API 키를 다시 넣고");

  await page.getByLabel("API 키").fill(API_KEY);
  await save(page);
  await check(page);
  await expect(page.getByText("연결됐습니다.")).toBeVisible();
});

/** 연결 확인의 답을 이 글로 바꾼다. */
async function answerCheckWith(page: Page, body: string): Promise<void> {
  await page.route("**/api/ai/check", (route) =>
    route.fulfill({ contentType: "text/event-stream", body }),
  );
}

for (const { kind, detail = null, title, todo } of [
  { kind: "not_configured", title: "AI 연결에 필요한 값이 맞지 않아요", todo: "저장한 뒤 다시" },
  { kind: "cli_unavailable", title: "AI 프로그램을 실행하지 못했어요", todo: "로그인돼 있는지" },
  { kind: "rate_limited", title: "AI 의 사용 한도에 걸렸어요", todo: "잠시 뒤 다시" },
  { kind: "truncated", title: "답이 끝까지 오지 않았어요", todo: "다시 해 주세요" },
  { kind: "other", title: "AI 의 답을 받지 못했어요", todo: "다시 해 주세요" },
  { kind: "not_configured", detail: "no_model", title: "모델 이름이 없어요", todo: "모델 이름을 넣고" },
  { kind: "not_configured", detail: "no_base_url", title: "서버 주소가 없어요", todo: "서버 주소를 넣고" },
  { kind: "not_configured", detail: "api_key_rejected", title: "API 키를 받지 않았어요", todo: "API 키를 확인해" },
  { kind: "not_configured", detail: "unknown_model", title: "모르는 모델 이름이에요", todo: "모델 이름을 고치고" },
  { kind: "not_configured", detail: "model_rejects_settings", title: "보내는 설정을 받지 않아요", todo: "모델 이름을 확인하고" },
  { kind: "other", detail: "unreachable", title: "AI 에 연결하지 못했어요", todo: "인터넷 연결을 확인하고" },
  { kind: "other", detail: "provider_error", title: "AI 쪽에서 오류가 났어요", todo: "잠시 뒤 다시" },
  { kind: "other", detail: "input_too_long", title: "보낸 글이 너무 길어요", todo: "글을 줄이거나" },
  { kind: "other", detail: "adapter_missing", title: "아직 쓸 수 없는 연결이에요", todo: "골라 주세요" },
  { kind: "other", detail: "timeout", title: "한동안 답하지 않았어요", todo: "잠시 뒤 다시" },
  { kind: "rate_limited", detail: "모르는 원인", title: "AI 의 사용 한도에 걸렸어요", todo: "잠시 뒤" },
  { kind: "모르는 종류", title: "AI 의 답을 받지 못했어요", todo: "다시 해 주세요" },
]) {
  test(`${kind} (${detail}) 실패면 할 일을 알려 준다`, async ({ page, qara }) => {
    await openAiSettings(page, qara.web.url);
    const data = JSON.stringify({ kind, detail });
    await answerCheckWith(page, `event: failed\ndata: ${data}\n\n`);

    await check(page);

    await expectAlert(page, title, todo);
    await expect(page.getByRole("main")).not.toContainText(kind);
    if (detail) await expect(page.getByRole("main")).not.toContainText(detail);
  });
}

test("끝을 알리지 않고 끊기면 연결된 것으로 보지 않는다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  await answerCheckWith(page, 'event: chunk\ndata: {"text":"하나"}\n\n');

  await check(page);

  await expectAlert(page, "AI 의 답을 받지 못했어요");
  await expect(page.getByText("연결됐습니다.")).toHaveCount(0);
});

test("서버에 연결하지 못하면 켜는 방법을 알려 준다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  await qara.server.stop();

  await check(page);

  await expectAlert(page, "서버에 연결하지 못했어요", "연결 확인을 다시 눌러 주세요");
});

test("그사이 로그아웃됐으면 연결 확인을 누를 때 로그인 화면이 나온다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  await page.context().clearCookies();

  await check(page);

  await expect(heading(page, "로그인")).toBeVisible();
});

test("확인하는 도중에 화면을 벗어나면 서버가 AI 호출을 멈춘다", async ({ page, qara }) => {
  await openWithKey(page, qara.web.url);
  await setScript(qara.server, { chunks: ["하나"], hold: true });
  await check(page);
  const stopped = async (): Promise<readonly boolean[]> =>
    (await aiCalls(qara.server)).map((call) => call.stopped);
  await expect.poll(stopped).toEqual([false]);

  await page.getByRole("link", { name: "돌아가기" }).click();

  await expect.poll(stopped).toEqual([true]);
});

test("답의 조각은 모이지 않고 오는 대로 브라우저에 닿는다", async ({ page, qara }) => {
  await openWithKey(page, qara.web.url);
  await setScript(qara.server, { chunks: ["하나", "둘"], interval_ms: 500 });

  const arrivals = await page.evaluate(async () => {
    const response = await fetch("/api/ai/check", { method: "POST" });
    const reader = response.body!.pipeThrough(new TextDecoderStream()).getReader();
    const seen: { readonly at: number; readonly text: string }[] = [];
    for (let read = await reader.read(); !read.done; read = await reader.read()) {
      seen.push({ at: performance.now(), text: read.value });
    }
    return { type: response.headers.get("content-type"), seen };
  });

  expect(arrivals.type).toBe("text/event-stream");
  const arrivedAt = (text: string): number =>
    arrivals.seen.find((part) => part.text.includes(text))?.at ?? Number.NaN;
  // 조각 하나와 끝 사이에는 간격이 둘 있다. 도착이 조금 흔들려도 되게 넉넉히 본다.
  expect(arrivedAt("event: done") - arrivedAt("하나")).toBeGreaterThan(800);
});
