import { useRouter } from "next/navigation";
import { type Credentials, logIn } from "../../auth-api";
import type { Failure } from "../../failure";
import type { Send } from "../../ui/use-submit";

export type StartProblem = Failure | "not-kept";

/** 보관했다는 확인란의 이름. */
export const KEPT = "kept";

/** 보관했다는 확인란. */
function keptCheckbox(form: HTMLFormElement): HTMLInputElement | null {
  return form.querySelector<HTMLInputElement>(`[name=${KEPT}]`);
}

/** 보관했다고 표시했으면 로그인하고 첫 화면으로 넘어간다. 아니면 확인란으로 초점을 옮긴다. */
export function useStart(credentials: Credentials): Send<StartProblem> {
  const router = useRouter();
  return async (form) => {
    const checkbox = keptCheckbox(form);
    if (!checkbox?.checked) {
      checkbox?.focus();
      return "not-kept";
    }
    const result = await logIn(credentials);
    if (!result.ok) return result.failure;
    router.replace("/");
    return null;
  };
}
