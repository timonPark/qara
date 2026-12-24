import type { Provider } from "./settings";

/** 사용자가 터미널에서 직접 하는 일 하나. */
export type CliStep = {
  readonly command: string;
  /** 명령에 덧붙일 말. */
  readonly note: string;
  /** 공식 문서의 주소. */
  readonly url: string;
};

/** 구독 연결이 쓰는 CLI 를 준비하는 방법. */
export type CliGuide = {
  readonly name: string;
  readonly install: CliStep;
  readonly login: CliStep;
  /** 실행 파일의 경로를 정하는 `.env` 의 변수. */
  readonly pathVariable: string;
};

/** AI 마다의 방법. 근거는 `docs/qara-ai-connection.md` 1절에 있다. */
export const CLI_GUIDES: Readonly<Partial<Record<Provider, CliGuide>>> = {
  claude: {
    name: "Claude Code",
    install: {
      command: "curl -fsSL https://claude.ai/install.sh | bash",
      note: "macOS 는 brew install --cask claude-code, Node.js 가 있으면 npm install -g @anthropic-ai/claude-code@latest 로도 설치할 수 있습니다.",
      url: "https://code.claude.com/docs/en/setup",
    },
    login: {
      command: "claude auth login",
      note: "브라우저가 열리면 구독하는 계정으로 로그인하세요. qara 는 로그인 정보를 받지도 저장하지도 않습니다.",
      url: "https://code.claude.com/docs/en/authentication#log-in-to-claude-code",
    },
    pathVariable: "QARA_CLAUDE_BIN",
  },
  openai: {
    name: "Codex",
    install: {
      command: "curl -fsSL https://chatgpt.com/codex/install.sh | sh",
      note: "macOS 는 brew install --cask codex, Node.js 가 있으면 npm install -g @openai/codex 로도 설치할 수 있습니다.",
      url: "https://learn.chatgpt.com/docs/codex/cli",
    },
    login: {
      command: "codex login",
      note: "브라우저가 열리면 구독하는 ChatGPT 계정으로 로그인하세요. qara 는 로그인 정보를 받지도 저장하지도 않습니다. Codex 설정에서 로그인 정보를 키체인에 두게 했으면 qara 가 로그인을 찾지 못합니다.",
      url: "https://learn.chatgpt.com/docs/auth",
    },
    pathVariable: "QARA_CODEX_BIN",
  },
  gemini: {
    name: "Antigravity CLI",
    install: {
      command: "curl -fsSL https://antigravity.google/cli/install.sh | bash",
      note: "Google 은 개인 계정의 대화를 제품 개선에 쓸 수 있습니다. 원하지 않으면 설치한 뒤 Antigravity CLI 의 설정에서 끄세요.",
      url: "https://antigravity.google/docs/install?tab=cli",
    },
    login: {
      command: "agy login",
      note: "브라우저가 열리면 구독하는 Google 계정으로 로그인하세요. qara 는 로그인 정보를 받지도 저장하지도 않습니다.",
      url: "https://antigravity.google/docs/install?tab=cli",
    },
    pathVariable: "QARA_AGY_BIN",
  },
};
