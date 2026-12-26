import { expect, type Page } from "@playwright/test";
import { expectStarted } from "./conversation-steps";
import { test } from "./fixtures";
import { instanceLinks, openNewInstance } from "./instance-steps";
import { heading, newEmail, signUp } from "./signup-steps";

/** 새 계정으로 인스턴스를 만든 뒤 로그아웃된 것처럼 한다. 첫 답이 오기 전이면 앱이 로그인 화면을 열므로 기다린다. */
async function openThenLogOut(page: Page, webUrl: string): Promise<void> {
  await openNewInstance(page, webUrl);
  await expectStarted(page);
  await page.context().clearCookies();
}

/** 찾을 수 없다고 하는지 본다. */
async function expectNotFound(page: Page, url: string): Promise<void> {
  await page.goto(url);
  await expect(heading(page, "찾을 수 없어요")).toBeVisible();
}

test("다른 계정의 인스턴스 주소는 없는 번호와 똑같이 찾을 수 없다고 한다", async ({ page, qara }) => {
  await openThenLogOut(page, qara.web.url);
  const others = page.url();
  await signUp(page, qara.web.url, newEmail());

  await expectNotFound(page, `${qara.web.url}/instances/0`);
  const unknown = await page.getByRole("main").innerText();
  for (const url of [others, `${others}/problem`]) {
    await expectNotFound(page, url);
    expect(await page.getByRole("main").innerText()).toBe(unknown);
  }
});

test("주소가 틀리면 찾을 수 없다고 하고, 목록으로 갈 수 있다", async ({ page, qara }) => {
  await openNewInstance(page, qara.web.url);
  const mine = page.url();

  for (const wrong of [`${mine}/unknown`, `${mine}/toString`]) await expectNotFound(page, wrong);
  for (const id of ["abc", "%2e%2e%2fhealth", "99999999999999999999"]) {
    await expectNotFound(page, `${qara.web.url}/instances/${id}`);
  }
  await page.getByRole("link", { name: "목록으로" }).click();
  await expect(instanceLinks(page)).toHaveCount(1);
});

test("다른 계정의 목록에는 내 인스턴스가 없다", async ({ page, qara }) => {
  await openThenLogOut(page, qara.web.url);

  await signUp(page, qara.web.url, newEmail());

  await expect(page.getByText("아직 인스턴스가 없습니다.")).toBeVisible();
});
