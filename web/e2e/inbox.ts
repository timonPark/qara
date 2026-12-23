import { once } from "node:events";
import { createServer, type Socket } from "node:net";
import { expect } from "@playwright/test";
import { freePort } from "./local-process";

/** 메일을 보내는 qara 의 계정. */
export const SENDER = { address: "qara@example.com", password: "abcd efgh ijkl mnop" } as const;

/** 진짜 메일을 보내지 않도록 대신 받는 가짜 메일 서버. */
export type Inbox = {
  readonly url: string;
  /** 이 주소로 온 메일의 본문들. */
  readonly mailsTo: (email: string) => readonly string[];
  /** 이제부터 로그인을 거절해 메일을 보낼 수 없게 한다. */
  readonly goDown: () => void;
  readonly stop: () => void;
};

/** 비어 있는 포트로 띄운다. */
export async function openInbox(): Promise<Inbox> {
  const mails: string[] = [];
  let down = false;
  const server = createServer((socket) => receive(socket, mails, () => down));
  const port = await freePort();
  await once(server.listen(port, "127.0.0.1"), "listening");
  return {
    url: `smtp://127.0.0.1:${port}`,
    mailsTo: (email) => mails.filter((mail) => mail.includes(`To: ${email}\r\n`)).map(bodyOf),
    goDown: () => {
      down = true;
    },
    stop: () => server.close(),
  };
}

/** 한 연결로 온 메일을 받는다. 본문이 끝날 때까지는 답하지 않는다. */
function receive(socket: Socket, mails: string[], isDown: () => boolean): void {
  let mail: string | null = null;
  socket.on("error", () => socket.destroy());
  socket.write("220 fake\r\n");
  socket.on("data", (chunk) => {
    if (mail === null) {
      const command = String(chunk).slice(0, 4);
      if (command === "DATA") mail = "";
      socket.write(command === "AUTH" && isDown() ? "535 bad credentials\r\n" : answerTo(command));
      return;
    }
    mail += String(chunk);
    if (!mail.endsWith("\r\n.\r\n")) return;
    mails.push(mail);
    mail = null;
    socket.write("250 ok\r\n");
  });
}

/** 명령에 할 답. */
function answerTo(command: string): string {
  if (command === "EHLO") return "250-fake\r\n250 AUTH PLAIN\r\n";
  if (command === "AUTH") return "235 ok\r\n";
  return command === "DATA" ? "354 go\r\n" : "250 ok\r\n";
}

/** 메일의 본문. 한글이 있어 base64 로 온다. */
function bodyOf(mail: string): string {
  return Buffer.from(mail.slice(mail.indexOf("\r\n\r\n")), "base64").toString();
}

/** 이 주소로 온 `count` 번째 메일을 기다렸다가 코드를 꺼낸다. */
export async function codeFrom(inbox: Inbox, email: string, count = 1): Promise<string> {
  await expect.poll(() => inbox.mailsTo(email).length).toBe(count);
  const code = /^\d{6}$/m.exec(inbox.mailsTo(email)[count - 1])?.[0];
  if (!code) throw new Error("메일에 코드가 없다");
  return code;
}
