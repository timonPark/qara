import { type Failure, readFailure } from "./failure";

export type Credentials = { readonly email: string; readonly password: string };

export type Result<Value, Reason = Failure> =
  | { readonly ok: true; readonly value: Value }
  | { readonly ok: false; readonly failure: Reason };

/** 이메일과 그 이메일로 받은 코드. */
export type ReceivedCode = { readonly email: string; readonly code: string };

/** 브라우저에서 가입한다. 성공하면 브라우저에 로그인 쿠키가 생긴다. */
export function signUp({ email, password }: Credentials): Promise<Result<Response>> {
  return post("/api/auth/signup", { email, password });
}

/** 비밀번호를 초기화할 코드를 메일로 보낸다. 가입하지 않은 이메일이어도 성공이다. */
export function sendResetCode(email: string): Promise<Result<Response>> {
  return post("/api/auth/reset-code", { email });
}

/** 메일로 받은 코드가 맞는지 확인한다. */
export function checkResetCode({ email, code }: ReceivedCode): Promise<Result<Response>> {
  return post("/api/auth/reset-code/check", { email, code });
}

/** 메일로 받은 코드로 비밀번호를 바꾼다. 성공하면 브라우저에 로그인 쿠키가 생긴다. */
export function resetPassword(
  { email, code }: ReceivedCode,
  newPassword: string,
): Promise<Result<Response>> {
  return post("/api/auth/reset", { email, code, new_password: newPassword });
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
