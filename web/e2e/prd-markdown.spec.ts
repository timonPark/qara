import { expect } from "@playwright/test";
import { test } from "./fixtures";
import { openWrittenPrd, prd, prdOf } from "./prd-steps";

test("PRD 에 든 태그와 그림은 글자로만 보이고 요청이 나가지 않는다", async ({ page, qara, outside }) => {
  const sent: string[] = [];
  page.on("request", (request) => sent.push(request.url()));
  const tags = [
    `<script>document.title = "바뀜"; fetch("${outside.url}/script")</script>`,
    `글 안의 <img src="${outside.url}/inline" onerror="document.title='바뀜'"> 태그`,
  ];
  await openWrittenPrd(page, qara, prdOf([...tags, `![달력 그림](${outside.url}/image)`].join("\n\n")));

  for (const tag of tags) await expect(prd(page)).toContainText(tag);
  await expect(prd(page)).toContainText("달력 그림");
  await expect(prd(page).locator("script, img")).toHaveCount(0);
  await expect(page).not.toHaveTitle("바뀜");
  await page.waitForLoadState("networkidle");
  expect(sent.filter((url) => url.startsWith(outside.url))).toEqual([]);
  expect(outside.received).toEqual([]);
});

test("http 와 https 주소만 눌리는 링크가 된다", async ({ page, qara }) => {
  const addresses = [
    "[웹](https://example.com/a)",
    "[스크립트](javascript:alert(1))",
    "[데이터](data:text/html,x)",
    "[메일](mailto:a@example.com)",
    "[안쪽](/settings/ai)",
    "[생략](//example.com)",
  ];
  await openWrittenPrd(page, qara, prdOf(addresses.join(" ")));

  await expect(prd(page)).toContainText("웹 스크립트 데이터 메일 안쪽 생략");
  await expect(prd(page).locator("a")).toHaveCount(1);
  const link = prd(page).getByRole("link", { name: "웹" });
  await expect(link).toHaveAttribute("href", "https://example.com/a");
  await expect(link).toHaveAttribute("rel", "noreferrer");
  // 누르지 않은 링크의 주소를 브라우저가 미리 찾으면, 그 이름이 바깥으로 나간다.
  const response = await page.reload();
  expect(response?.headers()["x-dns-prefetch-control"]).toBe("off");
});

test("좁은 화면에서는 표의 낱말이 꺾이지 않고 표만 옆으로 넘어간다", async ({ page, qara }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const cells = ["번호", "쓰는사람", "요구사항", "화면이름", "저장하는것", "알려주는것", "확인방법"];
  const row = `| ${cells.join(" | ")} |`;
  await openWrittenPrd(page, qara, prdOf(`${row}\n|${"---|".repeat(cells.length)}\n${row}`));

  const table = prd(page).getByRole("table").first();
  const sizes = await table.evaluate((one) => ({
    lines: one.querySelector("th")?.getClientRects()[0]?.height ?? 0,
    isWider: one.scrollWidth > (one.parentElement?.clientWidth ?? 0),
    pageFits: document.documentElement.scrollWidth <= window.innerWidth,
  }));
  expect(sizes.lines).toBeLessThan(50);
  expect(sizes).toMatchObject({ isWider: true, pageFits: true });
});
