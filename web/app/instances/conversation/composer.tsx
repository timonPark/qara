import { type FormEvent, type KeyboardEvent, type ReactNode, useId, useState } from "react";
import { SubmitButton } from "../../ui/button";
import fieldStyles from "../../ui/text-field.module.css";
import styles from "./conversation.module.css";

export type ComposerProps = {
  /** 답을 기다리는 중인가. 그동안 적을 수는 있지만 보낼 수 없다. */
  readonly busy: boolean;
  /** 말을 보낸다. 보내지 못했으면 거짓이다. */
  readonly say: (body: string) => Promise<boolean>;
  /** 말의 쓰임이 따로 있으면, 무엇을 적고 보내면 어떻게 되는가. */
  readonly guide?: ComposerGuide;
};

/** 입력창의 안내. */
export type ComposerGuide = { readonly placeholder: string; readonly hint: string };

/** 말을 적어 보내는 입력창. */
export function Composer({ busy, say, guide }: ComposerProps): ReactNode {
  const [draft, setDraft] = useState("");
  async function submit(event: FormEvent): Promise<void> {
    event.preventDefault();
    const body = draft.trim();
    if (busy || body === "") return;
    setDraft("");
    // 보내지 못한 말은 잃지 않게 돌려놓는다. 그사이 적은 말도 남긴다.
    if (!(await say(body))) setDraft((typed) => (typed === "" ? body : `${body}\n${typed}`));
  }
  return (
    <form method="post" className={styles.composer} onSubmit={submit}>
      <DraftField draft={draft} change={setDraft} guide={guide} />
      <SubmitButton kind="plain" busy={busy} busyLabel="기다리는 중">
        보내기
      </SubmitButton>
    </form>
  );
}

type DraftFieldProps = {
  readonly draft: string;
  readonly change: (draft: string) => void;
  readonly guide?: ComposerGuide;
};

/** 키로 보내는 방법. */
const KEYS = "Enter 로 보내고 Shift+Enter 로 줄을 바꿉니다.";

/** 보낼 말을 적는 칸. */
function DraftField({ draft, change, guide }: DraftFieldProps): ReactNode {
  const [id, hintId] = [useId(), useId()];
  return (
    <div className={fieldStyles.field}>
      <label htmlFor={id}>보낼 말</label>
      <textarea
        id={id}
        aria-describedby={hintId}
        placeholder={guide?.placeholder}
        rows={2}
        className={fieldStyles.multiline}
        value={draft}
        onChange={(event) => change(event.target.value)}
        onKeyDown={sendOnEnter}
      />
      <p id={hintId} className={fieldStyles.hint}>{guide?.hint} {KEYS}</p>
    </div>
  );
}

/** Enter 로 폼을 보낸다. 한글을 조합하는 중의 Enter 는 글자를 끝내는 것이라 보내지 않는다. */
function sendOnEnter(event: KeyboardEvent<HTMLTextAreaElement>): void {
  if (event.key !== "Enter" || event.shiftKey) return;
  // Safari 는 조합을 끝내는 Enter 를 조합이 끝난 뒤에 알리고, 그때 keyCode 가 229 다.
  if (event.nativeEvent.isComposing || event.keyCode === 229) return;
  event.preventDefault();
  event.currentTarget.form?.requestSubmit();
}
