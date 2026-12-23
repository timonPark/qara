import type { ConnectionProblem } from "./connection-problem";

/** 넣은 값을 고치면 되는 이유. */
export type InputRefusal = "invalid-email" | "password-too-short" | "email-taken";

/** 서버가 요청을 들어주지 못한 이유. */
export type Failure = ConnectionProblem | InputRefusal | "invalid-credentials" | "unexpected";

/** 화면이 뜻을 아는 서버의 오류 코드. */
type ErrorCode =
  | "server_unavailable"
  | "db_unavailable"
  | "invalid_email"
  | "password_too_short"
  | "email_taken"
  | "invalid_credentials";

const FAILURES: ReadonlyMap<unknown, Failure> = new Map<ErrorCode, Failure>([
  ["server_unavailable", "server-down"],
  ["db_unavailable", "db-down"],
  ["invalid_email", "invalid-email"],
  ["password_too_short", "password-too-short"],
  ["email_taken", "email-taken"],
  ["invalid_credentials", "invalid-credentials"],
]);

/** 거절한 답에서 이유를 읽는다. 모르는 코드나 읽을 수 없는 답은 `unexpected` 다. */
export async function readFailure(response: Response): Promise<Failure> {
  const body: { readonly error?: unknown } | null = await response.json().catch(() => null);
  return FAILURES.get(body?.error) ?? "unexpected";
}
