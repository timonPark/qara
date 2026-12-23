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
};
