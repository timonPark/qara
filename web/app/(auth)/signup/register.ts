import { type Result, signUp } from "../../auth-api";
import type { Failure, InputRefusal } from "../../failure";
import { FieldErrors, readField } from "../../form-fields";
import { EMAIL_ERROR } from "../email-error";
import { NEW_PASSWORD_ERRORS, type NewPasswordProblem } from "../new-password-errors";
import type { PendingLogin } from "../pending-login";

/** 입력창을 고치면 되는 문제. */
type FieldProblem = InputRefusal | NewPasswordProblem;
export type SignupProblem = Failure | FieldProblem;

export const SIGNUP_FIELD_ERRORS = new FieldErrors<FieldProblem>({
  "invalid-email": EMAIL_ERROR,
  "email-taken": { name: "email", message: "이미 가입한 이메일입니다. 로그인해 주세요." },
  ...NEW_PASSWORD_ERRORS,
});

/** 입력창의 값으로 가입한다. 두 비밀번호가 다르면 서버에 보내지 않는다. */
export async function register(form: HTMLFormElement): Promise<Result<PendingLogin, SignupProblem>> {
  const credentials = { email: readField(form, "email"), password: readField(form, "password") };
  if (credentials.password !== readField(form, "confirm")) {
    return { ok: false, failure: "passwords-differ" };
  }
  const result = await signUp(credentials);
  if (!result.ok) return result;
  return { ok: true, value: { ...credentials, recoveryCode: result.value, reason: "signed-up" } };
}
