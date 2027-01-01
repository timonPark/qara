import { expect, type Locator, type Page } from "@playwright/test";
import { setScript } from "./ai-steps";
import type { Qara } from "./fixtures";
import { documentOf, makeButton, versions } from "./prototype-steps";
import { agreeInDefinition, confirm } from "./recheck-steps";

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

/** PRD 를 쓰는 버튼. */
export function writeButton(page: Page): Locator {
  return page.getByRole("button", { name: "PRD 쓰기" });
}

/** PRD 의 결과 문서. */
export function prd(page: Page): Locator {
  return page.getByRole("article", { name: "PRD" });
}

/** 앞의 세 단계를 확정한 새 인스턴스의 PRD 단계를 연다. */
export async function openReadyPrd(page: Page, qara: Qara): Promise<void> {
  await agreeInDefinition(page, qara);
  await confirm(page, "문제정의", "프로토타입");
  await setScript(qara.server, { chunks: [documentOf("달력")] });
  await makeButton(page).click();
  await expect(versions(page)).toHaveCount(1);
  await confirm(page, "프로토타입", "PRD");
  await expect(writeButton(page)).toBeEnabled();
}

/** 이 PRD 를 버전 1 로 쓴 PRD 단계를 연다. */
export async function openWrittenPrd(page: Page, qara: Qara, text = prdOf()): Promise<void> {
  await openReadyPrd(page, qara);
  await setScript(qara.server, { chunks: [text] });
  await writeButton(page).click();
  await expect(prd(page)).toBeVisible();
}
