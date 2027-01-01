import type { Failure } from "./failure";
import { getAnswer, type Result, sendJson } from "./send-json";

/** 오래 걸리는 작업이 실패한 종류와 세부 원인. 종류는 작업마다 더해질 수 있어 닫아 두지 않는다. */
export type TaskFailure = { readonly kind: string; readonly detail: string | null };

/** 무엇으로 하는 일인지의 이름. 작업이 정하며, 이미 하던 일을 이어서 볼 때만 온다. */
type Watched = { readonly basis?: string };

/** 지금 하는 일. */
type Progress = Watched & {
  readonly step: string;
  readonly done?: number;
  readonly total?: number;
};

/** 서버가 흘려보낸 진행 알림. */
type ServerNotice =
  | { readonly event: "progress"; readonly data: Progress }
  | { readonly event: "chunk"; readonly data: { readonly text: string } }
  | { readonly event: "done"; readonly data: unknown }
  | { readonly event: "failed"; readonly data: TaskFailure & Watched }
  /** 사람이 멈췄다. */
  | { readonly event: "stopped"; readonly data: Watched };

/** 작업에서 온 알림. `refused` 는 작업을 시작하기도 전에 거절됐다는 뜻이다. */
export type Notice = ServerNotice | { readonly event: "refused"; readonly data: Failure };

/** 흐름의 끝인 알림들. */
const ENDS: readonly Notice["event"][] = ["done", "failed", "stopped"];

/** 끝을 알리지 않고 끊긴 작업. */
const CUT_OFF: Notice = { event: "failed", data: { kind: "other", detail: null } };

/**
 * 작업을 시작하고 진행 알림을 오는 대로 넘겨준다. `done`, `failed`, `stopped`, `refused` 가운데 하나로 끝난다.
 * `signal` 로 멈추면 요청을 끊고, 더 넘겨주는 것 없이 끝난다. 그때 서버의 작업도 멈추는지는 작업마다 다르다.
 */
export async function* readNotices(
  path: string,
  content: object,
  signal: AbortSignal,
): AsyncGenerator<Notice> {
  yield* noticesIn(await sendJson("POST", path, content, signal), signal);
}

/** 서버가 이미 하고 있는 작업의 진행 알림을 이어서 넘겨준다. 볼 것이 없으면 아무것도 넘겨주지 않고 끝난다. */
export async function* watchNotices(path: string, signal: AbortSignal): AsyncGenerator<Notice> {
  const watched = await getAnswer(path, signal);
  if (watched.ok && watched.value.status === 204) return;
  yield* noticesIn(watched, signal);
}

/** 이 답에 흘러오는 진행 알림들. 끝을 알리지 않고 끊기면 실패로 끝난다. */
async function* noticesIn(
  started: Result<Response>,
  signal: AbortSignal,
): AsyncGenerator<Notice> {
  if (signal.aborted) return;
  if (!started.ok) return yield { event: "refused", data: started.failure };
  if (!started.value.body) return yield { event: "refused", data: "unexpected" };
  try {
    for await (const notice of parseNotices(started.value.body)) {
      yield notice;
      if (ENDS.includes(notice.event)) return;
    }
  } catch {
    // 도중에 끊긴 것은 끝을 알리지 않고 끝난 것과 같다.
  }
  if (!signal.aborted) yield CUT_OFF;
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
