import path from "node:path";
import type { NextConfig } from "next";

const config: NextConfig = {
  // web/ 밖에 있는 docs/tokens.css 를 그대로 가져오기 위해 저장소 루트까지 본다.
  turbopack: { root: path.join(import.meta.dirname, "..") },
  // 화면 구석의 개발 표시가 실제 화면을 가리지 않게 한다.
  devIndicators: false,
  // `next dev` 가 에이전트용 지시 파일(web/AGENTS.md)을 만들지 않게 한다. 규칙은 CLAUDE.md 에만 둔다.
  agentRules: false,
  experimental: { agentUpgrade: false, agentFeedback: false },
};

export default config;
