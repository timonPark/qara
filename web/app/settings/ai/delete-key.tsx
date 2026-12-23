import { type MouseEvent, type ReactNode, useState } from "react";
import type { Failure } from "../../failure";
import { focusField } from "../../form-fields";
import { Button } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import { deleteApiKey } from "./ai-api";
import type { Provider } from "./settings";

type DeleteKeyProps = { readonly provider: Provider; readonly onDeleted: () => void };

/** 저장한 API 키를 지우는 버튼. */
export function DeleteKey(props: DeleteKeyProps): ReactNode {
  const { busy, failure, remove } = useDeletion(props);
  const alert = { title: "키를 지우지 못했어요", retry: "키 지우기를 다시 눌러 주세요." };
  return (
    <>
      <Button onClick={remove} busy={busy}>
        {busy ? "지우는 중" : "키 지우기"}
      </Button>
      {failure && <FailureAlert failure={failure} {...alert} />}
    </>
  );
}

type Deletion = {
  readonly busy: boolean;
  readonly failure: Failure | null;
  readonly remove: (event: MouseEvent<HTMLButtonElement>) => Promise<void>;
};

/** 키를 지운다. */
function useDeletion({ provider, onDeleted }: DeleteKeyProps): Deletion {
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<Failure | null>(null);
  async function remove({ currentTarget }: MouseEvent<HTMLButtonElement>): Promise<void> {
    setBusy(true);
    setFailure(null);
    const found = await deleteApiKey(provider);
    setBusy(false);
    setFailure(found);
    if (found !== null) return;
    if (currentTarget.form) leaveButton(currentTarget.form);
    onDeleted();
  }
  return { busy, failure, remove };
}

/** 버튼이 사라지므로 초점을 키 입력창으로 옮긴다. 폼에는 값이 바뀌었다고 알려 앞서 저장했다는 글을 지운다. */
function leaveButton(form: HTMLFormElement): void {
  focusField(form, "api_key");
  form.dispatchEvent(new Event("input", { bubbles: true }));
}
