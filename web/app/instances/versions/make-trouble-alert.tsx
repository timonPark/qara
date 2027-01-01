import type { ReactNode } from "react";
import type { Failure } from "../../failure";
import { Alert } from "../../ui/alert";
import { FailureAlert } from "../../ui/failure-alert";
import type { FailureGuide, OwnGuides } from "../../ui/failure-guides";
import { TaskFailureAlert } from "../../ui/task-failure-alert";
import type { MakeTrouble } from "./use-versions";

/** 만들지 못했을 때 결과물마다 다른 글. */
export type TroubleWords = {
  /** 만드는 버튼의 이름. */
  readonly button: string;
  /** 만들 때는 할 일이 다른 실패의 안내. */
  readonly guides: OwnGuides;
  /** 켜져 있던 버튼이, 시작할 조건이 안 된다고 거절됐다. */
  readonly notReady: string;
  /** 그 밖의 까닭으로 시작하지 못했다. */
  readonly notMade: string;
};

type MakeTroubleAlertProps = { readonly trouble: MakeTrouble; readonly words: TroubleWords };

/** 결과물을 만들지 못한 것과 할 일. */
export function MakeTroubleAlert({ trouble, words }: MakeTroubleAlertProps): ReactNode {
  if (trouble.kind === "refused") return <RefusedAlert failure={trouble.failure} words={words} />;
  return <TaskFailureAlert failure={trouble.failure} ownGuides={words.guides} />;
}

/** 다른 창에서 한 일 때문에 시작하지 못한 것의 안내. 켜진 버튼이 거절됐으면 이 화면이 옛것이다. */
function guideElsewhere(failure: Failure, notReady: string): FailureGuide | null {
  if (failure === "busy") {
    return {
      title: "다른 창에서 이미 만드는 중이에요",
      todo: "끝난 뒤 이 화면을 새로 고쳐 주세요.",
    };
  }
  if (failure !== "not-ready") return null;
  return { title: notReady, todo: "다른 창에서 바뀐 내용이 있습니다. 화면을 새로 고쳐 주세요." };
}

type RefusedAlertProps = { readonly failure: Failure; readonly words: TroubleWords };

/** 만들기를 시작하지 못한 것과 할 일. */
function RefusedAlert({ failure, words }: RefusedAlertProps): ReactNode {
  const guide = guideElsewhere(failure, words.notReady);
  if (guide) return <Alert title={guide.title}><p>{guide.todo}</p></Alert>;
  const retry = `${words.button}를 다시 눌러 주세요.`;
  return <FailureAlert failure={failure} title={words.notMade} retry={retry} />;
}
