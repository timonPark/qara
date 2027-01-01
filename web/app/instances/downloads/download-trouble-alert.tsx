import type { ReactNode } from "react";
import type { Failure } from "../../failure";
import { Alert } from "../../ui/alert";
import { FailureAlert } from "../../ui/failure-alert";

/** 내려받지 못한 이유와 할 일. 보이는 버튼이 규칙으로 거절됐으면 이 화면이 옛것이다. */
export function DownloadTroubleAlert({ failure }: { readonly failure: Failure }): ReactNode {
  if (failure === "not-ready") {
    return (
      <Alert title="다른 창에서 바뀐 내용이 있어 내려받지 못했어요">
        <p>화면을 새로 고쳐 주세요.</p>
      </Alert>
    );
  }
  const title = "파일을 내려받지 못했어요";
  return <FailureAlert failure={failure} title={title} retry="내려받는 버튼을 다시 눌러 주세요." />;
}
