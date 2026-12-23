-- 칸의 뜻은 docs/qara-data-model.md 에 있다. 답변 수준의 칸은 그것을 쓰는 이슈가 더한다.
CREATE TABLE ai_settings (
    account_id bigint PRIMARY KEY REFERENCES accounts (id),
    provider varchar(16) NOT NULL
);

CREATE TABLE ai_connections (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    account_id bigint NOT NULL REFERENCES accounts (id),
    provider varchar(16) NOT NULL,
    method varchar(16) NOT NULL,
    api_key varchar(512),
    model varchar(100),
    base_url varchar(255),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (account_id, provider)
);
