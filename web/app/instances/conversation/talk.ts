import type { Failure } from "../../failure";
import type { Proposal } from "../agreements/agreements-api";
import type { Message, SavedTalk, Speaker, TalkNotice } from "./talk-api";

/** 화면에 보이는 말 하나. */
export type Line = {
  readonly key: string;
  readonly speaker: Speaker;
  readonly body: string;
  /** 그 말 아래에 보일 제안들. */
  readonly proposals: readonly Proposal[];
};

/** 마지막으로 한 일이 잘되지 않은 까닭. */
type Trouble =
  /** 말은 남았지만 답을 받지 못했다. */
  | { readonly kind: "unanswered" }
  /** 말을 보내지 못했다. */
  | { readonly kind: "unsent"; readonly failure: Failure };

/** 화면에 보이는 대화. */
export type Talk = {
  readonly lines: readonly Line[];
  /** 지금 흘러오는 답. 기다리고 있지 않으면 없다. 아직 한 조각도 오지 않았으면 빈 글자다. */
  readonly answering: string | null;
  readonly trouble: Trouble | null;
};

/** 읽어 온 대화를 화면에 보일 모양으로 바꾼다. 비어 있으면 정해 둔 첫 말이 AI 의 말로 보인다. */
export function talkFrom({ opening, messages }: SavedTalk): Talk {
  const openings: readonly Line[] =
    opening === null ? [] : [{ key: "opening", speaker: "ai", body: opening, proposals: [] }];
  return { lines: [...openings, ...messages.map(lineOf)], answering: null, trouble: null };
}

/** 답을 기다리기 시작한 대화. */
export function waiting(talk: Talk): Talk {
  return { ...talk, answering: "", trouble: null };
}

/** 내가 보낸 말을 더한 대화. */
export function withMine(talk: Talk, body: string): Talk {
  const mine: Line = { key: `mine-${talk.lines.length}`, speaker: "person", body, proposals: [] };
  return { ...talk, lines: [...talk.lines, mine] };
}

/** 이 알림을 받은 뒤의 대화. */
export function afterNotice(talk: Talk, notice: TalkNotice): Talk {
  switch (notice.event) {
    case "chunk":
      return { ...talk, answering: (talk.answering ?? "") + notice.data.text };
    case "done":
      return { ...talk, lines: [...talk.lines, lineOf(notice.data)], answering: null };
    case "failed":
    case "refused":
      // 받다 만 조각은 온전한 답이 아니므로 치운다.
      return { ...talk, answering: null, trouble: { kind: "unanswered" } };
    default:
      return talk;
  }
}

/** 남은 말을 화면에 보일 모양으로 바꾼다. */
function lineOf({ id, speaker, body, proposals }: Message): Line {
  const withOrigin = proposals.map(({ no, text, state }) => ({
    origin: { message_id: id, proposal_no: no },
    text,
    state,
  }));
  return { key: String(id), speaker, body, proposals: withOrigin };
}
