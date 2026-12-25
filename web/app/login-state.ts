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
  const asked = await ask<{ readonly email: string }>("/auth/me", cookie);
  return asked.kind === "ok" ? { kind: "logged-in", email: asked.value.email } : asked;
}

/** 로그인한 사람에게만 하는 답. 받지 못했으면 그 이유. */
export type Asked<Value> =
  | { readonly kind: "ok"; readonly value: Value }
  | { readonly kind: "logged-out" | UnknownLogin };

/** 화면을 연 사람의 쿠키로 Axum 서버에 묻는다. */
export async function askAsVisitor<Value>(path: string): Promise<Asked<Value>> {
  return ask(path, (await headers()).get("cookie") ?? "");
}

/** 없을 수도 있는 것을 물은 답. */
export type Found<Value> = Asked<Value> | { readonly kind: "not-found" };

/** 화면을 연 사람의 쿠키로, 없을 수도 있는 것을 Axum 서버에서 찾는다. */
export async function findAsVisitor<Value>(path: string): Promise<Found<Value>> {
  return find(path, (await headers()).get("cookie") ?? "");
}

/** 이 쿠키로 Axum 서버에 묻는다. 늘 있어야 하는 주소가 없다고 하면 이유를 모르는 것이다. */
async function ask<Value>(path: string, cookie: string): Promise<Asked<Value>> {
  const found = await find<Value>(path, cookie);
  return found.kind === "not-found" ? { kind: "unknown" } : found;
}

/** 이 쿠키로 Axum 서버에서 찾는다. */
async function find<Value>(path: string, cookie: string): Promise<Found<Value>> {
  try {
    const response = await callAxum(path, { headers: { cookie } });
    if (response.status === 401) return { kind: "logged-out" };
    if (response.status === 404) return { kind: "not-found" };
    if (!response.ok) return { kind: await readProblem(response) };
    return { kind: "ok", value: await response.json() };
  } catch {
    return { kind: "server-down" };
  }
}

/** 거절한 답에서 이유를 읽는다. */
async function readProblem(response: Response): Promise<UnknownLogin> {
  const failure = await readFailure(response);
  return isConnectionProblem(failure) ? failure : "unknown";
}
