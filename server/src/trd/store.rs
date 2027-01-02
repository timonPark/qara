use serde::Serialize;
use serde_json::{Value, json};
use sqlx::types::Json;
use sqlx::{FromRow, PgConnection};

use super::answers::Answers;
use super::composition::{Composition, TrdOption};
use crate::api_error::ApiError;

/// 저장할 분석 하나.
pub struct NewAnalysis<'a> {
    pub instance_id: i64,
    /// 기준이 된 PRD 버전의 줄 번호.
    pub prd_version_id: i64,
    pub answers: &'a Answers,
    /// 순서대로다.
    pub options: &'a [TrdOption],
}

/// 분석 한 줄과 안마다 한 줄을 저장한다.
/// 모두 저장되거나 하나도 저장되지 않게, 부르는 쪽이 `begin_change` 로 시작한 트랜잭션 안에서 한다.
pub async fn insert_analysis(
    connection: &mut PgConnection,
    analysis: &NewAnalysis<'_>,
) -> Result<(), ApiError> {
    let id = insert_answers(connection, analysis).await?;
    for (position, option) in (1_i16..).zip(analysis.options) {
        insert_option(connection, id, position, option).await?;
    }
    Ok(())
}

/// 분석 한 줄을 저장하고 그 번호를 돌려준다.
async fn insert_answers(
    connection: &mut PgConnection,
    analysis: &NewAnalysis<'_>,
) -> Result<i64, ApiError> {
    let insert = "INSERT INTO trd_analyses (instance_id, prd_version_id, target, builder, scale,
                      priority, required_tech, weights)
                  VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id";
    let answers = analysis.answers;
    let insert = sqlx::query_scalar(insert)
        .bind(analysis.instance_id)
        .bind(analysis.prd_version_id)
        .bind(answers.target)
        .bind(answers.builder)
        .bind(answers.scale)
        .bind(answers.priority)
        .bind(&answers.required_tech)
        .bind(even_weights());
    Ok(insert.fetch_one(connection).await?)
}

/// 기준마다 똑같은 무게. 무게를 정하는 것은 점수를 매기는 이슈(#38)가 넣는다.
fn even_weights() -> Value {
    json!({
        "requirements": 1,
        "speed": 1,
        "familiarity": 1,
        "maintenance": 1,
        "scalability": 1,
        "security_cost": 1,
    })
}

/// 안 하나를 저장한다. 점수(#38)와 본문(#39)은 아직 비어 있다.
async fn insert_option(
    connection: &mut PgConnection,
    analysis_id: i64,
    position: i16,
    TrdOption { name, composition }: &TrdOption,
) -> Result<(), ApiError> {
    let insert = "INSERT INTO trd_options (analysis_id, position, name, composition, scores,
                      total, body)
                  VALUES ($1, $2, $3, $4, '{}', 0, '')";
    let insert = sqlx::query(insert).bind(analysis_id).bind(position);
    let insert = insert.bind(name).bind(Json(composition));
    insert.execute(connection).await?;
    Ok(())
}

/// 이 인스턴스에서 끝난 분석이 하나라도 있는가.
pub async fn has_analysis(
    connection: &mut PgConnection,
    instance_id: i64,
) -> Result<bool, ApiError> {
    let select = "SELECT EXISTS (SELECT 1 FROM trd_analyses WHERE instance_id = $1)";
    let select = sqlx::query_scalar(select).bind(instance_id);
    Ok(select.fetch_one(connection).await?)
}

/// 분석 한 줄에서 화면에 보일 것.
#[derive(FromRow)]
struct AnalysisRow {
    id: i64,
    prd_version: i32,
    prd_changed: bool,
    #[sqlx(flatten)]
    answers: Answers,
}

/// 저장된 안 하나.
#[derive(FromRow, Serialize)]
struct SavedOption {
    position: i16,
    name: String,
    composition: Json<Composition>,
}

/// 지금의 분석. 가장 최근에 끝난 것이다.
#[derive(Serialize)]
pub struct CurrentAnalysis {
    /// 기준이 된 PRD 버전의 번호.
    prd_version: i32,
    /// 기준이 된 PRD 버전이 지금 확정된 PRD 버전과 다른가.
    prd_changed: bool,
    answers: Answers,
    /// 순서대로다.
    options: Vec<SavedOption>,
}

/// 이 인스턴스의 지금의 분석. 분석한 적이 없으면 `None` 이다.
/// PRD 가 확정돼 있지 않으면(`is_prd_confirmed`) 확정된 PRD 버전이 없으니, 기준이 바뀐 것으로 다룬다.
pub async fn current_analysis(
    connection: &mut PgConnection,
    instance_id: i64,
    is_prd_confirmed: bool,
) -> Result<Option<CurrentAnalysis>, ApiError> {
    let select = "SELECT trd_analyses.id, number AS prd_version,
                      NOT $2 OR number < (SELECT max(number) FROM versions AS later
                                WHERE later.stage_id = versions.stage_id) AS prd_changed,
                      target, builder, scale, priority, required_tech
                  FROM trd_analyses JOIN versions ON versions.id = prd_version_id
                  WHERE instance_id = $1 ORDER BY trd_analyses.id DESC LIMIT 1";
    let select = sqlx::query_as::<_, AnalysisRow>(select).bind(instance_id);
    let select = select.bind(is_prd_confirmed);
    let Some(row) = select.fetch_optional(&mut *connection).await? else {
        return Ok(None);
    };
    let options = options_of(connection, row.id).await?;
    Ok(Some(CurrentAnalysis::new(row, options)))
}

/// 이 분석의 안들. 순서대로다.
async fn options_of(
    connection: &mut PgConnection,
    analysis_id: i64,
) -> Result<Vec<SavedOption>, ApiError> {
    let select = "SELECT position, name, composition FROM trd_options
                  WHERE analysis_id = $1 ORDER BY position";
    let select = sqlx::query_as(select).bind(analysis_id);
    Ok(select.fetch_all(connection).await?)
}

impl CurrentAnalysis {
    /// 분석 한 줄과 그 안들을 묶는다.
    fn new(row: AnalysisRow, options: Vec<SavedOption>) -> Self {
        Self {
            prd_version: row.prd_version,
            prd_changed: row.prd_changed,
            answers: row.answers,
            options,
        }
    }
}
