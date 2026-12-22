#!/usr/bin/env node
// README.md 의 ERD 와 이슈 순서 그림을 다시 만든다. README 의 표시(<!-- 이름:시작 --> ~ <!-- 이름:끝 -->) 사이만 바꾼다.
//   ERD: docs/qara-data-model.md 의 관계와 표에서 만든다.
//   이슈 순서: 에픽마다 scripts/issue-graph.sh 로 docs/issue-order/epic-<번호>.html 을 쓰고, 그 안의 그림을 .svg 로 뽑는다.
//             GitHub 의 README 는 HTML 을 보여 주지 못하므로 README 에는 .svg 를 넣는다.
// 사용: scripts/readme-diagrams.mjs   (gh, jq 가 필요하다)
import { execFile, execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { promisify } from "node:util";

process.chdir(path.join(import.meta.dirname, ".."));
const ORDER_DIR = "docs/issue-order";

function erd() {
  const doc = readFileSync("docs/qara-data-model.md", "utf8");
  const relations = doc.match(/```mermaid\nerDiagram\n([\s\S]*?)```/)?.[1];
  if (!relations) throw new Error("데이터 설계 문서에서 관계를 찾지 못했다");
  const tables = doc.split(/^#### /m).slice(1).map((section) => {
    const fields = [...section.matchAll(/^\| `(\w+)` \| `([^`]+)` \|(.*)\|$/gm)].map(([, name, type, rest]) => {
      const [, pk, , description] = rest.split("|").map((cell) => cell.trim());
      const keys = [pk === "PK" && "PK", /→ \w+\.id/.test(description) && "FK"].filter(Boolean);
      // Mermaid 는 자료형에 쉼표를 받지 않는다: numeric(3,1) → numeric
      return `    ${type.replace(/\(.*,.*\)/, "")} ${name} ${keys.join(", ")}`.trimEnd();
    });
    return `  ${section.match(/^\w+/)[0]} {\n${fields.join("\n")}\n  }`;
  });
  return `\`\`\`mermaid\nerDiagram\n${relations}${tables.join("\n")}\n\`\`\``;
}

async function issueOrder() {
  const epics = JSON.parse(
    execFileSync("gh", ["issue", "list", "--label", "epic", "--state", "all", "--limit", "100", "--json", "number,title"]),
  ).sort((a, b) => a.number - b.number);
  mkdirSync(ORDER_DIR, { recursive: true });
  const blocks = await Promise.all(
    epics.map(async ({ number, title }) => {
      const file = `${ORDER_DIR}/epic-${number}`;
      await promisify(execFile)("scripts/issue-graph.sh", [String(number), `${file}.html`]);
      const html = readFileSync(`${file}.html`, "utf8");
      const style = html.match(/<style>[\s\S]*?<\/style>/)[0];
      const svg = html.match(/<svg [\s\S]*?<\/svg>/)[0];
      const font = 'svg { font-family: -apple-system, "Segoe UI", Helvetica, Arial, sans-serif; }';
      const background = '<rect width="100%" height="100%" style="fill: var(--bg)"/>';
      writeFileSync(
        `${file}.svg`,
        svg.replace(/^<svg [^>]*>/, (tag) => `${tag}\n${style.replace("</style>", `${font}\n</style>`)}\n${background}`) + "\n",
      );
      const name = title.replace(/^\[EPIC\] /, "");
      return [
        `<details>\n<summary>#${number} ${name}</summary>\n`,
        `![#${number} ${name}의 하위 이슈 순서](${file}.svg)\n`,
        `[HTML 로 보기](${file}.html) (내려받아 브라우저로 엽니다)\n\n</details>`,
      ].join("\n");
    }),
  );
  return blocks.join("\n\n");
}

function fill(readme, name, content) {
  const block = new RegExp(`(<!-- ${name}:시작 -->\n)[\\s\\S]*?(<!-- ${name}:끝 -->)`);
  if (!block.test(readme)) throw new Error(`README.md 에 ${name} 표시가 없다`);
  return readme.replace(block, (_, start, end) => `${start}\n${content}\n\n${end}`);
}

const order = await issueOrder();
const readme = readFileSync("README.md", "utf8");
writeFileSync("README.md", fill(fill(readme, "ERD", erd()), "이슈 순서", order));
