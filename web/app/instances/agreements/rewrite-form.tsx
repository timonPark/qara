import type { ReactNode } from "react";
import type { AgreementInputRefusal, Failure } from "../../failure";
import { FieldErrors, readField } from "../../form-fields";
import { Alert } from "../../ui/alert";
import { Button } from "../../ui/button";
import { InputForm, type OwnAlert } from "../../ui/input-form";

/** 입력창을 고치면 되는 문제와 안내. */
const REWRITE_ERRORS = new FieldErrors<AgreementInputRefusal>({
  "agreement-missing": { name: "agreement", message: "합의 문장을 적어 주세요." },
  "agreement-too-long": {
    name: "agreement",
    message: "합의 문장을 500자 이하로 줄여 주세요.",
  },
});

/** 다른 창에서 버린 합의라 고치지 못한 것. 다시 눌러서는 풀리지 않는다. */
const DISCARDED_ELSEWHERE: OwnAlert = {
  problem: "agreement-discarded",
  focus: "agreement",
  alert: (
    <Alert title="다른 창에서 버린 합의예요">
      <p>고칠 문장을 복사해 두고, 화면을 새로 고쳐 되살린 뒤 고쳐 주세요.</p>
    </Alert>
  ),
};

/** 폼의 문구와 안내. */
const GUIDES = {
  errors: REWRITE_ERRORS,
  ownAlert: DISCARDED_ELSEWHERE,
  submitKind: "plain",
  submitLabel: "저장",
  busyLabel: "저장하는 중",
  failureTitle: "합의를 고치지 못했어요",
  retry: "저장을 다시 눌러 주세요.",
} as const;

type RewriteFormProps = {
  /** 고치기 전의 문장. */
  readonly sentence: string;
  /** 고친 문장을 저장한다. 막혔으면 이유를 돌려준다. */
  readonly save: (body: string) => Promise<Failure | null>;
  /** 저장했거나 그만뒀다. */
  readonly close: () => void;
};

/** 합의의 문장을 고치는 폼. */
export function RewriteForm({ sentence, save, close }: RewriteFormProps): ReactNode {
  async function send(form: HTMLFormElement): Promise<Failure | null> {
    const found = await save(readField(form, "agreement"));
    if (found === null) close();
    return found;
  }
  return (
    <InputForm
      fields={[{ ...FIELD, defaultValue: sentence }]}
      send={send}
      besideSubmit={<Button onClick={close}>취소</Button>}
      {...GUIDES}
    />
  );
}

const FIELD = {
  label: "합의 문장",
  name: "agreement",
  type: "multiline",
  autoComplete: "off",
  autoFocus: true,
  hint: "500자 이하. 줄을 바꾸면 빈칸으로 바뀝니다.",
} as const;
