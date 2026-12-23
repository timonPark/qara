import { type Failure, readFailure } from "./failure";

export type Credentials = { readonly email: string; readonly password: string };

export type Result<Value, Reason = Failure> =
  | { readonly ok: true; readonly value: Value }
  | { readonly ok: false; readonly failure: Reason };

/** 비밀번호를 초기화할 때 넣는 값. */
export type PasswordReset = {
  readonly email: string;
  readonly recoveryCode: string;
  readonly newPassword: string;
};

/** 브라우저에서 가입하고 복구 코드를 받는다. */
export function signUp({ email, password }: Credentials): Promise<Result<string>> {
  return postForRecoveryCode("/api/auth/signup", { email, password });
}

/** 브라우저에서 복구 코드로 비밀번호를 바꾸고 새 복구 코드를 받는다. */
export function resetPassword(reset: PasswordReset): Promise<Result<string>> {
  return postForRecoveryCode("/api/auth/reset", {
    email: reset.email,
    recovery_code: reset.recoveryCode,
    new_password: reset.newPassword,
  });
}

/** 보내고, 답에 있는 복구 코드를 받는다. */
async function postForRecoveryCode(path: string, content: object): Promise<Result<string>> {
  const result = await post(path, content);
  if (!result.ok) return result;
  const recoveryCode = await readRecoveryCode(result.value);
  if (recoveryCode === null) return { ok: false, failure: "unexpected" };
  return { ok: true, value: recoveryCode };
}

/** 답에서 복구 코드를 꺼낸다. 답이 깨졌으면 `null` 이다. */
async function readRecoveryCode(response: Response): Promise<string | null> {
  const body: { readonly recovery_code?: unknown } | null = await response.json().catch(() => null);
  return typeof body?.recovery_code === "string" ? body.recovery_code : null;
}

/** 브라우저에서 로그인한다. 성공하면 브라우저에 로그인 쿠키가 생긴다. */
export function logIn({ email, password }: Credentials): Promise<Result<Response>> {
  return post("/api/auth/login", { email, password });
}

/** 브라우저에서 로그아웃한다. 성공하면 브라우저의 로그인 쿠키가 없어진다. */
export function logOut(): Promise<Result<Response>> {
  return post("/api/auth/logout", {});
}

/** Next.js 서버에 JSON 을 보낸다. Next.js 서버에 닿지 못한 것도 서버에 연결하지 못한 것이다. */
async function post(path: string, content: object): Promise<Result<Response>> {
  try {
    const headers = { "content-type": "application/json" };
    const body = JSON.stringify(content);
    const response = await fetch(path, { method: "POST", headers, body });
    if (response.ok) return { ok: true, value: response };
    return { ok: false, failure: await readFailure(response) };
  } catch {
    return { ok: false, failure: "server-down" };
  }
}
