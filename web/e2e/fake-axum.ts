import { once } from "node:events";
import { createServer, type IncomingMessage, type Server } from "node:http";
import { freePort } from "./local-process";

/** 진짜 서버로는 만들기 어려운 답을 하는 가짜 Axum. */
export type FakeAxum = {
  readonly port: number;
  /** 지금까지 받은 요청. */
  readonly requests: readonly IncomingMessage[];
  readonly stop: () => void;
};

/** 가짜 Axum 이 할 답. */
export type FakeAnswer = {
  readonly status: number;
  readonly body: string;
  /** 이 주소들에는 200 으로 이 본문을 답한다. */
  readonly bodies?: Readonly<Record<string, string>>;
};

const HEALTHY: FakeAnswer = { status: 200, body: JSON.stringify({ server: "ok", db: "ok" }) };

/** `/health` 에는 연결됐다고, 나머지에는 정해 준 답을 한다. */
export async function startFakeAxum(answer: FakeAnswer): Promise<FakeAxum> {
  const requests: IncomingMessage[] = [];
  const server = createServer((request, response) => {
    requests.push(request);
    const { status, body } = answerTo(request.url ?? "", answer);
    response.writeHead(status).end(body);
  });
  const port = await freePort();
  await once(server.listen(port, "127.0.0.1"), "listening");
  return { port, requests, stop: () => stopNow(server) };
}

/** 이 주소에 할 답. */
function answerTo(url: string, answer: FakeAnswer): FakeAnswer {
  if (url === "/health") return HEALTHY;
  const body = answer.bodies?.[url];
  return body === undefined ? answer : { status: 200, body };
}

/** 열린 연결을 기다리지 않고 끈다. */
function stopNow(server: Server): void {
  server.closeAllConnections();
  server.close();
}
