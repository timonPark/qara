import { type ReactNode, type RefObject, useEffect, useRef } from "react";
import { prototypeDocumentPath } from "../../paths";
import { Button } from "../../ui/button";
import type { OpenedInstance } from "../instances";
import styles from "./prototype-viewer.module.css";
import { VersionPicker } from "./version-picker";
import { type ListedVersion, madeFrom, PROTOTYPE_ORIGINS } from "./versions-api";

type PrototypeViewerProps = {
  readonly instance: Pick<OpenedInstance, "id" | "name">;
  /** 바꿔 볼 수 있는 버전들. 번호 순서다. */
  readonly versions: readonly ListedVersion[];
  /** 지금 보는 버전. */
  readonly version: ListedVersion;
  /** 이 번호의 버전으로 바꿔 본다. */
  readonly onPick: (number: number) => void;
  /** 보기 창이 닫혔다. */
  readonly onClose: () => void;
};

/**
 * 프로토타입을 화면 전체에 띄우는 보기 창. 프로토타입은 AI 가 쓴 것이라 가둔 프레임에서만 연다.
 * `allow-same-origin` 을 더하면 qara 의 쿠키와 화면을 읽을 수 있게 되므로 더하지 않는다.
 */
export function PrototypeViewer({ onClose, ...shown }: PrototypeViewerProps): ReactNode {
  const { instance, version } = shown;
  const dialog = useRef<HTMLDialogElement>(null);
  return (
    <dialog ref={dialog} aria-label="프로토타입 보기" className={styles.viewer} onClose={onClose}>
      <ViewerHeader {...shown} dialog={dialog} />
      <iframe
        // 버전을 바꿀 때 프레임을 새로 만든다. 주소만 바꾸면 브라우저의 뒤로 가기에 버전이 쌓인다.
        key={version.number}
        title="만들어진 프로토타입"
        src={prototypeDocumentPath(instance.id, version.number)}
        sandbox="allow-scripts allow-forms"
        className={styles.frame}
      />
    </dialog>
  );
}

type ViewerHeaderProps = Omit<PrototypeViewerProps, "onClose"> & {
  readonly dialog: RefObject<HTMLDialogElement | null>;
};

/** 지금 보는 버전과 그것을 만든 피드백, 다른 버전으로 바꾸는 것, 돌아가는 버튼. */
function ViewerHeader(props: ViewerHeaderProps): ReactNode {
  const { instance, versions, version, onPick, dialog } = props;
  const back = useOpenDialog(dialog);
  return (
    <header className={styles.header}>
      <div className={styles.name}>
        <p>{instance.name} 버전 {version.number}</p>
        <p className={styles.origin}>{madeFrom(version, PROTOTYPE_ORIGINS)}</p>
      </div>
      <VersionPicker versions={versions} number={version.number} onPick={onPick} />
      <Button ref={back} kind="main" onClick={() => dialog.current?.close()}>
        돌아가기
      </Button>
    </header>
  );
}

/**
 * 나타나자마자 다른 것을 누를 수 없게 창을 열고, 돌려준 것을 붙인 버튼에 초점을 준다.
 * 닫으면 브라우저가 초점을 연 버튼으로 돌려준다.
 */
function useOpenDialog(
  dialog: RefObject<HTMLDialogElement | null>,
): RefObject<HTMLButtonElement | null> {
  const first = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (dialog.current?.open !== false) return;
    dialog.current.showModal();
    first.current?.focus();
  }, [dialog]);
  return first;
}
