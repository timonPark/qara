import type { ReactNode } from "react";
import type { Failure } from "../../failure";
import { Alert } from "../../ui/alert";
import { FailureAlert } from "../../ui/failure-alert";
import type { FailureGuide, OwnGuides } from "../../ui/failure-guides";
import { TaskFailureAlert } from "../../ui/task-failure-alert";
import type { MakeTrouble } from "./use-versions";

/** 온전한 문서가 오지 않았다. 형식이 틀린 것과 길이 한도에 걸린 것은 할 일이 같다. */
const CUT: FailureGuide = {
  title: "프로토타입이 끝까지 오지 않았어요",
  todo: "AI 의 답이 온전한 화면이 아니라 저장하지 않았습니다. 프로토타입 만들기를 다시 눌러 주세요.",
};

/** 만들 때는 할 일이 다른 실패의 안내. */
const MAKE_GUIDES: OwnGuides = { bad_format: CUT, truncated: CUT };

/** 프로토타입을 만들지 못한 것과 할 일. */
export function MakeTroubleAlert({ trouble }: { readonly trouble: MakeTrouble }): ReactNode {
  if (trouble.kind === "refused") return <RefusedAlert failure={trouble.failure} />;
  return <TaskFailureAlert failure={trouble.failure} ownGuides={MAKE_GUIDES} />;
}

/** 다른 창에서 한 일 때문에 시작하지 못한 것의 안내. 켜진 버튼이 거절됐으면 이 화면이 옛것이다. */
const ELSEWHERE_GUIDES: Readonly<Partial<Record<Failure, FailureGuide>>> = {
  busy: {
    title: "다른 창에서 이미 만드는 중이에요",
    todo: "끝난 뒤 이 화면을 새로 고쳐 주세요.",
  },
  "not-ready": {
    title: "문제정의에 합의가 없어 만들지 못했어요",
    todo: "다른 창에서 바뀐 내용이 있습니다. 화면을 새로 고쳐 주세요.",
  },
};

/** 만들기를 시작하지 못한 것과 할 일. */
function RefusedAlert({ failure }: { readonly failure: Failure }): ReactNode {
  const guide = ELSEWHERE_GUIDES[failure];
  if (guide) return <Alert title={guide.title}><p>{guide.todo}</p></Alert>;
  const title = "프로토타입을 만들지 못했어요";
  return <FailureAlert failure={failure} title={title} retry="프로토타입 만들기를 다시 눌러 주세요." />;
}
