import { type ReactNode, useState } from "react";
import type { Failure } from "../../failure";
import { getFile } from "../../send-json";
import { Button } from "../../ui/button";
import { DownloadTroubleAlert } from "./download-trouble-alert";
import styles from "./downloads.module.css";
import { saveFile } from "./save-file";

/** 내려받을 수 있는 결과물의 이름. 서버의 `downloads` 모듈에 등록된 것이다. */
type Deliverable = "prototype" | "prd";

/** 어느 인스턴스의 어느 결과물인가. */
type DownloadAddress = { readonly instanceId: number; readonly deliverable: Deliverable };

type DownloadButtonProps = DownloadAddress & {
  /** 대표 버튼은 한 화면에 하나만 둔다. */
  readonly kind?: "main" | "plain";
  /** 버튼 이름. */
  readonly children: ReactNode;
};

/** 확정한 결과물을 파일로 받는 버튼. 버튼들을 늘어놓은 줄에 둔다. 받지 못하면 그 줄 아래에 알린다. */
export function DownloadButton({ kind, children, ...address }: DownloadButtonProps): ReactNode {
  const { busy, failure, download } = useDownload(address);
  return (
    <>
      <Button kind={kind} busy={busy} onClick={() => void download()}>
        {children}
      </Button>
      {failure && (
        <div className={styles.trouble}>
          <DownloadTroubleAlert failure={failure} />
        </div>
      )}
    </>
  );
}

type DownloadState = {
  readonly busy: boolean;
  /** 마지막으로 받지 못한 이유. */
  readonly failure: Failure | null;
  readonly download: () => Promise<void>;
};

/** 결과물을 받아 파일로 저장한다. */
function useDownload({ instanceId, deliverable }: DownloadAddress): DownloadState {
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<Failure | null>(null);
  async function download(): Promise<void> {
    setBusy(true);
    setFailure(null);
    const file = await getFile(`/api/instances/${instanceId}/downloads/${deliverable}`);
    if (file.ok) saveFile(file.value);
    else setFailure(file.failure);
    setBusy(false);
  }
  return { busy, failure, download };
}
