import type { ReactNode } from "react";
import { ProposalLabels } from "../agreements/proposal-labels";
import styles from "./conversation.module.css";
import type { Line, Talk } from "./talk";
import type { Speaker } from "./talk-api";
import { useFollowEnd } from "./use-follow-end";

const SPEAKER_NAMES: Readonly<Record<Speaker, string>> = { person: "나", ai: "AI" };

type MessageListProps = Pick<Talk, "lines" | "answering">;

/** 주고받은 말과 지금 흘러오는 답. 읽어 주는 프로그램은 답이 끝난 뒤에 한 번 읽는다. */
export function MessageList({ lines, answering }: MessageListProps): ReactNode {
  const followed = useFollowEnd({ lines, answering });
  return (
    <div
      {...followed}
      role="log"
      aria-label="주고받은 말"
      aria-busy={answering !== null}
      // 키보드로도 위아래로 움직여 읽을 수 있게 한다.
      tabIndex={0}
      className={styles.log}
    >
      <ol className={styles.lines}>
        {lines.map(({ key, ...line }) => (
          <MessageLine key={key} {...line} />
        ))}
        {answering && <MessageLine speaker="ai" body={answering} proposals={[]} />}
      </ol>
    </div>
  );
}

type MessageLineProps = Omit<Line, "key">;

/** 말 하나와 그 아래의 제안들. 글자 그대로 보여 주고 줄바꿈만 살린다. 제안만 있는 답이면 말이 비어 있다. */
function MessageLine({ speaker, body, proposals }: MessageLineProps): ReactNode {
  return (
    <li className={styles[speaker]}>
      <span className={styles.speaker}>{SPEAKER_NAMES[speaker]}</span>
      {body !== "" && <p className={styles.body}>{body}</p>}
      <ProposalLabels proposals={proposals} />
    </li>
  );
}
