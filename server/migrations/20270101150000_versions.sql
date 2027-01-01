-- 칸의 뜻은 docs/qara-data-model.md 에 있다.
CREATE TABLE versions (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    stage_id bigint NOT NULL REFERENCES stages (id),
    number integer NOT NULL,
    body text NOT NULL,
    feedback text,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (stage_id, number)
);
