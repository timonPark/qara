import { type Failure, readFailure } from "./failure";
import { openFresh } from "./open-fresh";
import { LOGIN_PATH } from "./paths";

export type Result<Value, Reason = Failure> =
  | { readonly ok: true; readonly value: Value }
  | { readonly ok: false; readonly failure: Reason };

/**
 * Next.js 서버에 JSON 을 보낸다. `signal` 로 끊으면 `server-down` 으로 돌아오므로, 부른 쪽이 끊었는지 먼저 본다.
 */
export function sendJson(
  method: "POST" | "PUT" | "PATCH" | "DELETE",
  path: string,
  content: object,
  signal?: AbortSignal,
): Promise<Result<Response>> {
  const headers = { "content-type": "application/json" };
  return call(path, { method, headers, body: JSON.stringify(content), signal });
}

/** Next.js 서버에 JSON 을 보내고, 답으로 온 JSON 을 읽는다. */
export async function exchangeJson<Value>(
  method: "POST" | "PATCH",
  path: string,
  content: object,
): Promise<Result<Value>> {
  const answer = await sendJson(method, path, content);
  return answer.ok ? readJson(answer.value) : answer;
}

/** Next.js 서버에서 JSON 을 읽는다. */
export async function getJson<Value>(path: string): Promise<Result<Value>> {
  const answer = await call(path, { cache: "no-store" });
  return answer.ok ? readJson(answer.value) : answer;
}

/** 답의 JSON 을 읽는다. 답이 도중에 끊긴 것도 서버에 연결하지 못한 것이다. 보낸 일은 이미 끝났을 수 있다. */
export async function readJson<Value>(answer: Response): Promise<Result<Value>> {
  try {
    return { ok: true, value: await answer.json() };
  } catch {
    return { ok: false, failure: "server-down" };
  }
}

/**
 * Next.js 서버를 부른다. 브라우저의 모든 호출이 여기를 지난다. 그사이 로그아웃됐으면 로그인 화면을 연다.
 * Next.js 서버에 닿지 못한 것도 서버에 연결하지 못한 것이다.
 */
async function call(path: string, init: RequestInit): Promise<Result<Response>> {
  try {
    const response = await fetch(path, init);
    if (response.ok) return { ok: true, value: response };
    const failure = await readFailure(response);
    if (failure === "not-logged-in") openFresh(LOGIN_PATH);
    return { ok: false, failure };
  } catch {
    return { ok: false, failure: "server-down" };
  }
}
