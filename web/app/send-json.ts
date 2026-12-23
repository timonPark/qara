import { type Failure, readFailure } from "./failure";

export type Result<Value, Reason = Failure> =
  | { readonly ok: true; readonly value: Value }
  | { readonly ok: false; readonly failure: Reason };

/** Next.js 서버에 JSON 을 보낸다. */
export function sendJson(
  method: "POST" | "PUT" | "DELETE",
  path: string,
  content: object,
): Promise<Result<Response>> {
  const headers = { "content-type": "application/json" };
  return call(path, { method, headers, body: JSON.stringify(content) });
}

/** Next.js 서버에서 JSON 을 읽는다. */
export async function getJson<Value>(path: string): Promise<Result<Value>> {
  const result = await call(path, { cache: "no-store" });
  return result.ok ? { ok: true, value: await result.value.json() } : result;
}

/** Next.js 서버를 부른다. Next.js 서버에 닿지 못한 것도 서버에 연결하지 못한 것이다. */
async function call(path: string, init: RequestInit): Promise<Result<Response>> {
  try {
    const response = await fetch(path, init);
    if (response.ok) return { ok: true, value: response };
    return { ok: false, failure: await readFailure(response) };
  } catch {
    return { ok: false, failure: "server-down" };
  }
}
