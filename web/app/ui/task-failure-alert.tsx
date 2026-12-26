import type { ReactNode } from "react";
import type { TaskFailure } from "../notices";
import { AI_SETTINGS_PATH } from "../paths";
import { Alert } from "./alert";
import { ButtonLink } from "./button-link";
import { guideFor, type OwnGuides } from "./failure-guides";

type TaskFailureAlertProps = {
  readonly failure: TaskFailure;
  /** 공통 안내에 없거나, 이 화면에서 다르게 알릴 안내. */
  readonly ownGuides?: OwnGuides;
  /** 할 일이 AI 설정에 있을 때 그리로 가는 길을 보이는가. AI 설정 화면에서만 끈다. */
  readonly linksToSettings?: boolean;
};

/** AI 를 쓰는 작업이 실패한 이유와 할 일. */
export function TaskFailureAlert({
  failure,
  ownGuides,
  linksToSettings = true,
}: TaskFailureAlertProps): ReactNode {
  const { title, todo, inSettings } = guideFor(failure, ownGuides);
  return (
    <Alert title={title}>
      <p>{todo}</p>
      {linksToSettings && inSettings && (
        <div>
          <ButtonLink href={AI_SETTINGS_PATH}>AI 설정 열기</ButtonLink>
        </div>
      )}
    </Alert>
  );
}
