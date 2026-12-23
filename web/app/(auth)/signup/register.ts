import { signUp } from "../../auth-api";
import type { Failure, InputRefusal } from "../../failure";
import { FieldErrors, readField } from "../../form-fields";
import { openFresh } from "../../open-fresh";
import { HOME_PATH } from "../../paths";
import { EMAIL_ERROR } from "../email-error";
import { NEW_PASSWORD_ERRORS, type NewPasswordProblem } from "../new-password-errors";

/** 입력창을 고치면 되는 문제. */
type FieldProblem = InputRefusal | NewPasswordProblem;
export type SignupProblem = Failure | FieldProblem;

export const SIGNUP_FIELD_ERRORS = new FieldErrors<FieldProblem>({
  "invalid-email": EMAIL_ERROR,
  "email-taken": { name: "email", message: "이미 가입한 이메일입니다. 로그인해 주세요." },
  ...NEW_PASSWORD_ERRORS,
});

/** 가입하고 로그인된 첫 화면으로 넘어간다. 막혔으면 고칠 입력창으로 초점을 옮긴다. */
export async function register(form: HTMLFormElement): Promise<SignupProblem | null> {
  const problem = await findProblem(form);
  if (problem === null) openFresh(HOME_PATH);
  else SIGNUP_FIELD_ERRORS.focus(form, problem);
  return problem;
}

/** 입력창의 값으로 가입한다. 두 비밀번호가 다르면 서버에 보내지 않는다. */
async function findProblem(form: HTMLFormElement): Promise<SignupProblem | null> {
  const credentials = { email: readField(form, "email"), password: readField(form, "password") };
  if (credentials.password !== readField(form, "confirm")) return "passwords-differ";
  const result = await signUp(credentials);
  return result.ok ? null : result.failure;
}
