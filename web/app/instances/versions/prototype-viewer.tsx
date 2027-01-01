import { type ReactNode, type RefObject, useEffect, useRef } from "react";
import { prototypeDocumentPath } from "../../paths";
import { Button } from "../../ui/button";
import type { OpenedInstance } from "../instances";
import styles from "./prototype-viewer.module.css";

type PrototypeViewerProps = {
  readonly instance: Pick<OpenedInstance, "id" | "name">;
  /** 볼 버전의 번호. */
  readonly number: number;
  /** 보기 창이 닫혔다. */
  readonly onClose: () => void;
};

/**
 * 프로토타입을 화면 전체에 띄우는 보기 창. 프로토타입은 AI 가 쓴 것이라 가둔 프레임에서만 연다.
 * `allow-same-origin` 을 더하면 qara 의 쿠키와 화면을 읽을 수 있게 되므로 더하지 않는다.
 */
export function PrototypeViewer({ instance, number, onClose }: PrototypeViewerProps): ReactNode {
  const dialog = useOpenDialog();
  return (
    <dialog ref={dialog} aria-label="프로토타입 보기" className={styles.viewer} onClose={onClose}>
      <header className={styles.header}>
        <p className={styles.name}>{instance.name} 버전 {number}</p>
        <Button kind="main" onClick={() => dialog.current?.close()}>
          돌아가기
        </Button>
      </header>
      <iframe
        title="만들어진 프로토타입"
        src={prototypeDocumentPath(instance.id, number)}
        sandbox="allow-scripts allow-forms"
        className={styles.frame}
      />
    </dialog>
  );
}

/** 나타나자마자 다른 것을 누를 수 없게 여는 창. 닫으면 브라우저가 초점을 연 버튼으로 돌려준다. */
function useOpenDialog(): RefObject<HTMLDialogElement | null> {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    if (dialog.current?.open === false) dialog.current.showModal();
  }, []);
  return dialog;
}
