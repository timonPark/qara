import { readFile } from "node:fs/promises";
import { expect, type Locator, type Page } from "@playwright/test";
import { test } from "./fixtures";
import {
  confirmPrdButton,
  downloadPrdButton,
  downloadPrototypeButton,
  openConfirmedPrd,
  openWrittenPrd,
  prdAbout,
  prdOf,
  prdVersion,
} from "./prd-steps";
import { documentOf, giveFeedback } from "./prototype-steps";
import { expectAlert } from "./signup-steps";
import { markRecheckElsewhere } from "./test-db";

/** 받은 파일의 이름과 내용. */
type DownloadedFile = { readonly name: string; readonly content: string };

/** 서버의 답. */
type SentAnswer = { readonly status: number; readonly headers: Readonly<Record<string, string>> };

/** 버튼을 눌러 받은 파일. */
async function downloadBy(page: Page, button: Locator): Promise<DownloadedFile> {
  const [download] = await Promise.all([page.waitForEvent("download"), button.click()]);
  return { name: download.suggestedFilename(), content: await readFile(await download.path(), "utf8") };
}

test("버튼을 누르면 PRD 와 프로토타입이 저장된 그대로 파일로 받아진다", async ({ page, qara }) => {
  const text = prdOf("**굵게** <b>태그</b> 😀");
  await openConfirmedPrd(page, qara, text);

  expect(await downloadBy(page, downloadPrdButton(page))).toEqual({ name: "독서 모임 PRD.md", content: text });
  expect(await downloadBy(page, downloadPrototypeButton(page))).toEqual({
    name: "독서 모임 프로토타입.html",
    content: documentOf("달력"),
  });
});

test("다른 창에서 확정이 풀렸으면 화면을 벗어나지 않고 할 일을 알린다", async ({ page, qara }) => {
  await openConfirmedPrd(page, qara);
  await markRecheckElsewhere(page, "prd", "prototype:version");

  await downloadPrdButton(page).click();

  await expectAlert(page, "다른 창에서 바뀐 내용이 있어 내려받지 못했어요", "화면을 새로 고쳐 주세요.");
  await expect(downloadPrdButton(page)).toBeFocused();
});

test("서버에 연결하지 못하면 알리고, 다시 누르면 받아진다", async ({ page, qara, restartServer }) => {
  await openConfirmedPrd(page, qara);
  await qara.server.stop();
  await downloadPrdButton(page).click();
  await expectAlert(page, "서버에 연결하지 못했어요", "내려받는 버튼을 다시 눌러 주세요.");

  await restartServer();

  expect((await downloadBy(page, downloadPrdButton(page))).name).toBe("독서 모임 PRD.md");
  await expect(page.getByText("서버에 연결하지 못했어요")).toHaveCount(0);
});

test("프로토타입의 내려받기 주소를 주소창에 넣어도 열리지 않고 파일로 받아진다", async ({ page, qara }) => {
  await openConfirmedPrd(page, qara);
  const { origin, pathname } = new URL(page.url());
  const address = `${origin}/api${pathname.replace(/prd$/, "downloads/prototype")}`;

  const shown = page.url();
  const [download] = await Promise.all([
    page.waitForEvent("download"),
    page.goto(address).catch((refused: Error) => expect(refused.message).toContain("Download is starting")),
  ]);

  expect(download.suggestedFilename()).toBe("독서 모임 프로토타입.html");
  expect(page.url()).toBe(shown);
  const { headers } = await sentFor(page, address);
  expect(headers["content-disposition"]).toMatch(/^attachment; /);
  expect(headers["x-content-type-options"]).toBe("nosniff");
});

test("확정하지 않은 PRD 의 내려받기 주소를 열면 409 이고, 등록되지 않은 이름은 404 다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  const { origin, pathname } = new URL(page.url());
  const downloads = `${origin}/api${pathname.replace(/prd$/, "downloads")}`;

  expect((await sentFor(page, `${downloads}/prd`)).status).toBe(409);
  expect((await sentFor(page, `${downloads}/trd`)).status).toBe(404);
});

test("이전 버전을 보고 있어도 최신 버전이 받아지고, 그렇다고 알린다", async ({ page, qara }) => {
  await openWrittenPrd(page, qara);
  const latest = prdAbout("짧은 웹앱을 만든다.");
  await giveFeedback(page, qara, "줄여 주세요", latest);
  await expect(prdVersion(page, 2)).toBeChecked();
  await confirmPrdButton(page).click();
  const note = page.getByText("내려받는 파일은 최신 버전(버전 2)입니다.");
  await expect(downloadPrdButton(page)).toBeVisible();
  await expect(note).toHaveCount(0);

  await prdVersion(page, 1).click();

  await expect(note).toBeVisible();
  expect((await downloadBy(page, downloadPrdButton(page))).content).toBe(latest);
});

/** 로그인한 채로 이 주소를 부른 답. */
async function sentFor(page: Page, address: string): Promise<SentAnswer> {
  const answer = await page.request.get(address);
  return { status: answer.status(), headers: answer.headers() };
}
