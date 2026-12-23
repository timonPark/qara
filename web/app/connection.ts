import { connection } from "next/server";
import { callAxum } from "./axum";
import type { ConnectionProblem } from "./connection-problem";

export type ConnectionState = "ok" | ConnectionProblem;

/** `GET /health` 의 답 가운데 쓰는 칸. */
type Health = { readonly db: "ok" | "down" };

/** Axum 서버에 연결 상태를 묻는다. 빌드할 때가 아니라 화면을 열 때마다 묻는다. */
export async function getConnectionState(): Promise<ConnectionState> {
  await connection();
  try {
    const response = await callAxum("/health");
    if (!response.ok) return "server-down";
    const { db }: Health = await response.json();
    return db === "ok" ? "ok" : "db-down";
  } catch {
    return "server-down";
  }
}
