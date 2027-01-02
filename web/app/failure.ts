import type { ConnectionProblem } from "./connection-problem";

/** 넣은 값을 고치면 되는 이유. */
export type InputRefusal = "invalid-email" | "password-too-short" | "email-taken";

/** AI 설정에 넣은 값을 고치면 되는 이유. */
export type AiInputRefusal = "invalid-api-key" | "model-too-long";

/** 새 인스턴스에 넣은 값을 고치면 되는 이유. */
export type InstanceInputRefusal = "name-missing" | "name-too-long" | "first-message-missing";

/** 고친 합의의 문장을 다시 고치면 되는 이유. */
export type AgreementInputRefusal = "agreement-missing" | "agreement-too-long";

/** PRD 를 분석하기 전에 묻는 것의 답을 고치면 되는 이유. */
export type AnswerRefusal = "unknown-answer" | "required-tech-too-long";

/** 단계를 확정할 수 있는 조건이 채워지지 않은 이유. */
export type ConfirmRefusal = "earlier-not-confirmed" | "not-ready";

/** 서버가 요청을 들어주지 못한 이유. */
export type Failure =
  | ConnectionProblem
  | InputRefusal
  | AiInputRefusal
  | InstanceInputRefusal
  | AgreementInputRefusal
  | AnswerRefusal
  | ConfirmRefusal
  | "agreement-discarded"
  | "invalid-credentials"
  | "invalid-code"
  | "mail-not-configured"
  | "mail-down"
  | "secret-key-not-configured"
  | "nothing-to-answer"
  | "busy"
  | "has-versions"
  | "not-logged-in"
  | "unexpected";

/** 화면이 뜻을 아는 서버의 오류 코드. */
type ErrorCode =
  | "server_unavailable"
  | "db_unavailable"
  | "invalid_email"
  | "password_too_short"
  | "email_taken"
  | "invalid_credentials"
  | "invalid_code"
  | "mail_not_configured"
  | "mail_unavailable"
  | "invalid_api_key"
  | "model_too_long"
  | "secret_key_not_configured"
  | "name_missing"
  | "name_too_long"
  | "first_message_missing"
  | "agreement_missing"
  | "agreement_too_long"
  | "agreement_discarded"
  | "unknown_answer"
  | "required_tech_too_long"
  | "nothing_to_answer"
  | "earlier_not_confirmed"
  | "not_ready"
  | "busy"
  | "has_versions"
  | "not_logged_in";

const FAILURES: ReadonlyMap<unknown, Failure> = new Map<ErrorCode, Failure>([
  ["server_unavailable", "server-down"],
  ["db_unavailable", "db-down"],
  ["invalid_email", "invalid-email"],
  ["password_too_short", "password-too-short"],
  ["email_taken", "email-taken"],
  ["invalid_credentials", "invalid-credentials"],
  ["invalid_code", "invalid-code"],
  ["mail_not_configured", "mail-not-configured"],
  ["mail_unavailable", "mail-down"],
  ["invalid_api_key", "invalid-api-key"],
  ["model_too_long", "model-too-long"],
  ["secret_key_not_configured", "secret-key-not-configured"],
  ["name_missing", "name-missing"],
  ["name_too_long", "name-too-long"],
  ["first_message_missing", "first-message-missing"],
  ["agreement_missing", "agreement-missing"],
  ["agreement_too_long", "agreement-too-long"],
  ["agreement_discarded", "agreement-discarded"],
  ["unknown_answer", "unknown-answer"],
  ["required_tech_too_long", "required-tech-too-long"],
  ["nothing_to_answer", "nothing-to-answer"],
  ["earlier_not_confirmed", "earlier-not-confirmed"],
  ["not_ready", "not-ready"],
  ["busy", "busy"],
  ["has_versions", "has-versions"],
  ["not_logged_in", "not-logged-in"],
]);

/** 거절한 답의 본문. 아직 확인하지 않은 값이다. */
type RefusedAnswer = { readonly error?: unknown; readonly reason?: unknown };

/** 거절한 답에서 이유를 읽는다. 단계 확정의 거절은 `reason` 에, 나머지는 `error` 에 있다. 모르는 코드나 읽을 수 없는 답은 `unexpected` 다. */
export async function readFailure(response: Response): Promise<Failure> {
  const body: RefusedAnswer | null = await response.json().catch(() => null);
  return FAILURES.get(body?.error ?? body?.reason) ?? "unexpected";
}
