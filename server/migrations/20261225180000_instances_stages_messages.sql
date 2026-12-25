-- 칸의 뜻은 docs/qara-data-model.md 에 있다.
CREATE TABLE instances (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    account_id bigint NOT NULL REFERENCES accounts (id),
    name varchar(100) NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE stages (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    instance_id bigint NOT NULL REFERENCES instances (id),
    kind varchar(16) NOT NULL,
    confirmed_at timestamptz,
    needs_recheck boolean NOT NULL DEFAULT false,
    recheck_reason varchar(40),
    skipped_at timestamptz,
    UNIQUE (instance_id, kind)
);

CREATE TABLE messages (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    stage_id bigint NOT NULL REFERENCES stages (id),
    speaker varchar(8) NOT NULL,
    body text NOT NULL,
    -- 한 트랜잭션에서 남긴 말들도 말한 순서대로 시각이 다르다. now() 는 트랜잭션이 시작한 시각이다.
    created_at timestamptz NOT NULL DEFAULT clock_timestamp()
);
