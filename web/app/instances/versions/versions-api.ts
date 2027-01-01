import type { Failure } from "../../failure";
import { type Notice, readNotices, watchNotices } from "../../notices";
import { getJson, type Result, sendJson } from "../../send-json";
import { type StageAddress, stagePath } from "../stage-address";

/** 목록의 버전 하나. 내용은 길어서 따로 읽는다. */
export type ListedVersion = {
  readonly number: number;
  /** 이 버전을 만든 피드백. 앞 단계의 내용으로 만들었으면 없다. */
  readonly feedback: string | null;
  readonly created_at: string;
};

/** 피드백 없이, 앞 단계의 내용으로 만든 버전에 쓸 글. */
type Origins = {
  /** 처음 만든 버전. */
  readonly first: string;
  /** 버전이 있는데 다시 만든 버전. */
  readonly again: string;
};

/** 피드백 없이 만든 프로토타입에 쓸 글. */
export const PROTOTYPE_ORIGINS: Origins = {
  first: "문제정의에서 합의한 것으로 만듦",
  again: "앞 단계 내용으로 다시 만듦",
};

/** 이 버전을 무엇으로 만들었는가. 버전은 지워지지 않으므로, 피드백 없이 만든 것 가운데 버전 1 만 처음 만든 것이다. */
export function madeFrom({ number, feedback }: ListedVersion, { first, again }: Origins): string {
  if (feedback !== null) return `피드백 반영: ${feedback}`;
  return number === 1 ? first : again;
}

/** 내용까지 읽은 버전 하나. */
export type Version = ListedVersion & { readonly body: string };

/** 이 번호의 버전을 내용까지 읽는다. */
export function readVersion(address: StageAddress, number: number): Promise<Result<Version>> {
  return getJson(stagePath(address, `versions/${number}`));
}

/** 이 단계의 버전들을 번호 순서로 읽는다. */
export function readVersions(address: StageAddress): Promise<Result<readonly ListedVersion[]>> {
  return getJson(stagePath(address, "versions"));
}

/** 무엇으로 새 버전을 만드는가. 비어 있으면 앞 단계의 내용으로 만들며, 버전이 있으면 다시 만든다. */
export type Basis = {
  /** 앞 단계의 내용으로 첫 버전만 만든다. 다른 창에서 먼저 만든 버전이 있으면 거절된다. */
  readonly first?: true;
  readonly feedback?: string;
  /** 대화에 남아 있는 마지막 피드백으로 다시 만든다. */
  readonly retry?: true;
};

/** 무엇으로 만드는지의 이름. 차례대로 첫 버전, 이번에 적은 피드백, 남아 있던 피드백, 바뀐 앞 단계의 내용이다. 서버가 이어서 보는 화면에 알려 준다. */
export type BasisName = "first" | "feedback" | "retry" | "remake";

/** 무엇으로 만드는지의 이름. */
export function nameOf({ first, feedback, retry }: Basis): BasisName {
  if (first) return "first";
  if (feedback !== undefined) return "feedback";
  return retry ? "retry" : "remake";
}

/** 새 버전을 만든다. `signal` 로 끊으면 보는 것만 멈추고, 서버는 끝까지 만든다. */
export function makeVersion(
  address: StageAddress,
  basis: Basis,
  signal: AbortSignal,
): AsyncGenerator<Notice> {
  return readNotices(stagePath(address, "versions"), basis, signal);
}

/** 서버가 만들고 있는 것을 이어서 본다. 마지막 만들기가 실패했으면 그 까닭을 보고, 둘 다 아니면 볼 것이 없다. */
export function watchMaking(address: StageAddress, signal: AbortSignal): AsyncGenerator<Notice> {
  return watchNotices(stagePath(address, "making"), signal);
}

/** 만들기를 멈춘다. 멈추지 못했으면 까닭을 돌려준다. */
export async function stopMaking(address: StageAddress): Promise<Failure | null> {
  const stopped = await sendJson("DELETE", stagePath(address, "making"), {});
  return stopped.ok ? null : stopped.failure;
}
