import { type ReactNode, type RefObject, useEffect, useRef, useState } from "react";
import type { StageState } from "../../stages";
import { Markdown } from "../../ui/markdown";
import styles from "./result-document.module.css";

/** 문서의 상태. */
type DocumentState = StageState | "older";

type ResultDocumentProps = {
  /** 무슨 문서인가. */
  readonly name: string;
  /** 마크다운 전체. */
  readonly body: string;
  /** 문서가 나온 단계의 상태. 최신 버전이 아니면 `older` 다. */
  readonly state: DocumentState;
  /** 이 화면에서 방금 만들어 보이는 문서인가. */
  readonly isMadeHere: boolean;
};

/** 상태마다 문서에 보일 표시와 글. */
const SHOWN_STATES = {
  confirmed: { mark: "✓", label: "확정", style: styles.confirmed },
  recheck: { mark: "!", label: "다시 확인", style: styles.recheck },
  in_progress: { mark: "○", label: "검토 중", style: styles.reviewing },
  waiting: { mark: "○", label: "검토 중", style: styles.reviewing },
  older: { mark: "○", label: "이전 버전", style: styles.reviewing },
} as const satisfies Readonly<Record<DocumentState, object>>;

/** 결과 문서. 맨 위에 상태가 보이고, 문서의 결론 한 문장이 가장 크게 보인다. */
export function ResultDocument(props: ResultDocumentProps): ReactNode {
  const { name, body, state } = props;
  const { mark, label, style } = SHOWN_STATES[state];
  return (
    <article ref={useFocusWhenChanged(props)} aria-label={name} tabIndex={-1} className={styles.document}>
      <p className={style}>
        <span aria-hidden="true">{mark} </span>
        {label}
      </p>
      <Markdown text={body} />
    </article>
  );
}

/**
 * 문서를 만들거나 확정하면 누른 버튼이 사라지므로, 잃은 초점을 문서가 받는다.
 * 그사이 다른 곳을 쓰고 있으면 초점을 빼앗지 않는다.
 */
function useFocusWhenChanged({
  state,
  isMadeHere,
}: ResultDocumentProps): RefObject<HTMLElement | null> {
  const article = useRef<HTMLElement>(null);
  const [firstState] = useState(state);
  const isChangedHere = isMadeHere || state !== firstState;
  useEffect(() => {
    if (!isChangedHere || document.activeElement !== document.body) return;
    article.current?.focus({ preventScroll: true });
    // 문서의 끝에서 확정해도 맨 위의 바뀐 상태가 보이게 한다. 문서와 함께 묶인 버전 카드도 가리지 않는다.
    article.current?.parentElement?.scrollIntoView({ block: "start" });
  }, [isChangedHere, state]);
  return article;
}
