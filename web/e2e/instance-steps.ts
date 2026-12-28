import { expect, type Locator, type Page } from "@playwright/test";
import { heading, newEmail, signUp } from "./signup-steps";

export const STAGES = ["문제인식", "문제정의", "프로토타입", "PRD", "TRD", "디자인"] as const;

/** 새 인스턴스에 넣는 값. */
type InstanceInput = { readonly name: string; readonly why: string };

/** 만들어지는 값. */
export const READING_CLUB: InstanceInput = { name: "독서 모임", why: "모임 날짜를 못 정해요" };

/** 새 인스턴스의 폼을 연다. 화면의 코드가 오기 전에 누른 것은 사라지므로, 열릴 때까지 누른다. */
export async function openForm(page: Page): Promise<void> {
  const name = page.getByLabel("앱 이름");
  await expect(async () => {
    if (!(await name.isVisible())) await page.getByRole("button", { name: "새 인스턴스" }).click();
    await expect(name).toBeVisible({ timeout: 500 });
  }).toPass();
}

/** 열린 폼을 채운다. */
export async function fillForm(page: Page, { name, why }: InstanceInput): Promise<void> {
  await page.getByLabel("앱 이름").fill(name);
  await page.getByLabel("지금 불편한 점").fill(why);
}

/** 폼을 보내는 버튼. */
export function createButton(page: Page): Locator {
  return page.getByRole("button", { name: "인스턴스 만들기" });
}

/** 첫 화면에서 인스턴스를 만들어 작업 화면까지 간다. */
export async function createInstance(page: Page, input: InstanceInput): Promise<void> {
  await openForm(page);
  await fillForm(page, input);
  await createButton(page).click();
  await expect(heading(page, input.name)).toBeVisible();
}

/** 새 계정으로 가입해 인스턴스를 하나 만들고 작업 화면까지 간다. */
export async function openNewInstance(page: Page, webUrl: string): Promise<void> {
  await signUp(page, webUrl, newEmail());
  await createInstance(page, READING_CLUB);
}

/** 단계 막대의 단계들. */
export function stageLinks(page: Page): Locator {
  return page.getByRole("navigation", { name: "단계" }).getByRole("link");
}

/** 목록의 인스턴스들. */
export function instanceLinks(page: Page): Locator {
  return page.getByRole("list", { name: "내 인스턴스" }).getByRole("link");
}

/** 디자인 시스템의 대표 색 `--color-primary`. */
export const PRIMARY = "rgb(47, 103, 105)";

/** 화면에 있는 켜진 대표 버튼들의 이름. */
export function mainButtons(page: Page): Promise<readonly (string | null)[]> {
  return page.getByRole("button").evaluateAll(
    (buttons, primary) =>
      buttons.filter((one) => getComputedStyle(one).color === primary).map((one) => one.textContent),
    PRIMARY,
  );
}
