import { expect, type Page } from "@playwright/test";
import { openAiSettings, save, setScript } from "./ai-steps";
import { test } from "./fixtures";

/** Claude 말고 구독으로 쓰는 AI 와, 화면이 안내할 것. */
const OTHERS = [
  {
    provider: "OpenAI",
    fixture: "codex",
    name: "Codex",
    install: "curl -fsSL https://chatgpt.com/codex/install.sh | sh",
    installDocs: "https://learn.chatgpt.com/docs/codex/cli",
    login: "codex login",
    loginDocs: "https://learn.chatgpt.com/docs/auth",
    pathVariable: "QARA_CODEX_BIN",
  },
  {
    provider: "Gemini",
    fixture: "agy",
    name: "Antigravity CLI",
    install: "curl -fsSL https://antigravity.google/cli/install.sh | bash",
    installDocs: "https://antigravity.google/docs/install?tab=cli",
    login: "agy login",
    loginDocs: "https://antigravity.google/docs/install?tab=cli",
    pathVariable: "QARA_AGY_BIN",
  },
] as const;

/** AI 설정 화면에서 이 AI 를 고르고, 구독 연결의 상태를 다 읽을 때까지 기다린다. 답변 수준은 통한다. */
async function chooseProvider(page: Page, webUrl: string, provider: string): Promise<void> {
  await openAiSettings(page, webUrl);
  await page.getByRole("radio", { name: provider }).check();
  await expect(page.getByText(/가 설치돼 (있|있지 않)습니다\./)).toBeVisible();
  await expect(page.getByText("지금 연결에서는 답변 수준이 통하지 않습니다.")).toHaveCount(0);
}

for (const other of OTHERS) {
  const { provider, name } = other;

  test(`${provider} 를 고르면 구독이 골라져 있고 ${name} 의 상태와 방법만 보인다`, async ({ page, qara, codex, agy }) => {
    const cli = { codex, agy }[other.fixture];
    await cli.uninstall();
    await chooseProvider(page, qara.web.url, provider);

    await expect(page.getByRole("radio", { name: "구독" })).toBeChecked();
    await expect(page.getByLabel(/^(API 키|모델 이름)$/)).toHaveCount(0);
    await expect(page.getByText(`! ${name} 가 설치돼 있지 않습니다.`)).toBeVisible();
    await expect(page.getByText(other.install, { exact: true })).toBeVisible();
    await expect(page.getByText(other.pathVariable)).toBeVisible();
    const installDocs = page.getByRole("link", { name: "공식 문서에서 설치하는 방법 보기" });
    await expect(installDocs).toHaveAttribute("href", other.installDocs);
    await expect(page.getByText(/Claude Code|claude/)).toHaveCount(0);

    await cli.install();
    await cli.setLoggedIn(false);
    await page.getByRole("button", { name: "설치와 로그인 다시 확인" }).click();

    await expect(page.getByText(`✓ ${name} 가 설치돼 있습니다.`)).toBeVisible();
    await expect(page.getByText(other.login, { exact: true })).toBeVisible();
    const loginDocs = page.getByRole("link", { name: "공식 문서에서 로그인하는 방법 보기" });
    await expect(loginDocs).toHaveAttribute("href", other.loginDocs);
  });

  test(`${provider} 를 구독으로 저장하고 연결을 확인한다`, async ({ page, qara }) => {
    await chooseProvider(page, qara.web.url, provider);
    await save(page);

    await page.getByRole("button", { name: "연결 확인" }).click();
    await expect(page.getByText("✓ 연결됐습니다.")).toBeVisible();

    for (const [detail, command] of [
      ["cli_logged_out", other.login],
      ["cli_missing", other.install],
    ] as const) {
      await setScript(qara.server, { failure: { kind: "cli_unavailable", detail } });
      await page.getByRole("button", { name: "연결 확인" }).click();
      await expect(page.getByText(command, { exact: true })).toBeVisible();
    }
  });
}
