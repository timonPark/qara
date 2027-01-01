import { expect, type Locator, type Page } from "@playwright/test";
import { setScript } from "./ai-steps";
import { lines } from "./conversation-steps";
import type { Qara } from "./fixtures";
import { documentOf, versions } from "./prototype-steps";
import { agreeInDefinition, confirm, confirmAside } from "./recheck-steps";

/** PRD 의 결론 한 문장. */
export const CONCLUSION = "모임 날짜를 한 화면에서 정하는 웹앱을 만든다.";

/** 온전한 PRD. `extra` 는 첫 절에 더할 글이다. */
export function prdOf(extra = ""): string {
  return [
    `# 독서 모임 PRD\n\n${CONCLUSION}`,
    `## 배경과 문제\n\n날짜를 못 정한다.\n\n${extra}`,
    "## 대상과 목표\n\n**모임장**을 돕는다.",
    "## MVP 범위\n\n- 달력",
    "## 사용자 흐름\n\n1. 날짜를 고른다",
    "## 기능 요구사항\n\n| 기능 | 설명 |\n|---|---|\n| 달력 | 날짜를 고른다 |",
    "## 이번에 하지 않는 것\n\n- 결제",
    "## 완료 조건\n\n- 날짜가 정해진다",
    "## 확인이 필요한 것\n\n- 몇 명까지인가",
  ].join("\n\n");
}

/** 결론만 이 문장으로 바꾼 온전한 PRD. */
export function prdAbout(conclusion: string): string {
  return prdOf().replace(CONCLUSION, conclusion);
}

/** PRD 를 쓰는 버튼. */
export function writeButton(page: Page): Locator {
  return page.getByRole("button", { name: "PRD 쓰기" });
}

/** PRD 의 결과 문서. */
export function prd(page: Page): Locator {
  return page.getByRole("article", { name: "PRD" });
}

/** PRD 단계를 확정하는 버튼. */
export function confirmPrdButton(page: Page): Locator {
  return page.getByRole("button", { name: "PRD 확정하기" });
}

/** PRD 의 이 번호의 버전을 고르는 것. */
export function prdVersion(page: Page, number: number): Locator {
  return page.getByRole("radio", { name: new RegExp(`^버전 ${number}(?!\\d)`) });
}

/** 앞의 세 단계를 확정한 새 인스턴스의, 아직 아무것도 쓰지 않은 PRD 단계를 연다. */
export async function openReadyPrd(page: Page, qara: Qara): Promise<void> {
  await agreeInDefinition(page, qara);
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await confirm(page, "문제정의", "프로토타입");
  await expect(versions(page)).toHaveCount(1);
  await confirmAside(page, "prototype", "prd");
  await expect(writeButton(page)).toBeEnabled();
}

/** 이 PRD 를 버전 1 로 쓴 PRD 단계를 연다. */
export async function openWrittenPrd(page: Page, qara: Qara, text = prdOf()): Promise<void> {
  await openReadyPrd(page, qara);
  await setScript(qara.server, { chunks: [text] });
  await writeButton(page).click();
  await expect(prd(page)).toBeVisible();
  // 대화는 PRD 다음에 읽는다. 다 읽기 전에 말을 세면 결과가 그때그때 다르다.
  await expect(lines(page).last()).toHaveText(/^AI버전 1 이 생겼습니다/);
}

/** 바뀐 앞 단계의 내용으로 PRD 를 다시 쓰는 버튼. */
export function rewriteButton(page: Page): Locator {
  return page.getByRole("button", { name: "바뀐 내용으로 다시 쓰기" });
}

/** PRD 를 내려받는 버튼. */
export function downloadPrdButton(page: Page): Locator {
  return page.getByRole("button", { name: "PRD 내려받기 (.md)" });
}

/** 프로토타입을 내려받는 버튼. */
export function downloadPrototypeButton(page: Page): Locator {
  return page.getByRole("button", { name: "프로토타입 내려받기 (.html)" });
}

/** 펼친 화면과 대화를 오가는 버튼. 지금 누르면 일어나는 일이 이름이다. */
export function unfoldingButton(page: Page, name: "대화로 돌아가기" | "전체 화면으로 보기"): Locator {
  return page.getByRole("button", { name });
}

/** 이 PRD 를 쓰고 확정해, 결과물이 화면 전체에 펼쳐진 데까지 간다. */
export async function openConfirmedPrd(page: Page, qara: Qara, text = prdOf()): Promise<void> {
  await openWrittenPrd(page, qara, text);
  await confirmPrdButton(page).click();
  await expect(downloadPrdButton(page)).toBeVisible();
}
