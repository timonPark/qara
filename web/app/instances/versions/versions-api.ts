import { type Notice, readNotices } from "../../notices";
import { getJson, type Result } from "../../send-json";
import { type StageAddress, stagePath } from "../stage-address";

/** 목록의 버전 하나. 내용은 길어서 따로 읽는다. */
export type ListedVersion = {
  readonly number: number;
  /** 이 버전을 만든 피드백. 앞 단계의 내용으로 만들었으면 없다. */
  readonly feedback: string | null;
  readonly created_at: string;
};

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

/** 앞 단계의 내용으로 첫 버전을 만든다. `signal` 로 멈추면 만들기도 멈추고 버전은 생기지 않는다. */
export function makeVersion(address: StageAddress, signal: AbortSignal): AsyncGenerator<Notice> {
  return readNotices(stagePath(address, "versions"), {}, signal);
}
