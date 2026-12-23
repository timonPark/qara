import type { Failure } from "./failure";

/** 연결하지 못한 곳. */
export type ConnectionProblem = "server-down" | "db-down";

/** 연결하지 못해 생긴 문제인가. */
export function isConnectionProblem(problem: Failure): problem is ConnectionProblem {
  return problem === "server-down" || problem === "db-down";
}
