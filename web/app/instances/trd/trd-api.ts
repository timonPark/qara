import { type Notice, readNotices } from "../../notices";
import { getJson, type Result } from "../../send-json";

/** 다섯 질문의 답. 답하지 않은 것은 없다. 값은 서버의 `Answers` 와의 약속이다. */
export type Answers = {
  readonly target: string | null;
  readonly builder: string | null;
  readonly scale: string | null;
  readonly priority: string | null;
  /** 꼭 써야 하거나 익숙한 기술. 적은 그대로다. */
  readonly required_tech: string | null;
};

/** 구성에 든 기술 하나. */
export type Technology = {
  readonly name: string;
  /** 사용자가 꼭 써야 하거나 익숙하다고 적은 것인가. */
  readonly from_user: boolean;
};

/** 안 하나가 고른 기술의 묶음. */
export type Composition = {
  readonly screen: Technology | null;
  readonly mobile: readonly Technology[];
  /** 서버를 따로 두지 않으면 비어 있다. */
  readonly server: readonly Technology[];
  readonly base_storage: Technology;
  readonly extra_storages: readonly (Technology & { readonly reason: string })[];
  /** 위 자리에 들지 않는, 사용자가 적은 기술. */
  readonly others: readonly Technology[];
};

/** 추천하는 안 하나. */
export type TrdOption = {
  readonly position: number;
  readonly name: string;
  readonly composition: Composition;
};

/** 지금의 분석. */
export type Analysis = {
  /** 기준이 된 PRD 버전의 번호. */
  readonly prd_version: number;
  /** 기준이 된 PRD 버전이 지금 확정된 PRD 버전과 다른가. */
  readonly prd_changed: boolean;
  readonly answers: Answers;
  /** 순서대로다. */
  readonly options: readonly TrdOption[];
};

/** TRD 단계가 읽는 것. */
export type OpenedTrd = {
  /** PRD 가 확정돼 있어 분석할 수 있는가. */
  readonly can_analyze: boolean;
  /** 분석한 적이 없으면 없다. */
  readonly analysis: Analysis | null;
};

/** 지금의 분석을 읽는다. */
export function readTrd(instanceId: number): Promise<Result<OpenedTrd>> {
  return getJson(`/api/instances/${instanceId}/trd`);
}

/** 확정한 PRD 를 이 답들로 분석한다. `signal` 로 끊으면 보는 것만 멈추고, 서버는 끝까지 분석한다. */
export function startAnalysis(
  instanceId: number,
  answers: Answers,
  signal: AbortSignal,
): AsyncGenerator<Notice> {
  return readNotices(`/api/instances/${instanceId}/trd/analyses`, answers, signal);
}
