import { type ReactNode, useRef, useState } from "react";
import { ChoiceCards } from "../../ui/choice-cards";
import { CheckSection } from "./check-section";
import { ConnectionForm, isUnsaved } from "./connection-form";
import { METHOD_TEXTS } from "./names";
import type { Connection, ConnectionChange, Method } from "./settings";
import styles from "./settings.module.css";

type ConnectionSectionProps = {
  readonly saved: Connection;
  /** 이 AI 에서 고를 수 있는 연결 방식. */
  readonly methods: readonly Method[];
  /** 고른 AI 를 저장하는 중인가. */
  readonly choosing: boolean;
  readonly onChange: (change: ConnectionChange) => void;
};

/** 고른 AI 의 연결 정보와 연결 확인. 연결 방식은 저장을 눌러야 바뀐다. */
export function ConnectionSection(props: ConnectionSectionProps): ReactNode {
  const { saved, onChange } = props;
  const [method, setMethod] = useState(saved.method);
  // 저장된 값이 바뀌면 앞서 확인한 결과는 옛것이라, 연결 확인을 처음부터 다시 그린다.
  const [changes, setChanges] = useState(0);
  const formRef = useRef<HTMLFormElement>(null);
  const change = (changed: ConnectionChange): void => {
    setChanges((count) => count + 1);
    onChange(changed);
  };
  return (
    <>
      <section className={styles.section}>
        <h2 className={styles.heading}>연결 정보</h2>
        <MethodChoice methods={props.methods} chosen={method} onChoose={setMethod} />
        <ConnectionForm key={method} {...{ formRef, saved, method }} onChange={change} />
      </section>
      <CheckSection key={changes} waiting={props.choosing} isUnsaved={() => isUnsaved(formRef.current, method, saved)} />
    </>
  );
}

type MethodChoiceProps = {
  readonly methods: readonly Method[];
  readonly chosen: Method;
  readonly onChoose: (method: Method) => void;
};

/** 연결 방식 고르기. */
function MethodChoice({ methods, chosen, onChoose }: MethodChoiceProps): ReactNode {
  const choices = methods.map((value) => ({ value, ...METHOD_TEXTS[value] }));
  return <ChoiceCards legend="연결 방식" choices={choices} chosen={chosen} onChoose={onChoose} />;
}
