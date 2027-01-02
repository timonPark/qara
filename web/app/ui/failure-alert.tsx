import type { ReactNode } from "react";
import { isConnectionProblem } from "../connection-problem";
import type { Failure } from "../failure";
import { Alert } from "./alert";
import { ConnectionAlert } from "./connection-alert";

/** 화면마다 다르지 않은 안내. `todo` 뒤에 다시 해 보는 방법이 이어진다. */
type Guide = { readonly title: string; readonly todo: string };

const GUIDES: Readonly<Partial<Record<Failure, Guide>>> = {
  busy: { title: "다른 창에서 이미 만드는 중이에요", todo: "끝난 뒤" },
  "unknown-answer": { title: "보기에 없는 답이 있어 분석하지 못했어요", todo: "답을 다시 고른 뒤" },
  "mail-not-configured": {
    title: "메일을 보낼 계정이 없어요",
    todo: ".env 에 MAIL_ADDRESS 와 MAIL_APP_PASSWORD 를 넣고 서버를 다시 켠 뒤",
  },
  "mail-down": {
    title: "메일을 보내지 못했어요",
    todo: "인터넷 연결과 .env 의 메일 계정을 확인한 뒤",
  },
  "secret-key-not-configured": {
    title: "API 키를 보관할 비밀 키를 쓸 수 없어요",
    todo: ".env.example 에 적힌 방법으로 .env 의 QARA_SECRET_KEY 를 새로 넣고 서버를 다시 켠 뒤",
  },
};

type FailureAlertProps = {
  readonly failure: Failure;
  readonly title: string;
  /** 다시 해 보는 방법. 예: "가입하기를 다시 눌러 주세요." */
  readonly retry: string;
};

/** 폼을 보내지 못한 이유와 할 일. 넣은 값을 잃지 않게 새로 고치라고 하지 않는다. */
export function FailureAlert({ failure, title, retry }: FailureAlertProps): ReactNode {
  if (isConnectionProblem(failure)) return <ConnectionAlert problem={failure} nextStep={retry} />;
  const guide = GUIDES[failure] ?? { title, todo: "잠시 뒤" };
  return (
    <Alert title={guide.title}>
      <p>
        {guide.todo} {retry}
      </p>
    </Alert>
  );
}
