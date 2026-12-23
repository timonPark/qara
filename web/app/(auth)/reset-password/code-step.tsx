import type { ReactNode } from "react";
import { type InputField, InputForm } from "../../ui/input-form";
import { CODE_FIELD_ERRORS, checkThen, type OnChecked } from "./check-code";
import { ResendCode } from "./resend-code";

type CodeStepProps = {
  readonly email: string;
  /** 맞았던 코드를 그사이 못 쓰게 되어 돌아왔는가. */
  readonly refused: boolean;
  readonly onChecked: OnChecked;
};

/** 코드 입력창. 나타나면 바로 넣을 수 있게 초점을 받는다. */
const FIELDS: readonly InputField[] = [
  {
    label: "코드",
    name: "code",
    type: "text",
    inputMode: "numeric",
    autoComplete: "one-time-code",
    spellCheck: false,
    autoFocus: true,
    hint: "메일이 보이지 않으면 스팸함도 확인해 주세요.",
  },
];

/** 메일로 받은 코드를 넣는다. */
export function CodeStep({ email, refused, onChecked }: CodeStepProps): ReactNode {
  return (
    <>
      <InputForm
        note={`${email} 로 가입했다면 숫자 6자리 코드가 메일로 갑니다. 10분 안에 넣어 주세요.`}
        fields={FIELDS}
        errors={CODE_FIELD_ERRORS}
        send={checkThen(email, onChecked)}
        initialProblem={refused ? "invalid-code" : undefined}
        submitLabel="확인"
        busyLabel="확인하는 중"
        failureTitle="코드를 확인하지 못했어요"
        retry="확인을 다시 눌러 주세요."
      />
      <ResendCode email={email} />
    </>
  );
}
