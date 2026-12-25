import { STAGE_NAMES } from "../../stages";
import type { Level, LevelStage, Method, Provider } from "./settings";

/** 고를 것의 이름과 짧은 설명. */
export type ChoiceText = { readonly name: string; readonly note?: string };

export const PROVIDER_TEXTS: Readonly<Record<Provider, ChoiceText>> = {
  claude: { name: "Claude", note: "Anthropic" },
  openai: { name: "OpenAI", note: "GPT 계열" },
  gemini: { name: "Gemini", note: "Google" },
  local: { name: "로컬 모델", note: "Ollama 등 내 컴퓨터나 사내 서버" },
};

export const METHOD_TEXTS: Readonly<Record<Method, ChoiceText>> = {
  subscription: { name: "구독", note: "이미 내고 있는 월 구독의 사용량 안에서 씁니다." },
  api: { name: "API", note: "쓴 만큼 요금을 냅니다." },
  local: { name: "로컬" },
};

/** 답변 수준을 고르는 단계의 이름. 화면에 이 순서로 나온다. */
export const LEVEL_STAGE_NAMES: Readonly<Record<LevelStage, string>> = {
  prototype: STAGE_NAMES.prototype,
  prd: STAGE_NAMES.prd,
  trd: STAGE_NAMES.trd,
  design: STAGE_NAMES.design,
};

export const LEVEL_TEXTS: Readonly<Record<Level, ChoiceText>> = {
  default: { name: "기본" },
  deep: { name: "깊게" },
};
