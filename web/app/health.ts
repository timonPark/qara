import { connection } from "next/server";

export type ConnectionState = "ok" | "db-down" | "server-down";

/** Axum 서버에 물어 서버와 DB 의 연결 상태를 알아낸다. 브라우저가 아니라 Next.js 서버에서 부른다. */
export async function getConnectionState(): Promise<ConnectionState> {
  await connection(); // 빌드할 때가 아니라 화면을 열 때마다 묻는다.
  try {
    const response = await fetch(`http://127.0.0.1:${process.env.SERVER_PORT}/health`, {
      cache: "no-store",
      signal: AbortSignal.timeout(5000),
    });
    if (!response.ok) return "server-down";
    const health: { db: "ok" | "down" } = await response.json();
    return health.db === "ok" ? "ok" : "db-down";
  } catch {
    return "server-down";
  }
}
