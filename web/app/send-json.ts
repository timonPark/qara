import { type Failure, readFailure } from "./failure";
import { openFresh } from "./open-fresh";
import { LOGIN_PATH } from "./paths";

export type Result<Value, Reason = Failure> =
  | { readonly ok: true; readonly value: Value }
  | { readonly ok: false; readonly failure: Reason };

/** 받은 파일의 이름과 내용. */
export type ReceivedFile = { readonly name: string; readonly content: Blob };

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

/** Next.js 서버에서 읽는다. `signal` 로 끊으면 `server-down` 으로 돌아오므로, 부른 쪽이 끊었는지 먼저 본다. */
export function getAnswer(path: string, signal?: AbortSignal): Promise<Result<Response>> {
  return call(path, { cache: "no-store", signal });
}

/** Next.js 서버에서 JSON 을 읽는다. */
export async function getJson<Value>(path: string): Promise<Result<Value>> {
  const answer = await getAnswer(path);
  return answer.ok ? readJson(answer.value) : answer;
}

/** Next.js 서버에서 파일을 받는다. 답이 도중에 끊긴 것도 서버에 연결하지 못한 것이다. */
export async function getFile(path: string): Promise<Result<ReceivedFile>> {
  const answer = await call(path, { cache: "no-store" });
  if (!answer.ok) return answer;
  const name = fileNameIn(answer.value.headers.get("content-disposition") ?? "");
  if (name === null) return { ok: false, failure: "unexpected" };
  try {
    return { ok: true, value: { name, content: await answer.value.blob() } };
  } catch {
    return { ok: false, failure: "server-down" };
  }
}

/** 서버가 정한 파일 이름. 없으면 파일로 받으라는 답이 아니다. */
function fileNameIn(disposition: string): string | null {
  const encoded = /^attachment; filename\*=UTF-8''(\S+)$/.exec(disposition)?.[1];
  return encoded === undefined ? null : decodeURIComponent(encoded);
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
