import { type Failure, readFailure } from "./failure";

export type Result<Value, Reason = Failure> =
  | { readonly ok: true; readonly value: Value }
  | { readonly ok: false; readonly failure: Reason };

/** Next.js 서버에 JSON 을 보낸다. Next.js 서버에 닿지 못한 것도 서버에 연결하지 못한 것이다. */
export async function sendJson(
  method: "POST" | "PUT" | "DELETE",
  path: string,
  content: object,
): Promise<Result<Response>> {
  try {
    const headers = { "content-type": "application/json" };
    const response = await fetch(path, { method, headers, body: JSON.stringify(content) });
    if (response.ok) return { ok: true, value: response };
    return { ok: false, failure: await readFailure(response) };
  } catch {
    return { ok: false, failure: "server-down" };
  }
}
