-- 복구 코드를 없애고, 비밀번호를 잊었을 때 메일로 보내는 코드를 둔다. 칸의 뜻은 docs/qara-data-model.md 에 있다.
ALTER TABLE accounts DROP COLUMN recovery_code_hash;

CREATE TABLE password_reset_codes (
    account_id bigint PRIMARY KEY REFERENCES accounts (id),
    code_hash varchar(255) NOT NULL,
    failed_attempts smallint NOT NULL DEFAULT 0,
    expires_at timestamptz NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
