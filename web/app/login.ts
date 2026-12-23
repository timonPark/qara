import { headers } from "next/headers";
import { type ConnectionProblem, getConnectionState } from "./health";
import { callServer } from "./call-server";

export type Login =
  | { state: "logged-in"; email: string }
  | { state: "logged-out" }
  | { state: ConnectionProblem }
  | { state: "failed" };

/** 이 화면을 연 사람이 누구인지 알아낸다. 연결하지 못한 것을 로그인하지 않은 것으로 보지 않는다. */
export async function getLogin(): Promise<Login> {
  const cookie = (await headers()).get("cookie") ?? "";
  const connection = await getConnectionState();
  if (connection !== "ok") return { state: connection };
  try {
    const response = await callServer("/auth/me", { headers: { cookie } });
    if (response.status === 401) return { state: "logged-out" };
    if (response.status === 503) return { state: "db-down" };
    if (!response.ok) return { state: "failed" };
    const { email }: { email: string } = await response.json();
    return { state: "logged-in", email };
  } catch {
    return { state: "server-down" };
  }
}
