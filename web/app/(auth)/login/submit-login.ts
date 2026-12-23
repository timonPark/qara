import { type Credentials, logIn } from "../../auth-api";
import type { Failure } from "../../failure";
import { FieldErrors, readField } from "../../form-fields";
import { openFresh } from "../../open-fresh";
import { HOME_PATH } from "../../paths";
import { EMAIL_ERROR } from "../email-error";

/** 비워 둔 입력창. */
type EmptyField = "email-missing" | "password-missing";
type LoginProblem = Failure | EmptyField;

export const LOGIN_FIELD_ERRORS = new FieldErrors<EmptyField>({
  "email-missing": EMAIL_ERROR,
  "password-missing": { name: "password", message: "비밀번호를 입력해 주세요." },
});

/** 로그인하고 첫 화면으로 넘어간다. 비워 둔 입력창이 있으면 보내지 않는다. */
export async function submitLogin(form: HTMLFormElement): Promise<LoginProblem | null> {
  const credentials = { email: readField(form, "email"), password: readField(form, "password") };
  const empty = findEmpty(credentials);
  if (empty) return empty;
  const result = await logIn(credentials);
  if (!result.ok) return result.failure;
  openFresh(HOME_PATH);
  return null;
}

/** 비워 둔 첫 입력창. 형식이 틀린 값은 서버가 틀린 비밀번호와 똑같이 거절한다. */
function findEmpty({ email, password }: Credentials): EmptyField | null {
  if (email === "") return "email-missing";
  return password === "" ? "password-missing" : null;
}
