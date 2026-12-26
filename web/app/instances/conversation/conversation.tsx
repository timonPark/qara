"use client";

import type { ReactNode } from "react";
import type { Failure } from "../../failure";
import { Alert } from "../../ui/alert";
import { FailureAlert } from "../../ui/failure-alert";
import { Composer } from "./composer";
import styles from "./conversation.module.css";
import { MessageList } from "./message-list";
import type { Talk } from "./talk";
import type { StageAddress } from "./talk-api";
import { type Handling, useConversation } from "./use-conversation";

type ConversationProps = StageAddress & {
  /** 이 단계의 처리. 그릴 때마다 새로 만들지 않은 것을 준다. */
  readonly handling: Handling;
};

/** 단계의 대화. 보낸 말을 그 단계의 처리로 넘기고, 흘러오는 답을 보여 준다. */
export function Conversation({ handling, ...address }: ConversationProps): ReactNode {
  const { reading, say } = useConversation(address, handling);
  if (reading.kind === "reading") return <Status>대화를 불러오는 중입니다.</Status>;
  if (reading.kind === "failed") return <UnreadAlert failure={reading.failure} />;
  const { talk } = reading;
  const busy = talk.answering !== null;
  return (
    <div className={styles.conversation}>
      <MessageList lines={talk.lines} answering={talk.answering} />
      <Status>{busy && "AI 의 답을 기다리는 중입니다."}</Status>
      <TroubleAlert trouble={talk.trouble} />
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

/** 대화를 불러오지 못한 이유와 할 일. */
function UnreadAlert({ failure }: { readonly failure: Failure }): ReactNode {
  const title = "대화를 불러오지 못했어요";
  return <FailureAlert failure={failure} title={title} retry="화면을 새로 고쳐 주세요." />;
}

/** 말을 보내지 못했거나 답을 받지 못한 것과 할 일. */
function TroubleAlert({ trouble }: Pick<Talk, "trouble">): ReactNode {
  if (trouble === null) return null;
  if (trouble.kind === "unsent") {
    const title = "말을 보내지 못했어요";
    const retry = "보내기를 다시 눌러 주세요.";
    return <FailureAlert failure={trouble.failure} title={title} retry={retry} />;
  }
  return (
    <Alert title="AI 의 답을 받지 못했어요">
      <p>보낸 말은 그대로 남아 있습니다. 잠시 뒤 이어서 말을 보내면 AI 가 다시 답합니다.</p>
    </Alert>
  );
}
