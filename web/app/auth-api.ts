import type { ConnectionProblem } from "./health";

export type Credentials = { email: string; password: string };

/** `problem` 은 연결하지 못한 것, `error` 는 서버가 거절한 이유의 코드다. */
export type Failure = { ok: false; problem: ConnectionProblem } | { ok: false; error: string };
export type Result<T> = { ok: true; value: T } | Failure;

/** 브라우저에서 부른다. */
export async function signUp(credentials: Credentials): Promise<Result<{ recoveryCode: string }>> {
  const result = await post("/api/auth/signup", credentials);
  if (!result.ok) return result;
  const { recovery_code: recoveryCode }: { recovery_code: string } = await result.value.json();
  return { ok: true, value: { recoveryCode } };
}

/** 브라우저에서 부른다. 성공하면 브라우저에 로그인 쿠키가 생긴다. */
export async function logIn(credentials: Credentials): Promise<Result<null>> {
  const result = await post("/api/auth/login", credentials);
  return result.ok ? { ok: true, value: null } : result;
}

async function post(path: string, body: Credentials): Promise<Result<Response>> {
  let response: Response;
  try {
    response = await fetch(path, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(body),
    });
  } catch {
    return { ok: false, problem: "server-down" };
  }
  if (response.ok) return { ok: true, value: response };
  const { error }: { error?: string } = await response.json().catch(() => ({}));
  if (error === "server_unavailable") return { ok: false, problem: "server-down" };
  if (error === "db_unavailable") return { ok: false, problem: "db-down" };
  return { ok: false, error: error ?? "unknown" };
}
