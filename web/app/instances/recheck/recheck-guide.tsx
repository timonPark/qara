import type { ReactNode } from "react";
import { isStageKind, STAGE_NAMES, type StageKind } from "../../stages";
import { Alert } from "../../ui/alert";
import type { StageStatus } from "../instances";

/** 앞 단계의 내용 가운데 바뀐 것과, 단계 이름 뒤에 이어질 말. */
const CHANGES = {
  agreement: "의 합의가",
  version: "의 버전이",
  option: "에서 고른 안이",
} as const;

/** 서버가 준 이유 `단계 종류:바뀐 것` 을 글로 옮긴다. 화면이 모르는 이유여도 앞 단계가 바뀐 것은 맞다. */
function whatChanged(reason: string | null): string {
  const [kind, what] = (reason ?? "").split(":");
  if (!isStageKind(kind) || !isChange(what)) return "앞 단계의 내용이 바뀌었어요";
  return `${STAGE_NAMES[kind]} 단계${CHANGES[what]} 바뀌었어요`;
}

/** 이 글자가 화면이 아는 바뀐 것인가. */
function isChange(text: string | undefined): text is keyof typeof CHANGES {
  return text !== undefined && Object.hasOwn(CHANGES, text);
}

type RecheckGuideProps = { readonly stages: readonly StageStatus[]; readonly opened: StageKind };

/** 연 단계에 다시 확인이 표시돼 있으면 어느 단계의 무엇이 바뀌었는지와 할 일. 모든 단계 종류에서 같다. */
export function RecheckGuide({ stages, opened }: RecheckGuideProps): ReactNode {
  const stage = stages.find(({ kind }) => kind === opened);
  if (stage?.state !== "recheck") return null;
  return (
    <Alert title={whatChanged(stage.recheck_reason)}>
      <p>이 단계의 내용을 살펴보고 확정해 주세요.</p>
    </Alert>
  );
}
