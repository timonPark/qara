import { type Failure, readFailure } from "./failure";

/** 오래 걸리는 작업이 실패한 종류와 세부 원인. 종류는 작업마다 더해질 수 있어 닫아 두지 않는다. */
export type TaskFailure = { readonly kind: string; readonly detail: string | null };

/** 서버가 흘려보낸 진행 알림. */
type ServerNotice =
  | {
      readonly event: "progress";
      readonly data: { readonly step: string; readonly done?: number; readonly total?: number };
    }
  | { readonly event: "chunk"; readonly data: { readonly text: string } }
  | { readonly event: "done"; readonly data: unknown }
  | { readonly event: "failed"; readonly data: TaskFailure };

/** 작업에서 온 알림. `refused` 는 작업을 시작하기도 전에 거절됐다는 뜻이다. */
export type Notice = ServerNotice | { readonly event: "refused"; readonly data: Failure };

/** 끝을 알리지 않고 끊긴 작업. */
const CUT_OFF: Notice = { event: "failed", data: { kind: "other", detail: null } };

/**
 * 작업을 시작하고 진행 알림을 오는 대로 넘겨준다. `done`, `failed`, `refused` 가운데 하나로 끝난다.
 * `signal` 로 멈추면 요청을 끊고, 더 넘겨주는 것 없이 끝난다. 서버의 작업도 멈춘다.
 */
export async function* readNotices(
  path: string,
  content: object,
  signal: AbortSignal,
): AsyncGenerator<Notice> {
  const started = await start(path, content, signal);
  if (signal.aborted) return;
  if (!(started instanceof ReadableStream)) return yield { event: "refused", data: started };
  try {
    for await (const notice of parseNotices(started)) {
      yield notice;
      if (notice.event === "done" || notice.event === "failed") return;
    }
  } catch {
    // 도중에 끊긴 것은 끝을 알리지 않고 끝난 것과 같다.
  }
  if (!signal.aborted) yield CUT_OFF;
}

/** 작업을 부탁한다. 거절됐으면 이유를 돌려준다. */
async function start(
  path: string,
  content: object,
  signal: AbortSignal,
): Promise<ReadableStream<Uint8Array<ArrayBuffer>> | Failure> {
  try {
    const headers = { "content-type": "application/json" };
    const body = JSON.stringify(content);
    const response = await fetch(path, { method: "POST", headers, body, signal });
    if (!response.ok) return readFailure(response);
    return response.body ?? "unexpected";
  } catch {
    return "server-down";
  }
}

/** 흘러오는 글을 빈 줄마다 잘라 알림으로 읽는다. */
async function* parseNotices(
  body: ReadableStream<Uint8Array<ArrayBuffer>>,
): AsyncGenerator<ServerNotice> {
  const reader = body.pipeThrough(new TextDecoderStream()).getReader();
  let rest = "";
  for (let read = await reader.read(); !read.done; read = await reader.read()) {
    const blocks = (rest + read.value).split("\n\n");
    rest = blocks.pop() ?? "";
    for (const block of blocks) {
      const notice = parseNotice(block);
      if (notice) yield notice;
    }
  }
}

/** 알림 하나를 읽는다. 연결을 붙들어 두려고 보내는 빈 줄은 알림이 아니다. */
function parseNotice(block: string): ServerNotice | null {
  const lines = block.split("\n");
  const valueOf = (name: string): string | undefined =>
    lines.find((line) => line.startsWith(`${name}: `))?.slice(name.length + 2);
  const [event, data] = [valueOf("event"), valueOf("data")];
  // 알림의 모양은 서버의 `notices` 모듈과의 약속이다.
  return event && data ? ({ event, data: JSON.parse(data) } as ServerNotice) : null;
}
