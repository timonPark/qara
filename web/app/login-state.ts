import { headers } from "next/headers";
import { callAxum } from "./axum";
import { getConnectionState } from "./connection";
import { type ConnectionProblem, isConnectionProblem } from "./connection-problem";
import { readFailure } from "./failure";

/** 로그인했는지 알지 못한 이유. */
export type UnknownLogin = "unknown" | ConnectionProblem;

export type LoginState =
  | { readonly kind: "logged-in"; readonly email: string }
  | { readonly kind: "logged-out" | UnknownLogin };

/** 화면을 연 사람이 로그인했는지. 연결하지 못한 것을 로그인하지 않은 것으로 보지 않는다. */
export async function getLoginState(): Promise<LoginState> {
  const cookie = (await headers()).get("cookie") ?? "";
  // 쿠키가 없는 요청은 DB 를 보지 않고 거절되므로, DB 연결은 따로 먼저 묻는다.
  const connection = await getConnectionState();
  return connection === "ok" ? askWhoLoggedIn(cookie) : { kind: connection };
}

/** Axum 서버에 쿠키의 주인을 묻는다. */
async function askWhoLoggedIn(cookie: string): Promise<LoginState> {
  try {
    const response = await callAxum("/auth/me", { headers: { cookie } });
    if (response.status === 401) return { kind: "logged-out" };
    if (!response.ok) return { kind: await readProblem(response) };
    const { email }: { readonly email: string } = await response.json();
    return { kind: "logged-in", email };
  } catch {
    return { kind: "server-down" };
  }
}

/** 거절한 답에서 이유를 읽는다. */
async function readProblem(response: Response): Promise<UnknownLogin> {
  const failure = await readFailure(response);
  return isConnectionProblem(failure) ? failure : "unknown";
}
