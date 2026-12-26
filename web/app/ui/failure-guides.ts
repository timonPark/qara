import details from "../../../server/src/ai/failure-details.json";
import type { TaskFailure } from "../notices";

/** 무슨 일이 생겼는지와 할 일. */
export type FailureGuide = {
  readonly title: string;
  readonly todo: string;
  /** 할 일이 AI 설정 화면에 있는가. 그러면 그리로 가는 길을 함께 보인다. */
  readonly inSettings?: boolean;
};

/** 서버와 함께 쓰는 세부 원인의 목록. 목록에 더하고 안내를 더하지 않으면 타입 검사가 막는다. */
type Detail = keyof typeof details;

const DETAIL_GUIDES: Readonly<Record<Detail, FailureGuide>> = {
  no_api_key: {
    title: "저장된 API 키가 없어요",
    todo: "AI 설정에서 API 키를 넣고 저장한 뒤 다시 해 주세요.",
    inSettings: true,
  },
  api_key_unreadable: {
    title: "저장된 API 키를 읽지 못했어요",
    todo: ".env 의 QARA_SECRET_KEY 가 없거나 바뀌었습니다. AI 설정에서 API 키를 다시 넣고 저장한 뒤 다시 해 주세요.",
    inSettings: true,
  },
  no_model: {
    title: "모델 이름이 없어요",
    todo: "AI 설정에서 모델 이름을 넣고 저장한 뒤 다시 해 주세요.",
    inSettings: true,
  },
  no_base_url: {
    title: "서버 주소가 없어요",
    todo: "AI 설정에서 로컬 모델의 서버 주소를 넣고 저장한 뒤 다시 해 주세요.",
    inSettings: true,
  },
  cli_missing: {
    title: "구독으로 쓰는 AI 프로그램을 찾지 못했어요",
    todo: "AI 설정의 연결 정보에 적힌 방법으로 설치한 뒤 다시 해 주세요.",
    inSettings: true,
  },
  cli_logged_out: {
    title: "구독 계정으로 로그인돼 있지 않아요",
    todo: "AI 설정의 연결 정보에 적힌 방법으로 로그인한 뒤 다시 해 주세요.",
    inSettings: true,
  },
  cli_failed: {
    title: "구독으로 쓰는 AI 프로그램이 답을 끝내지 못했어요",
    todo: "잠시 뒤 다시 해 주세요. 계속되면 터미널에서 그 프로그램을 직접 실행해 답하는지 확인해 주세요.",
  },
  input_too_long: {
    title: "보낸 글이 너무 길어요",
    todo: "AI 가 한 번에 받는 길이를 넘었습니다. 글을 줄인 뒤 다시 해 주세요.",
  },
  adapter_missing: {
    title: "아직 쓸 수 없는 연결이에요",
    todo: "qara 가 이 연결을 아직 지원하지 않습니다. AI 설정에서 다른 AI 나 연결 방식을 골라 주세요.",
    inSettings: true,
  },
  timeout: {
    title: "AI 가 한동안 답하지 않았어요",
    todo: "인터넷 연결을 확인하고 잠시 뒤 다시 해 주세요.",
  },
};

/** AI 호출이 실패하는 종류. */
type AiFailureKind =
  | "not_configured"
  | "cli_unavailable"
  | "rate_limited"
  | "truncated"
  | "other";

const KIND_GUIDES: Readonly<Record<AiFailureKind, FailureGuide>> = {
  not_configured: {
    title: "AI 연결에 필요한 값이 맞지 않아요",
    todo: "AI 설정에서 연결 정보를 확인하고 저장한 뒤 다시 해 주세요.",
    inSettings: true,
  },
  cli_unavailable: {
    title: "구독으로 쓰는 AI 프로그램을 실행하지 못했어요",
    todo: "내 컴퓨터에 그 프로그램이 설치되고 로그인돼 있는지 확인한 뒤 다시 해 주세요.",
    inSettings: true,
  },
  rate_limited: {
    title: "AI 의 사용 한도에 걸렸어요",
    todo: "잠시 뒤 다시 해 주세요. 계속되면 AI 회사의 사용 한도를 확인해 주세요.",
  },
  truncated: {
    title: "답이 끝까지 오지 않았어요",
    todo: "답이 길이 한도에 걸렸습니다. 다시 해 주세요.",
  },
  other: {
    title: "AI 의 답을 받지 못했어요",
    todo: "인터넷 연결과 AI 설정을 확인하고 다시 해 주세요.",
  },
};

/** 작업이 실패의 종류나 세부 원인의 이름에 붙이는 안내. 같은 이름의 공통 안내보다 먼저다. */
export type OwnGuides = Readonly<Record<string, FailureGuide>>;

/** 이 실패의 안내. 모르는 세부 원인이면 종류의 안내, 모르는 종류면 `other` 의 안내다. */
export function guideFor({ kind, detail }: TaskFailure, ownGuides: OwnGuides = {}): FailureGuide {
  const forDetail = find(ownGuides, detail) ?? find(DETAIL_GUIDES, detail);
  const forKind = find(ownGuides, kind) ?? find(KIND_GUIDES, kind);
  return forDetail ?? forKind ?? KIND_GUIDES.other;
}

/** 이 이름의 안내. */
function find(guides: OwnGuides, name: string | null): FailureGuide | undefined {
  return name !== null && Object.hasOwn(guides, name) ? guides[name] : undefined;
}
