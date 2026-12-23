import { type Result, sendJson } from "./send-json";

export type Credentials = { readonly email: string; readonly password: string };

/** 이메일과 그 이메일로 받은 코드. */
export type ReceivedCode = { readonly email: string; readonly code: string };

/** 브라우저에서 가입한다. 성공하면 브라우저에 로그인 쿠키가 생긴다. */
export function signUp({ email, password }: Credentials): Promise<Result<Response>> {
  return sendJson("POST", "/api/auth/signup", { email, password });
}

/** 비밀번호를 초기화할 코드를 메일로 보낸다. 가입하지 않은 이메일이어도 성공이다. */
export function sendResetCode(email: string): Promise<Result<Response>> {
  return sendJson("POST", "/api/auth/reset-code", { email });
}

/** 메일로 받은 코드가 맞는지 확인한다. */
export function checkResetCode({ email, code }: ReceivedCode): Promise<Result<Response>> {
  return sendJson("POST", "/api/auth/reset-code/check", { email, code });
}

/** 메일로 받은 코드로 비밀번호를 바꾼다. 성공하면 브라우저에 로그인 쿠키가 생긴다. */
export function resetPassword(
  { email, code }: ReceivedCode,
  newPassword: string,
): Promise<Result<Response>> {
  return sendJson("POST", "/api/auth/reset", { email, code, new_password: newPassword });
}

/** 브라우저에서 로그인한다. 성공하면 브라우저에 로그인 쿠키가 생긴다. */
export function logIn({ email, password }: Credentials): Promise<Result<Response>> {
  return sendJson("POST", "/api/auth/login", { email, password });
}

/** 브라우저에서 로그아웃한다. 성공하면 브라우저의 로그인 쿠키가 없어진다. */
export function logOut(): Promise<Result<Response>> {
  return sendJson("POST", "/api/auth/logout", {});
}
