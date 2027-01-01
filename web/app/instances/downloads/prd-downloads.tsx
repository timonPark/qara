import type { ReactNode } from "react";
import { UnfoldingButton } from "../unfolding";
import { usePrd } from "../versions/prd-frame";
import { DownloadButton } from "./download-button";
import styles from "./downloads.module.css";

/** 확정한 PRD 단계의 결과물을 내려받는 버튼들. 이 단계의 결과물이 PRD 라, 그쪽이 대표 버튼이다. */
export function PrdDownloads({ instanceId }: { readonly instanceId: number }): ReactNode {
  return (
    <>
      <h3 className={styles.title}>확정한 결과물</h3>
      <LatestNote />
      <div className={styles.buttons}>
        <DownloadButton instanceId={instanceId} deliverable="prototype">
          프로토타입 내려받기 (.html)
        </DownloadButton>
        <div className={styles.main}>
          <DownloadButton instanceId={instanceId} deliverable="prd" kind="main">
            PRD 내려받기 (.md)
          </DownloadButton>
        </div>
        <UnfoldingButton />
      </div>
    </>
  );
}

/** 이전 버전을 보고 있으면, 보는 것과 받는 것이 다르다고 알린다. */
function LatestNote(): ReactNode {
  const { reading, viewed } = usePrd();
  const latest = reading.kind === "read" ? reading.latest : null;
  if (latest === null || viewed.isLatest) return null;
  return <p className={styles.note}>내려받는 파일은 최신 버전(버전 {latest.number})입니다.</p>;
}
