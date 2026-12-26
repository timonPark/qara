import { type ReactNode, useState } from "react";
import { Button } from "../../ui/button";
import { FailureAlert } from "../../ui/failure-alert";
import type { Agreement, AgreementState } from "./agreements-api";
import styles from "./agreements.module.css";
import { Mark } from "./mark";
import { RewriteForm } from "./rewrite-form";
import type { StageAgreements } from "./use-agreements";
import { useSave } from "./use-save";

/** 목록의 버튼으로 어느 합의를 어디로 옮겼는가. 옮긴 합의가 새 자리에 나타나면 초점을 받는다. */
export type Moved = { readonly id: number; readonly to: AgreementState };

type ItemProps = {
  readonly agreement: Agreement;
  readonly agreements: StageAgreements;
  readonly moved: Moved | null;
  readonly setMoved: (moved: Moved | null) => void;
};

/** 합의 하나. 고치거나 버릴 수 있다. */
export function AgreedItem(props: ItemProps): ReactNode {
  const { agreement, agreements } = props;
  const [form, setForm] = useState<"unopened" | "open" | "closed">("unopened");
  if (form === "open") {
    return (
      <li className={styles.rewriting}>
        <RewriteForm
          sentence={agreement.body}
          save={(body) => agreements.change(agreement.id, { body })}
          close={() => setForm("closed")}
        />
      </li>
    );
  }
  return <ReadyItem {...props} wasRewriting={form === "closed"} rewrite={() => setForm("open")} />;
}

type ReadyItemProps = ItemProps & {
  /** 고치기를 막 마쳤거나 그만뒀는가. 초점이 고치기 버튼으로 돌아간다. */
  readonly wasRewriting: boolean;
  readonly rewrite: () => void;
};

/** 고치는 중이 아닌 합의. */
function ReadyItem({ wasRewriting, rewrite, ...props }: ReadyItemProps): ReactNode {
  return (
    <li className={styles.agreed}>
      <p className={styles.sentence}>
        <Mark agreed />
        {props.agreement.body}
      </p>
      <MoveButton
        {...props}
        to="discarded"
        beside={(busy) => (
          <Button busy={busy} autoFocus={wasRewriting || hasMovedHere(props)} onClick={rewrite}>
            고치기
          </Button>
        )}
      />
    </li>
  );
}

/** 목록의 버튼으로 막 여기에 옮겨 온 합의인가. */
function hasMovedHere({ agreement: { id, state }, moved }: ItemProps): boolean {
  return moved?.id === id && moved.to === state;
}

/** 버린 합의 하나. 되살릴 수 있고, 고치는 것은 되살린 뒤에 한다. */
export function DiscardedItem(props: ItemProps): ReactNode {
  return (
    <li className={styles.discarded}>
      <p className={styles.sentence}>
        <s>{props.agreement.body}</s>
      </p>
      <MoveButton {...props} to="agreed" autoFocus={hasMovedHere(props)} />
    </li>
  );
}

/** 옮기는 버튼의 이름과, 옮기지 못했을 때의 안내. */
const MOVES = {
  discarded: {
    name: "버리기",
    title: "합의를 버리지 못했어요",
    retry: "버리기를 다시 눌러 주세요.",
  },
  agreed: {
    name: "되살리기",
    title: "합의를 되살리지 못했어요",
    retry: "되살리기를 다시 눌러 주세요.",
  },
} as const;

type MoveButtonProps = Omit<ItemProps, "moved"> & {
  readonly to: AgreementState;
  readonly autoFocus?: boolean;
  /** 앞에 놓을 다른 버튼. 옮기는 동안에는 함께 눌리지 않게 한다. */
  readonly beside?: (busy: boolean) => ReactNode;
};

/** 합의를 버리거나 되살리는 버튼. */
function MoveButton({ to, autoFocus, beside, ...item }: MoveButtonProps): ReactNode {
  const { busy, failure, run } = useSave();
  const { name, title, retry } = MOVES[to];
  const { id } = item.agreement;
  async function move(): Promise<void> {
    item.setMoved({ id, to });
    const found = await run(() => item.agreements.change(id, { state: to }));
    if (found !== null) item.setMoved(null);
  }
  return (
    <>
      <div className={styles.buttons}>
        {beside?.(busy)}
        <Button busy={busy} autoFocus={autoFocus} onClick={move}>{name}</Button>
      </div>
      {failure && <FailureAlert {...{ failure, title, retry }} />}
    </>
  );
}
