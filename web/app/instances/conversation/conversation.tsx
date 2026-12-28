"use client";

import type { ReactNode } from "react";
import type { Failure } from "../../failure";
import { Button } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import type { OwnGuides } from "../../ui/failure-guides";
import { TaskFailureAlert } from "../../ui/task-failure-alert";
import type { StageAddress } from "../stage-address";
import { Composer } from "./composer";
import styles from "./conversation.module.css";
import { MessageList } from "./message-list";
import { lacksAnswer, type Talk } from "./talk";
import { type Handling, type Retry, useConversation } from "./use-conversation";

type ConversationProps = StageAddress & {
  /** 이 단계의 처리. 그릴 때마다 새로 만들지 않은 것을 준다. */
  readonly handling: Handling;
};

/** 단계의 대화. 보낸 말을 그 단계의 처리로 넘기고, 흘러오는 답을 보여 준다. */
export function Conversation({ handling, ...address }: ConversationProps): ReactNode {
  const { reading, say, retry } = useConversation(address, handling);
  if (reading.kind === "reading") return <Status>대화를 불러오는 중입니다.</Status>;
  if (reading.kind === "failed") return <UnreadAlert failure={reading.failure} />;
  const { talk } = reading;
  const busy = talk.answering !== null;
  return (
    <div className={styles.conversation}>
      <MessageList lines={talk.lines} answering={talk.answering} />
      <Status>{busy && "AI 의 답을 기다리는 중입니다."}</Status>
      <TroubleAlert trouble={talk.trouble} />
      {retry && <RetryRow talk={talk} retry={retry} />}
      <Composer busy={busy} say={(body) => say(talk, body)} />
    </div>
  );
}

/** 지금 무엇을 하는 중인지 알리는 글. */
function Status({ children }: { readonly children: ReactNode }): ReactNode {
  return (
    <p role="status" className={styles.status}>
      {children}
    </p>
  );
}

type RetryRowProps = { readonly talk: Talk; readonly retry: Retry };

/** 마지막 내 말에 답이 없다는 것과, 그 답을 다시 받는 버튼. 다시 받는 동안에도 남겨 초점을 잃지 않게 한다. */
function RetryRow({ talk, retry }: RetryRowProps): ReactNode {
  const busy = talk.answering !== null;
  if (!lacksAnswer(talk) || (busy && !talk.retrying)) return null;
  return (
    <div className={styles.retry}>
      <p>보낸 말에 아직 답이 없습니다. 다시 적지 않아도 답을 받을 수 있습니다.</p>
      <Button onClick={() => void retry(talk)} busy={busy}>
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
