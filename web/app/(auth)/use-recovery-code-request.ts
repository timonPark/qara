import { useRouter } from "next/navigation";
import type { Result } from "../auth-api";
import type { FieldErrors } from "../form-fields";
import { RECOVERY_CODE_PATH } from "../paths";
import type { Send } from "../ui/use-submit";
import { type PendingLogin, usePendingLogin } from "./pending-login";

/** 폼의 값을 보내고 복구 코드를 받는 일. */
type RecoveryCodeRequest<Problem> = (
  form: HTMLFormElement,
) => Promise<Result<PendingLogin, Problem>>;

/** 복구 코드를 받아 그 화면으로 넘어간다. 막혔으면 고칠 입력창으로 초점을 옮긴다. */
export function useRecoveryCodeRequest<Problem extends string>(
  request: RecoveryCodeRequest<Problem>,
  fieldErrors: FieldErrors<string>,
): Send<Problem> {
  const router = useRouter();
  const { setPending } = usePendingLogin();
  return async (form) => {
    const result = await request(form);
    if (!result.ok) {
      fieldErrors.focus(form, result.failure);
      return result.failure;
    }
    setPending(result.value);
    router.replace(RECOVERY_CODE_PATH);
    return null;
  };
}
