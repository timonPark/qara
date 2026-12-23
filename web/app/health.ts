import { connection } from "next/server";
import { callServer } from "./call-server";

export type ConnectionProblem = "db-down" | "server-down";
export type ConnectionState = "ok" | ConnectionProblem;

/** Axum 서버에 물어 서버와 DB 의 연결 상태를 알아낸다. 브라우저가 아니라 Next.js 서버에서 부른다. */
export async function getConnectionState(): Promise<ConnectionState> {
  await connection(); // 빌드할 때가 아니라 화면을 열 때마다 묻는다.
  try {
    const response = await callServer("/health");
    if (!response.ok) return "server-down";
    const health: { db: "ok" | "down" } = await response.json();
    return health.db === "ok" ? "ok" : "db-down";
  } catch {
    return "server-down";
  }
}
