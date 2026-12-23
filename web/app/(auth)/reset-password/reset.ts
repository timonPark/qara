import { type PasswordReset, type Result, resetPassword } from "../../auth-api";
import type { Failure } from "../../failure";
import { FieldErrors, focusField, readField } from "../../form-fields";
import { EMAIL_ERROR } from "../email-error";
import { NEW_PASSWORD_ERRORS, type NewPasswordProblem } from "../new-password-errors";
import type { PendingLogin } from "../pending-login";

/** 입력창을 고치면 되는 문제. */
type FieldProblem = "email-missing" | "recovery-code-missing" | NewPasswordProblem;
export type ResetProblem = Failure | FieldProblem;

export const RESET_FIELD_ERRORS = new FieldErrors<FieldProblem>({
  "email-missing": EMAIL_ERROR,
  "recovery-code-missing": { name: "recovery-code", message: "복구 코드를 입력해 주세요." },
  ...NEW_PASSWORD_ERRORS,
});

/** 입력창의 값으로 비밀번호를 바꾼다. 화면에서 알 수 있는 문제가 있으면 서버에 보내지 않는다. */
export async function reset(form: HTMLFormElement): Promise<Result<PendingLogin, ResetProblem>> {
  const typed: PasswordReset = {
    email: readField(form, "email"),
    recoveryCode: readField(form, "recovery-code"),
    newPassword: readField(form, "password"),
  };
  const problem = findProblem(typed, readField(form, "confirm"));
  if (problem) return { ok: false, failure: problem };
  const result = await resetPassword(typed);
  if (result.ok) return { ok: true, value: toPendingLogin(typed, result.value) };
  // 어느 쪽이 틀렸든 늘 같은 칸이다. 다시 넣기 쉽게 할 뿐, 틀린 칸을 알리는 것이 아니다.
  if (result.failure === "invalid-credentials") focusField(form, "recovery-code");
  return result;
}

/** 새 비밀번호로 로그인할 계정과 새 복구 코드. */
function toPendingLogin({ email, newPassword }: PasswordReset, recoveryCode: string): PendingLogin {
  return { email, password: newPassword, recoveryCode, reason: "password-changed" };
}

/** 비워 둔 입력창이나 서로 다른 비밀번호. 형식이 틀린 값은 서버가 틀린 값과 똑같이 거절한다. */
function findProblem(typed: PasswordReset, confirm: string): FieldProblem | null {
  if (typed.email === "") return "email-missing";
  if (typed.recoveryCode === "") return "recovery-code-missing";
  return typed.newPassword === confirm ? null : "passwords-differ";
}
