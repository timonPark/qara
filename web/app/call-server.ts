/** Axum 서버를 부른다. 브라우저가 아니라 Next.js 서버에서만 부른다. 연결하지 못하면 예외가 난다. */
export function callServer(path: string, init?: RequestInit): Promise<Response> {
  return fetch(`http://127.0.0.1:${process.env.SERVER_PORT}${path}`, {
    cache: "no-store",
    signal: AbortSignal.timeout(5000),
    ...init,
  });
}

/** 브라우저의 POST 요청을 본문과 쿠키까지 Axum 서버에 넘기고, 답과 새 쿠키를 돌려준다. */
export async function forwardPost(request: Request, path: string): Promise<Response> {
  let response: Response;
  try {
    response = await callServer(path, {
      method: "POST",
      headers: {
        "content-type": request.headers.get("content-type") ?? "",
        cookie: request.headers.get("cookie") ?? "",
      },
      body: await request.text(),
      // 도중에 끊으면 계정은 생겼는데 복구 코드를 보여 주지 못할 수 있어 넉넉히 기다린다.
      signal: AbortSignal.timeout(30_000),
    });
  } catch {
    return Response.json({ error: "server_unavailable" }, { status: 503 });
  }
  const headers = new Headers({ "cache-control": "no-store" });
  const contentType = response.headers.get("content-type");
  if (contentType !== null) headers.set("content-type", contentType);
  for (const cookie of response.headers.getSetCookie()) headers.append("set-cookie", cookie);
  return new Response(response.body, { status: response.status, headers });
}
