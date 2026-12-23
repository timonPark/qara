/** AI 종류. */
export type Provider = "claude" | "openai" | "gemini" | "local";

/** 연결 방식. */
export type Method = "subscription" | "api" | "local";

/** 고를 수 있는 AI 하나. 저장한 연결이 없으면 맨 앞의 연결 방식이 골라져 있다. */
export type AvailableProvider = {
  readonly provider: Provider;
  readonly methods: readonly { readonly method: Method; readonly supports_level: boolean }[];
};

/** 저장한 연결 하나. API 키는 저장돼 있는지만 안다. */
export type Connection = {
  readonly provider: Provider;
  readonly method: Method;
  readonly has_api_key: boolean;
  readonly model: string | null;
  readonly base_url: string | null;
};

/** 답변 수준. */
export type Level = "default" | "deep";

/** 단계마다 고른 답변 수준. 문제인식과 문제정의에는 없다. */
export type Levels = Readonly<Record<"prototype" | "prd" | "trd" | "design", Level>>;

/** 답변 수준을 고르는 단계. */
export type LevelStage = keyof Levels;

/** 구독 연결이 쓰는 CLI 의 상태. 로그인했는지 알 수 없으면 `null` 이다. */
export type CliStatus = { readonly installed: boolean; readonly logged_in: boolean | null };

/** `GET /ai/settings` 의 답. */
export type AiSettings = {
  readonly provider: Provider;
  readonly available: readonly AvailableProvider[];
  readonly connections: readonly Connection[];
  readonly levels: Levels;
};

/** 이 AI 에서 고를 수 있는 연결 방식들. */
export function methodsOf(settings: AiSettings, provider: Provider): readonly Method[] {
  const found = settings.available.find((line) => line.provider === provider);
  return found?.methods.map(({ method }) => method) ?? [];
}

/** 이 AI 에 저장한 연결. 저장한 적이 없으면 맨 앞의 연결 방식이고 나머지는 비어 있다. */
export function connectionOf(settings: AiSettings, provider: Provider): Connection {
  const saved = settings.connections.find((line) => line.provider === provider);
  const [method = "api"] = methodsOf(settings, provider);
  return saved ?? { provider, method, has_api_key: false, model: null, base_url: null };
}

/** 지금 AI 를 부르는 연결에서 답변 수준이 통하는가. 저장하지 않은 연결 방식은 보지 않는다. */
export function supportsLevel(settings: AiSettings): boolean {
  const { provider, available } = settings;
  const { method } = connectionOf(settings, provider);
  const methods = available.find((line) => line.provider === provider)?.methods ?? [];
  return methods.some((line) => line.method === method && line.supports_level);
}

/** 저장한 연결에서 바뀐 칸들. */
export type ConnectionChange = Partial<Omit<Connection, "provider">>;

/** 이 AI 에 저장한 연결의 몇 칸만 바꾼 설정. */
export function withChange(
  settings: AiSettings,
  provider: Provider,
  change: ConnectionChange,
): AiSettings {
  const others = settings.connections.filter((line) => line.provider !== provider);
  const changed = { ...connectionOf(settings, provider), ...change };
  return { ...settings, connections: [...others, changed] };
}
