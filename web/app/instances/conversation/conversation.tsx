"use client";

import { type ReactNode, useEffect } from "react";
import type { Failure } from "../../failure";
import { Button } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import type { OwnGuides } from "../../ui/failure-guides";
import { TaskFailureAlert } from "../../ui/task-failure-alert";
import type { StageAddress } from "../stage-address";
import { Composer, type ComposerGuide, type ComposerProps } from "./composer";
import styles from "./conversation.module.css";
import { MessageList } from "./message-list";
import { lacksAnswer, type Talk } from "./talk";
import { type Handling, type Reading, type Retry, useConversation } from "./use-conversation";

type ConversationProps = StageAddress & {
  /** 이 단계의 처리. 그릴 때마다 새로 만들지 않은 것을 준다. */
  readonly handling: Handling;
  /** 대화 밖에서 말이 남을 때마다 커지는 수. 바뀌면 대화를 다시 읽는다. 적던 말은 그대로다. */
  readonly revision?: number;
  /** 지금 말을 보낼 수 없는 까닭. 그동안에도 적을 수는 있다. */
  readonly paused?: string | null;
  /** 말의 쓰임이 따로 있는 단계의 입력창 안내. */
  readonly guide?: ComposerGuide;
  /** 이 단계에서 아직 말을 보낼 수 없을 때, 입력창 대신 보일 안내. */
  readonly closed?: string;
  /** 답을 기다리기 시작하거나 끝냈을 때 알린다. 그릴 때마다 새로 만들지 않은 것을 준다. */
  readonly onAnswering?: (answering: boolean) => void;
  /** 대화가 내 말로 끝나는지가 바뀌면 알린다. 그릴 때마다 새로 만들지 않은 것을 준다. */
  readonly onEndsWithMine?: (endsWithMine: boolean) => void;
};

/** 단계의 대화. 보낸 말을 그 단계의 처리로 넘기고, 흘러오는 답을 보여 준다. */
export function Conversation(props: ConversationProps): ReactNode {
  const { handling, revision = 0, paused = null, guide, closed, ...rest } = props;
  const { onAnswering, onEndsWithMine, ...address } = rest;
  const { reading, say, retry } = useConversation(address, handling, revision);
  const answering = useReport(reading, { onAnswering, onEndsWithMine });
  if (reading.kind === "reading") return <OpeningStatus />;
  if (reading.kind === "failed") return <UnreadAlert failure={reading.failure} />;
  const { talk } = reading;
  return (
    <div className={styles.conversation}>
      <MessageList lines={talk.lines} answering={talk.answering} />
      <Status>{paused ?? (answering && "AI 의 답을 기다리는 중입니다.")}</Status>
      <TroubleAlert trouble={talk.trouble} />
      {retry && <RetryRow talk={talk} retry={retry} paused={paused !== null} />}
      <Entry {...{ closed, guide }} busy={answering || paused !== null} say={(body) => say(talk, body)} />
    </div>
  );
}

/** 대화가 바뀌면 대화 밖에도 알린다. 답을 기다리는 중인지를 돌려준다. */
function useReport(
  reading: Reading,
  { onAnswering, onEndsWithMine }: Pick<ConversationProps, "onAnswering" | "onEndsWithMine">,
): boolean {
  const answering = reading.kind === "read" && reading.talk.answering !== null;
  const endsWithMine = reading.kind === "read" && lacksAnswer(reading.talk);
  useEffect(() => onAnswering?.(answering), [onAnswering, answering]);
  useEffect(() => onEndsWithMine?.(endsWithMine), [onEndsWithMine, endsWithMine]);
  return answering;
}

/** 대화를 아직 보여 줄 수 없다는 글. */
export function OpeningStatus(): ReactNode {
  return <Status>대화를 불러오는 중입니다.</Status>;
}

type EntryProps = ComposerProps & Pick<ConversationProps, "closed">;

/** 말을 적는 자리. 아직 말을 보낼 수 없는 단계면 입력창 대신 안내를 둔다. */
function Entry({ closed, ...composer }: EntryProps): ReactNode {
  if (closed === undefined) return <Composer {...composer} />;
  return <p className={styles.closed}>{closed}</p>;
}

/** 지금 무엇을 하는 중인지 알리는 글. */
function Status({ children }: { readonly children: ReactNode }): ReactNode {
  return (
    <p role="status" className={styles.status}>
      {children}
    </p>
  );
}

type RetryRowProps = {
  readonly talk: Talk;
  readonly retry: Retry;
  readonly paused: boolean;
};

/** 마지막 내 말에 답이 없다는 것과, 그 답을 다시 받는 버튼. 다시 받는 동안에도 남겨 초점을 잃지 않게 한다. */
function RetryRow({ talk, retry, paused }: RetryRowProps): ReactNode {
  const busy = talk.answering !== null;
  if (!lacksAnswer(talk) || (busy && !talk.retrying)) return null;
  return (
    <div className={styles.retry}>
      <p>보낸 말에 아직 답이 없습니다. 다시 적지 않아도 답을 받을 수 있습니다.</p>
      <Button onClick={() => void retry(talk)} busy={busy || paused}>
        답 다시 받기
      </Button>
    </div>
  );
}

/** 대화를 불러오지 못한 이유와 할 일. */
function UnreadAlert({ failure }: { readonly failure: Failure }): ReactNode {
  const title = "대화를 불러오지 못했어요";
  return <FailureAlert failure={failure} title={title} retry="화면을 새로 고쳐 주세요." />;
}

/** 대화에서는 할 일이 다른 실패의 안내. 이미 한 말은 줄일 수 없다. */
const TALK_GUIDES: OwnGuides = {
  input_too_long: {
    title: "대화가 너무 길어요",
    todo: "AI 가 한 번에 받는 길이를 넘었습니다. AI 설정에서 다른 AI 를 고른 뒤 다시 해 주세요.",
    inSettings: true,
  },
};

/** 시작하기도 전에 거절된 일마다, 무슨 일이 생겼는지와 다시 해 보는 방법. */
const REFUSED_GUIDES = {
  unasked: { title: "AI 의 답을 받지 못했어요", retry: "답 다시 받기를 눌러 주세요." },
  unsent: { title: "말을 보내지 못했어요", retry: "보내기를 다시 눌러 주세요." },
} as const;

/** 말을 보내지 못했거나 답을 받지 못한 것과 할 일. */
function TroubleAlert({ trouble }: Pick<Talk, "trouble">): ReactNode {
  if (trouble === null) return null;
  if (trouble.kind === "unanswered") {
    return <TaskFailureAlert failure={trouble.failure} ownGuides={TALK_GUIDES} />;
  }
  return <FailureAlert failure={trouble.failure} {...REFUSED_GUIDES[trouble.kind]} />;
}
