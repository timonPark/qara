import { type ReactNode, useState } from "react";
import { sendResetCode } from "../../auth-api";
import type { Failure } from "../../failure";
import { Button } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import styles from "../../ui/input-form.module.css";

type Resending = "idle" | "sending" | "sent" | { readonly failure: Failure };

/** 메일을 못 받았을 때 새 코드를 보내는 버튼과 그 결과. */
export function ResendCode({ email }: { readonly email: string }): ReactNode {
  const [state, setState] = useState<Resending>("idle");
  async function resend(): Promise<void> {
    if (state === "sending") return;
    setState("sending");
    const result = await sendResetCode(email);
    setState(result.ok ? "sent" : { failure: result.failure });
  }
  return (
    <div className={styles.form}>
      <Button onClick={resend}>코드 다시 보내기</Button>
      <p role="status" className={styles.note}>
        {state === "sending" && "새 코드를 보내는 중입니다."}
        {state === "sent" && "새 코드를 보냈습니다. 앞서 받은 코드는 쓸 수 없습니다."}
      </p>
      {typeof state === "object" && <ResendFailure failure={state.failure} />}
    </div>
  );
}

/** 새 코드를 보내지 못한 이유. */
function ResendFailure({ failure }: { readonly failure: Failure }): ReactNode {
  const retry = "코드 다시 보내기를 눌러 주세요. 앞서 받은 코드는 그대로 쓸 수 있습니다.";
  return <FailureAlert failure={failure} title="코드를 보내지 못했어요" retry={retry} />;
}
