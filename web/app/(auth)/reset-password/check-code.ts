import { checkResetCode } from "../../auth-api";
import type { Failure } from "../../failure";
import { FieldErrors, readField } from "../../form-fields";
import type { Send } from "../../ui/use-submit";

/** 입력창을 고치면 되는 문제. */
type FieldProblem = "code-missing" | "invalid-code";
export type CodeProblem = Failure | FieldProblem;
export type OnChecked = (code: string) => void;

export const CODE_FIELD_ERRORS = new FieldErrors<FieldProblem>({
  "code-missing": { name: "code", message: "메일로 받은 숫자 6자리를 입력해 주세요." },
  "invalid-code": {
    name: "code",
    message:
      "코드가 맞지 않거나 쓸 수 있는 시간이 지났습니다. 다시 확인하거나 새 코드를 받아 주세요.",
  },
});

/** 코드가 맞으면 다음으로 넘어간다. */
export function checkThen(email: string, onChecked: OnChecked): Send<CodeProblem> {
  return async (form) => {
    const code = readField(form, "code");
    const problem = await findProblem(email, code);
    if (problem === null) onChecked(code);
    else CODE_FIELD_ERRORS.focus(form, problem);
    return problem;
  };
}

/** 비워 두었으면 서버에 묻지 않는다. */
async function findProblem(email: string, code: string): Promise<CodeProblem | null> {
  if (code.trim() === "") return "code-missing";
  const result = await checkResetCode({ email, code });
  return result.ok ? null : result.failure;
}
