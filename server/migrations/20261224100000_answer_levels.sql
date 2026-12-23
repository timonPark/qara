-- 단계별 답변 수준. 칸의 뜻은 docs/qara-data-model.md 에 있다.
-- 처음 값은 전에 생긴 줄과, 연결할 AI 만 고를 때 생기는 줄에 들어간다. 코드의 `Levels::default` 와 같아야 한다.
ALTER TABLE ai_settings
    ADD COLUMN level_prototype varchar(16) NOT NULL DEFAULT 'default',
    ADD COLUMN level_prd varchar(16) NOT NULL DEFAULT 'default',
    ADD COLUMN level_trd varchar(16) NOT NULL DEFAULT 'deep',
    ADD COLUMN level_design varchar(16) NOT NULL DEFAULT 'default';
