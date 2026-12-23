import { expect } from "@playwright/test";
import { aiCalls, chooseMethod, openAiSettings, setScript } from "./ai-steps";
import { test } from "./fixtures";
import { expectAlert } from "./signup-steps";

test("구독이 골라져 있으면 Claude Code 가 설치되고 로그인돼 있는지 보이고, AI 는 부르지 않는다", async ({
  page,
  qara,
  cli,
}) => {
  await openAiSettings(page, qara.web.url);

  const status = page.getByRole("status");
  await expect(status.getByText("✓ Claude Code 가 설치돼 있습니다.")).toBeVisible();
  await expect(status.getByText("✓ 구독 계정으로 로그인돼 있습니다.")).toBeVisible();
  expect(new Set(await cli.commands())).toEqual(new Set(["--version", "auth"]));
  expect(await aiCalls(qara.server)).toEqual([]);
});

test("설치돼 있지 않으면 설치하는 방법을 알려 주고, 설치한 뒤 그 자리에서 다시 확인할 수 있다", async ({
  page,
  qara,
  cli,
}) => {
  await cli.uninstall();
  await openAiSettings(page, qara.web.url);

  await expect(page.getByRole("status").getByText("! Claude Code 가 설치돼 있지 않습니다.")).toBeVisible();
  await expect(page.getByText("curl -fsSL https://claude.ai/install.sh | bash")).toBeVisible();
  const docs = page.getByRole("link", { name: "공식 문서에서 설치하는 방법 보기" });
  await expect(docs).toHaveAttribute("href", "https://code.claude.com/docs/en/setup");
  await expect(page.getByText("QARA_CLAUDE_BIN")).toBeVisible();

  await cli.install();
  await page.getByRole("button", { name: "설치와 로그인 다시 확인" }).click();

  await expect(page.getByText("✓ Claude Code 가 설치돼 있습니다.")).toBeVisible();
  await expect(docs).toHaveCount(0);
});

test("로그인돼 있지 않으면 로그인하는 방법을 알려 주고, 로그인한 뒤 다시 확인할 수 있다", async ({
  page,
  qara,
  cli,
}) => {
  await cli.setLoggedIn(false);
  await openAiSettings(page, qara.web.url);

  await expect(page.getByText("✓ Claude Code 가 설치돼 있습니다.")).toBeVisible();
  await expect(page.getByText("! 구독 계정으로 로그인돼 있지 않습니다.")).toBeVisible();
  await expect(page.getByText("claude auth login")).toBeVisible();
  const docs = page.getByRole("link", { name: "공식 문서에서 로그인하는 방법 보기" });
  await expect(docs).toHaveAttribute("href", /^https:\/\/code\.claude\.com\/docs\/en\/authentication/);

  await cli.setLoggedIn(true);
  await page.getByRole("button", { name: "설치와 로그인 다시 확인" }).click();

  await expect(page.getByText("✓ 구독 계정으로 로그인돼 있습니다.")).toBeVisible();
  await expect(docs).toHaveCount(0);
});

test("상태를 읽지 못하면 할 일을 알려 준다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  await expect(page.getByText("✓ Claude Code 가 설치돼 있습니다.")).toBeVisible();
  await qara.server.stop();

  await page.getByRole("button", { name: "설치와 로그인 다시 확인" }).click();

  await expectAlert(page, "서버에 연결하지 못했어요", "설치와 로그인 다시 확인을 눌러 주세요");
  await expect(page.getByText("✓ Claude Code 가 설치돼 있습니다.")).toHaveCount(0);
});

test("연결 확인에서 드러난 설치와 로그인의 문제는 위의 상태와 할 일에도 보인다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  await expect(page.getByText("✓ 구독 계정으로 로그인돼 있습니다.")).toBeVisible();

  for (const { detail, status, command } of [
    // 저장된 로그인이 만료되면 CLI 는 로그인돼 있다고 하지만 부르면 실패한다.
    { detail: "cli_logged_out", status: "! 구독 계정으로 로그인돼 있지 않습니다.", command: "claude auth login" },
    { detail: "cli_missing", status: "! Claude Code 가 설치돼 있지 않습니다.", command: "claude.ai/install.sh" },
  ]) {
    await setScript(qara.server, { failure: { kind: "cli_unavailable", detail } });
    await page.getByRole("button", { name: "연결 확인" }).click();
    await expect(page.getByText(status)).toBeVisible();
    await expect(page.getByText(command)).toBeVisible();
  }
});

test("설치하고 바로 연결을 확인해 되면, 설치돼 있지 않다는 말이 남지 않는다", async ({ page, qara, cli }) => {
  await cli.uninstall();
  await openAiSettings(page, qara.web.url);
  await expect(page.getByText("! Claude Code 가 설치돼 있지 않습니다.")).toBeVisible();
  await cli.install();

  await page.getByRole("button", { name: "연결 확인" }).click();

  await expect(page.getByText("✓ 연결됐습니다.")).toBeVisible();
  await expect(page.getByText("✓ Claude Code 가 설치돼 있습니다.")).toBeVisible();
});

test("API 를 고르면 Claude Code 의 상태를 보이지 않고, 구독으로 돌아오면 다시 보인다", async ({ page, qara }) => {
  await openAiSettings(page, qara.web.url);
  const installed = page.getByText("✓ Claude Code 가 설치돼 있습니다.");
  await expect(installed).toBeVisible();

  await chooseMethod(page, "API");
  await expect(installed).toHaveCount(0);
  await chooseMethod(page, "구독");
  await expect(installed).toBeVisible();
});
