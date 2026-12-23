const ANSWER_TIMEOUT_MS = 5_000;

/** 가입을 도중에 끊으면 계정은 생겼는데 복구 코드를 보여 주지 못할 수 있어 넉넉히 기다린다. */
const POST_TIMEOUT_MS = 30_000;

/** Axum 서버를 부른다. 브라우저가 아니라 Next.js 서버에서만 부른다. 연결하지 못하면 예외가 난다. */
export function callAxum(path: string, init?: RequestInit): Promise<Response> {
  return fetch(`http://127.0.0.1:${process.env.SERVER_PORT}${path}`, {
    cache: "no-store",
    signal: AbortSignal.timeout(ANSWER_TIMEOUT_MS),
    ...init,
  });
}

/** 브라우저의 POST 요청을 Axum 서버에 넘기고 답을 돌려준다. */
export async function forwardPost(request: Request, path: string): Promise<Response> {
  try {
    const answer = await postToAxum(request, path);
    return new Response(answer.body, { status: answer.status, headers: headersForBrowser(answer) });
  } catch {
    return Response.json({ error: "server_unavailable" }, { status: 503 });
  }
}

/** 같은 본문과 쿠키로 Axum 서버를 부른다. */
async function postToAxum(request: Request, path: string): Promise<Response> {
  return callAxum(path, {
    method: "POST",
    headers: {
      "content-type": request.headers.get("content-type") ?? "",
      cookie: request.headers.get("cookie") ?? "",
    },
    body: await request.text(),
    signal: AbortSignal.timeout(POST_TIMEOUT_MS),
  });
}

/** 브라우저에 넘길 헤더. 로그인 쿠키가 여기에 실린다. */
function headersForBrowser(answer: Response): Headers {
  const cookies = answer.headers.getSetCookie();
  return new Headers(cookies.map((cookie) => ["set-cookie", cookie]));
}
