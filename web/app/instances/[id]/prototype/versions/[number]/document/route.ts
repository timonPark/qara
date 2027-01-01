import { callAxum } from "../../../../../../axum";

/**
 * AI 가 쓴 HTML 을 가둔다. 이 문서는 qara 와 다른 곳에서 온 것으로 다뤄져 쿠키와 qara 화면을 읽지 못하고,
 * 문서 안에 적힌 스크립트와 스타일, 문서에 담긴 그림과 글꼴 말고는 아무것도 불러오거나 보내지 못한다.
 */
const CAGE = [
  "sandbox allow-scripts allow-forms",
  "default-src 'none'",
  "script-src 'unsafe-inline'",
  "style-src 'unsafe-inline'",
  "img-src data:",
  "font-src data:",
  "form-action 'none'",
  "base-uri 'none'",
  "frame-ancestors 'self'",
].join("; ");

/** 문서와 오류에 똑같이 붙이는 헤더. */
const HEADERS: Readonly<Record<string, string>> = {
  "content-type": "text/html; charset=utf-8",
  "content-security-policy": CAGE,
  "x-content-type-options": "nosniff",
  "referrer-policy": "no-referrer",
  "cache-control": "no-store",
};

type DocumentContext = {
  readonly params: Promise<{ readonly id: string; readonly number: string }>;
};

/** 프로토타입 문서. 내 인스턴스의 것만 열린다. 보기 창의 프레임이 부른다. */
export async function GET(request: Request, { params }: DocumentContext): Promise<Response> {
  const { id, number } = await params;
  const stage = `/instances/${encodeURIComponent(id)}/stages/prototype`;
  const cookie = request.headers.get("cookie") ?? "";
  try {
    const path = `${stage}/versions/${encodeURIComponent(number)}`;
    const answer = await callAxum(path, { headers: { cookie } });
    if (!answer.ok) return refuse(answer.status);
    const version: { readonly body: string } = await answer.json();
    return new Response(version.body, { headers: HEADERS });
  } catch {
    return refuse(503);
  }
}

/** 기다려도 열리지 않는 까닭. */
const REASONS: Readonly<Partial<Record<number, string>>> = {
  401: "로그인이 풀렸습니다. 다시 로그인한 뒤 열어 주세요.",
  404: "프로토타입을 찾을 수 없습니다.",
};

/** 문서 대신 보일 글. 프레임 안에 보이므로 다른 화면으로 보내지 않는다. */
function refuse(status: number): Response {
  const why = REASONS[status] ?? "프로토타입을 불러오지 못했습니다. 잠시 뒤 다시 열어 주세요.";
  const page = `<!DOCTYPE html><html lang="ko"><title>qara</title><p>${why}</p></html>`;
  return new Response(page, { status, headers: HEADERS });
}
