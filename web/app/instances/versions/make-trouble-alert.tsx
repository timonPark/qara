import type { ReactNode } from "react";
import type { Failure } from "../../failure";
import { Alert } from "../../ui/alert";
import { FailureAlert } from "../../ui/failure-alert";
import type { FailureGuide, OwnGuides } from "../../ui/failure-guides";
import { TaskFailureAlert } from "../../ui/task-failure-alert";
import type { MakeTrouble } from "./use-making";

/** 켜진 버튼이 시작할 조건이 안 된다고 거절됐을 때 할 일. 이 화면이 옛것이다. */
export const STALE_SCREEN = "다른 창에서 바뀐 내용이 있습니다. 화면을 새로 고쳐 주세요.";

/** 만들지 못했을 때 결과물마다 다른 글. */
export type TroubleWords = {
  /** 만들 때는 할 일이 다른 실패의 안내. */
  readonly guides: OwnGuides;
  /** 시작할 조건이 안 된다고 거절됐다. */
  readonly notReady: FailureGuide;
  /** 그 밖의 까닭으로 시작하지 못했다. */
  readonly notMade: string;
  /** 다시 만드는 방법. 예: "PRD 쓰기를 다시 눌러 주세요." */
  readonly retry: string;
};

/** 앞 단계의 내용으로 다시 만들었는데 똑같은 것이 왔을 때의 안내. 바뀐 것이 이 결과물에 닿지 않으면 맞는 답이다. */
export function unchangedGuide(retry: string): FailureGuide {
  return {
    title: "바뀐 것이 없어 새 버전을 만들지 않았어요",
    todo: `AI 가 지금 버전과 똑같은 것을 보냈습니다. 지금 버전을 그대로 두어도 되면 확정해 주세요. 아니면 ${retry}`,
  };
}

type MakeTroubleAlertProps = { readonly trouble: MakeTrouble; readonly words: TroubleWords };

/** 결과물을 만들지 못한 것과 할 일. */
export function MakeTroubleAlert({ trouble, words }: MakeTroubleAlertProps): ReactNode {
  if (trouble.kind === "refused") return <RefusedAlert failure={trouble.failure} words={words} />;
  return <TaskFailureAlert failure={trouble.failure} ownGuides={words.guides} />;
}

type RefusedAlertProps = { readonly failure: Failure; readonly words: TroubleWords };

/** 만들기를 시작하지 못한 것과 할 일. */
function RefusedAlert({ failure, words }: RefusedAlertProps): ReactNode {
  const { notReady, notMade, retry } = words;
  if (failure === "not-ready") return <Alert title={notReady.title}><p>{notReady.todo}</p></Alert>;
  // 다른 창에서 만들고 있으면, 다시 만들지 않고 그 버전을 보면 된다.
  const next = failure === "busy" ? "이 화면을 새로 고쳐 주세요." : retry;
  return <FailureAlert failure={failure} title={notMade} retry={next} />;
}
