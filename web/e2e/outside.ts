import { once } from "node:events";
import { createServer } from "node:http";

/** qara 밖의 서버. 프로토타입이 무엇을 보냈는지 본다. */
export type Outside = {
  readonly url: string;
  /** 지금까지 받은 요청의 주소들. */
  readonly received: readonly string[];
  readonly stop: () => void;
};

/** 어떤 요청에도 답하는 바깥 서버를 켠다. */
export async function startOutside(): Promise<Outside> {
  const received: string[] = [];
  const server = createServer((request, response) => {
    received.push(request.url ?? "");
    response.writeHead(200, { "access-control-allow-origin": "*", "content-type": "text/html" });
    response.end("바깥");
  }).listen(0, "127.0.0.1");
  await once(server, "listening");
  const address = server.address();
  if (address === null || typeof address === "string") throw new Error("포트를 얻지 못했다");
  const stop = (): void => {
    server.closeAllConnections();
    server.close();
  };
  return { url: `http://127.0.0.1:${address.port}`, received, stop };
}
