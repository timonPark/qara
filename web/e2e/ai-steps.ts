import { expect, type Page } from "@playwright/test";
import type { LocalProcess } from "./local-process";
import { heading, newEmail, signUp } from "./signup-steps";

export const API_KEY = "sk-ant-api03-e2e-0123456789";

/** 가짜 AI 의 대본. 칸의 뜻은 서버의 `Script` 에 있다. */
type Script = {
  readonly chunks?: readonly string[];
  readonly first_delay_ms?: number;
  readonly interval_ms?: number;
  readonly hold?: boolean;
  readonly failure?: { readonly kind: string; readonly detail?: string };
};

/** 가짜 AI 가 받은 호출. */
type Call = {
  readonly method: string;
  readonly model: string | null;
  readonly stopped: boolean;
};

/** 새 계정으로 가입해 AI 설정 화면을 열고, 구독 연결의 상태를 다 읽을 때까지 기다린다. */
export async function openAiSettings(page: Page, webUrl: string): Promise<void> {
  await signUp(page, webUrl, newEmail());
  await page.goto(`${webUrl}/settings/ai`);
  await expect(heading(page, "AI 설정")).toBeVisible();
  await expect(page.getByText("를 찾는 중입니다.")).toHaveCount(0);
}

/** 연결 방식을 고른다. 저장은 하지 않는다. */
export async function chooseMethod(page: Page, name: "구독" | "API"): Promise<void> {
  await page.getByRole("radio", { name }).check();
}

/** 새 계정으로 AI 설정 화면을 열어 API 를 고른다. */
export async function openApiSettings(page: Page, webUrl: string): Promise<void> {
  await openAiSettings(page, webUrl);
  await chooseMethod(page, "API");
}

/** 넣은 값을 저장한다. */
export async function save(page: Page): Promise<void> {
  await page.getByRole("button", { name: "저장", exact: true }).click();
  await expect(page.getByText("저장했습니다.")).toBeVisible();
}

/** API 키를 저장한 AI 설정 화면을 연다. */
export async function openWithKey(page: Page, webUrl: string): Promise<void> {
  await openApiSettings(page, webUrl);
  await page.getByLabel("API 키").fill(API_KEY);
  await save(page);
}

/** 가짜 AI 가 할 답을 정한다. */
export async function setScript(server: LocalProcess, script: Script): Promise<void> {
  const response = await fetch(`${server.url}/test/ai/scripts`, {
    method: "PUT",
    headers: { "content-type": "application/json" },
    body: JSON.stringify([script]),
  });
  expect(response.status).toBe(204);
}

/** 지금 멈춰 있는 답을 이어 가게 한다. 호출이 아직 닿지 않았을 수 있으니 먼저 하나를 받을 때까지 기다린다. */
export async function release(server: LocalProcess): Promise<void> {
  await expect.poll(async () => (await aiCalls(server)).length).toBeGreaterThan(0);
  const response = await fetch(`${server.url}/test/ai/scripts/release`, { method: "POST" });
  expect(response.status).toBe(204);
}

/** 가짜 AI 가 받은 호출들. */
export async function aiCalls(server: LocalProcess): Promise<readonly Call[]> {
  return (await fetch(`${server.url}/test/ai/calls`)).json();
}
