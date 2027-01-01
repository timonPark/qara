const ANSWER_TIMEOUT_MS = 5_000;

/** 서버가 메일을 보내는 동안에도 끊지 않게 넉넉히 기다린다. */
const FORWARD_TIMEOUT_MS = 30_000;

/** Axum 서버를 부른다. 브라우저가 아니라 Next.js 서버에서만 부른다. 연결하지 못하면 예외가 난다. */
export function callAxum(path: string, init?: RequestInit): Promise<Response> {
  return fetch(`http://127.0.0.1:${process.env.SERVER_PORT}${path}`, {
    cache: "no-store",
    signal: AbortSignal.timeout(ANSWER_TIMEOUT_MS),
    ...init,
  });
}

/** 브라우저의 요청을 같은 방법으로 Axum 서버에 넘기고 답을 돌려준다. */
export async function forward(request: Request, path: string): Promise<Response> {
  try {
    const answer = await sendToAxum(request, path, AbortSignal.timeout(FORWARD_TIMEOUT_MS));
    return new Response(answer.body, { status: answer.status, headers: headersForBrowser(answer) });
  } catch {
    return Response.json({ error: "server_unavailable" }, { status: 503 });
  }
}

/**
 * 브라우저의 요청을 Axum 서버에 넘기고, 흘러오는 진행 알림을 모으지 않고 오는 대로 돌려준다.
 * 브라우저가 끊으면 Axum 서버와의 연결도 끊는다. 얼마나 기다릴지는 Axum 서버가 정한다.
 */
export async function forwardStream(request: Request, path: string): Promise<Response> {
  try {
    const answer = await sendToAxum(request, path, request.signal);
    const headers = {
      "content-type": answer.headers.get("content-type") ?? "",
      "cache-control": "no-cache",
    };
    return new Response(answer.body, { status: answer.status, headers });
  } catch {
    return Response.json({ error: "server_unavailable" }, { status: 503 });
  }
}

/** 파일로 받게 하는 헤더. 하나라도 빠지면 AI 가 쓴 HTML 이 qara 의 주소에서 열릴 수 있다. */
const FILE_HEADERS = ["content-type", "content-disposition", "x-content-type-options", "cache-control"] as const;

/** 브라우저의 요청을 Axum 서버에 넘기고, 내려받는 파일을 그 이름과 종류까지 그대로 돌려준다. 파일로 받게 할 수 없는 답은 넘기지 않는다. */
export async function forwardFile(request: Request, path: string): Promise<Response> {
  try {
    const answer = await sendToAxum(request, path, AbortSignal.timeout(FORWARD_TIMEOUT_MS));
    if (!answer.ok) return new Response(answer.body, { status: answer.status });
    const headers = FILE_HEADERS.map((name) => [name, answer.headers.get(name) ?? ""]);
    if (headers.some(([, value]) => value === "")) return Response.json({ error: "internal" }, { status: 500 });
    return new Response(answer.body, { status: answer.status, headers: Object.fromEntries(headers) });
  } catch {
    return Response.json({ error: "server_unavailable" }, { status: 503 });
  }
}

/** 같은 본문과 쿠키로 Axum 서버를 부른다. */
async function sendToAxum(request: Request, path: string, signal: AbortSignal): Promise<Response> {
  return callAxum(path, {
    method: request.method,
    headers: {
      "content-type": request.headers.get("content-type") ?? "",
      cookie: request.headers.get("cookie") ?? "",
    },
    // GET 에 본문을 붙이면 빈 글자여도 fetch 가 거절한다.
    body: request.method === "GET" ? undefined : await request.text(),
    signal,
  });
}

/** 브라우저에 넘길 헤더. 로그인 쿠키가 여기에 실린다. */
function headersForBrowser(answer: Response): Headers {
  const cookies = answer.headers.getSetCookie();
  return new Headers(cookies.map((cookie) => ["set-cookie", cookie]));
}
