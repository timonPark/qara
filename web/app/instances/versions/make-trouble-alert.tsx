import type { ReactNode } from "react";
import type { Failure } from "../../failure";
import { Alert } from "../../ui/alert";
import { FailureAlert } from "../../ui/failure-alert";
import type { FailureGuide, OwnGuides } from "../../ui/failure-guides";
import { TaskFailureAlert } from "../../ui/task-failure-alert";
import type { MakeTrouble } from "./use-making";

type MakeTroubleAlertProps = {
  readonly trouble: MakeTrouble;
  /** 다시 만드는 방법. 예: "프로토타입 만들기를 다시 눌러 주세요." */
  readonly retry: string;
  /** 문제정의에 합의가 없어 거절됐을 때 할 일. */
  readonly whenNotReady: string;
};

/** 프로토타입을 만들지 못한 것과 할 일. */
export function MakeTroubleAlert({ trouble, retry, whenNotReady }: MakeTroubleAlertProps): ReactNode {
  if (trouble.kind === "failed") {
    return <TaskFailureAlert failure={trouble.failure} ownGuides={guidesFor(retry)} />;
  }
  const { failure } = trouble;
  const guide = refusedGuides(whenNotReady)[failure];
  if (guide) return <Alert title={guide.title}><p>{guide.todo}</p></Alert>;
  // 다른 창에서 만들고 있으면, 다시 만들지 않고 그 버전을 보면 된다.
  const next = failure === "busy" ? "이 화면을 새로 고쳐 주세요." : retry;
  return <FailureAlert failure={failure} title="프로토타입을 만들지 못했어요" retry={next} />;
}

/** 만들 때는 할 일이 다른 실패의 안내. 형식이 틀린 것과 길이 한도에 걸린 것은 할 일이 같다. */
function guidesFor(retry: string): OwnGuides {
  const cut: FailureGuide = {
    title: "프로토타입이 끝까지 오지 않았어요",
    todo: `AI 의 답이 온전한 화면이 아니라 저장하지 않았습니다. ${retry}`,
  };
  const unchanged: FailureGuide = {
    title: "바뀐 것이 없어 새 버전을 만들지 않았어요",
    todo: `AI 가 지금 버전과 똑같은 화면을 보냈습니다. 고칠 점을 더 자세히 적어 보내거나, ${retry}`,
  };
  return { bad_format: cut, truncated: cut, unchanged };
}

/** 시작하지 못한 까닭마다의 안내. */
function refusedGuides(whenNotReady: string): Readonly<Partial<Record<Failure, FailureGuide>>> {
  return {
    "not-ready": { title: "문제정의에 합의가 없어 만들지 못했어요", todo: whenNotReady },
  };
}
