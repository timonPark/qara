import type { ReceivedFile } from "../../send-json";

/** 브라우저가 파일을 저장하기 시작할 때까지 넉넉히 기다리는 시간. */
const SAVING_MS = 10_000;

/** 받은 파일을 브라우저가 내 컴퓨터에 저장하게 한다. */
export function saveFile({ name, content }: ReceivedFile): void {
  // AI 가 쓴 HTML 이 qara 의 주소에서 열리지 않게, 종류를 지워 저장만 할 수 있게 한다.
  const url = URL.createObjectURL(new Blob([content], { type: "application/octet-stream" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), SAVING_MS);
}
