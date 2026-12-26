-- 칸의 뜻은 docs/qara-data-model.md 에 있다.
CREATE TABLE agreements (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    stage_id bigint NOT NULL REFERENCES stages (id),
    body varchar(500) NOT NULL,
    state varchar(16) NOT NULL,
    message_id bigint NOT NULL REFERENCES messages (id),
    proposal_no smallint NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    -- 제안 하나에서 나오는 합의는 하나뿐이다. 동시에 두 번 눌러도 그렇다.
    UNIQUE (message_id, proposal_no)
);

CREATE INDEX ON agreements (stage_id);
