import { type Notice, readNotices } from "../../notices";
import { getJson, type Result } from "../../send-json";
import type { StageKind } from "../../stages";
import type { Proposal } from "../agreements/agreements-api";

/** 말한 쪽. */
export type Speaker = "person" | "ai";

/** 대화 읽기가 알리는 제안 하나. `no` 는 그 말 안에서 몇 번째인가이고 1부터다. */
type ReadProposal = Pick<Proposal, "text" | "state"> & { readonly no: number };

/** 대화에 남은 말 하나. AI 의 말의 `body` 에는 제안을 뺀 나머지가 있다. */
export type Message = {
  readonly id: number;
  readonly speaker: Speaker;
  readonly body: string;
  readonly proposals: readonly ReadProposal[];
  readonly created_at: string;
};

/** `GET .../messages` 의 답. `opening` 은 대화가 비어 있을 때 보여 줄, 정해 둔 첫 말이다. */
export type SavedTalk = { readonly opening: string | null; readonly messages: readonly Message[] };

/** 대화가 받는 진행 알림. 끝에는 대화에 남은 AI 의 말이 실린다. 끝이 다른 작업은 이 모양으로 바꿔 넘긴다. */
export type TalkNotice =
  | Exclude<Notice, { readonly event: "done" }>
  | { readonly event: "done"; readonly data: Message };

/** 어느 인스턴스의 어느 단계인가. */
export type StageAddress = { readonly instanceId: number; readonly stage: StageKind };

/** 이 단계의 대화를 읽는다. */
export function readTalk(address: StageAddress): Promise<Result<SavedTalk>> {
  return getJson(pathOf(address, "messages"));
}

/** 사람의 말을 보내고 AI 의 답을 받는다. */
export function sendMessage(
  address: StageAddress,
  body: string,
  signal: AbortSignal,
): AsyncGenerator<TalkNotice> {
  return readTalkNotices(pathOf(address, "messages"), { body }, signal);
}

/** 마지막 말에 대한 AI 의 답을 받는다. */
export function askForAnswer(address: StageAddress, signal: AbortSignal): AsyncGenerator<TalkNotice> {
  return readTalkNotices(pathOf(address, "answer"), {}, signal);
}

/** 대화의 진행 알림을 읽는다. `done` 의 모양은 서버의 `conversation` 모듈과의 약속이다. */
function readTalkNotices(
  path: string,
  content: object,
  signal: AbortSignal,
): AsyncGenerator<TalkNotice> {
  return readNotices(path, content, signal) as AsyncGenerator<TalkNotice>;
}

/** 이 단계의 대화에 딸린 주소. */
function pathOf({ instanceId, stage }: StageAddress, last: string): string {
  return `/api/instances/${instanceId}/stages/${stage}/${last}`;
}
