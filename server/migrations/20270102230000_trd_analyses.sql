-- 칸의 뜻은 docs/qara-data-model.md 에 있다.
CREATE TABLE trd_analyses (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    instance_id bigint NOT NULL REFERENCES instances (id),
    prd_version_id bigint NOT NULL REFERENCES versions (id),
    target varchar(8),
    builder varchar(16),
    scale varchar(16),
    priority varchar(16),
    required_tech varchar(200),
    weights jsonb NOT NULL,
    recommended_position smallint,
    reason varchar(1000),
    confirmed_position smallint,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX ON trd_analyses (instance_id);

CREATE TABLE trd_options (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    analysis_id bigint NOT NULL REFERENCES trd_analyses (id),
    position smallint NOT NULL,
    name varchar(40) NOT NULL,
    composition jsonb NOT NULL,
    scores jsonb NOT NULL,
    total numeric(3, 1) NOT NULL,
    missing varchar(1000),
    body text NOT NULL,
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (analysis_id, position)
);
