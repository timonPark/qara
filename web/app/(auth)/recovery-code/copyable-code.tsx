import { type ReactNode, useState } from "react";
import { Button } from "../../ui/button";
import styles from "../auth.module.css";

/** 복구 코드와 복사 버튼. */
export function CopyableCode({ code }: { readonly code: string }): ReactNode {
  const [copyResult, setCopyResult] = useState("");
  return (
    <>
      <output aria-label="내 복구 코드" className={styles.code}>
        {code}
      </output>
      <div className={styles.copy}>
        <Button onClick={async () => setCopyResult(await copy(code))}>코드 복사</Button>
        <span role="status">{copyResult}</span>
      </div>
    </>
  );
}

/** 클립보드에 넣고, 사용자에게 알릴 결과를 돌려준다. */
async function copy(code: string): Promise<string> {
  try {
    await navigator.clipboard.writeText(code);
    return "복사했습니다";
  } catch {
    return "복사하지 못했습니다. 코드를 직접 골라 복사해 주세요.";
  }
}
