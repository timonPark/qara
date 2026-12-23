import { useRouter } from "next/navigation";
import { type Result, signUp } from "../../auth-api";
import type { Failure, InputRefusal } from "../../failure";
import type { Send } from "../../ui/use-submit";
import { type PendingLogin, RECOVERY_CODE_PATH, usePendingLogin } from "../pending-login";

export type FieldName = "email" | "password" | "confirm";

/** 입력창을 고치면 되는 문제. */
type FieldProblem = InputRefusal | "passwords-differ";
export type SignupProblem = Failure | FieldProblem;

/** 어느 입력창을 어떻게 고치면 되는지. */
type FieldError = { readonly name: FieldName; readonly message: string };

const FIELD_ERRORS: Readonly<Record<FieldProblem, FieldError>> = {
  "invalid-email": {
    name: "email",
    message: "이메일 주소를 확인해 주세요. 예: name@example.com",
  },
  "email-taken": { name: "email", message: "이미 가입한 이메일입니다. 다른 이메일을 넣어 주세요." },
  "password-too-short": {
    name: "password",
    message: "비밀번호를 8자 이상으로 정해 주세요.",
  },
  "passwords-differ": { name: "confirm", message: "두 비밀번호가 서로 다릅니다." },
};

/** 입력창을 고치면 되는 문제인가. 아니면 알림으로 알린다. */
export function isFieldProblem(problem: SignupProblem): problem is FieldProblem {
  return problem in FIELD_ERRORS;
}

/** 이 입력창에 보일 오류. */
export function fieldErrorOf(name: FieldName, problem: SignupProblem | null): string | undefined {
  if (problem === null || !isFieldProblem(problem)) return undefined;
  const error = FIELD_ERRORS[problem];
  return error.name === name ? error.message : undefined;
}

/** 가입하고 복구 코드 화면으로 넘어간다. 막혔으면 고칠 입력창으로 초점을 옮긴다. */
export function useSignup(): Send<SignupProblem> {
  const router = useRouter();
  const { setPending } = usePendingLogin();
  return async (form) => {
    const result = await register(form);
    if (!result.ok) {
      focusProblem(form, result.failure);
      return result.failure;
    }
    setPending(result.value);
    router.replace(RECOVERY_CODE_PATH);
    return null;
  };
}

/** 입력창의 값으로 가입한다. 두 비밀번호가 다르면 서버에 보내지 않는다. */
async function register(form: HTMLFormElement): Promise<Result<PendingLogin, SignupProblem>> {
  const credentials = { email: readField(form, "email"), password: readField(form, "password") };
  if (credentials.password !== readField(form, "confirm")) {
    return { ok: false, failure: "passwords-differ" };
  }
  const result = await signUp(credentials);
  return result.ok ? { ok: true, value: { ...credentials, recoveryCode: result.value } } : result;
}

/** 입력창에 넣은 값. */
function readField(form: HTMLFormElement, name: FieldName): string {
  return String(new FormData(form).get(name) ?? "");
}

/** 고칠 입력창이 있으면 초점을 옮긴다. */
function focusProblem(form: HTMLFormElement, problem: SignupProblem): void {
  if (!isFieldProblem(problem)) return;
  form.querySelector<HTMLInputElement>(`[name=${FIELD_ERRORS[problem].name}]`)?.focus();
}
