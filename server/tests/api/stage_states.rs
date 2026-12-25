use serde_json::Value;
use sqlx::PgPool;

use crate::account::Account;
use crate::instances::{KINDS, create, list, open};
use crate::server::{migrated_pool, start};

/// 단계 하나를 이 상태가 되게 DB 에서 바꾼다. `new` 는 만든 그대로다.
async fn put_stage(pool: &PgPool, id: i64, kind: &str, change: &str) {
    let (confirmed, recheck) = match change {
        "new" => (false, false),
        "confirmed" => (true, false),
        "recheck" => (false, true),
        "confirmed+recheck" => (true, true),
        _ => panic!("모르는 상태: {change}"),
    };
    let update = "UPDATE stages SET confirmed_at = CASE WHEN $3 THEN now() END, needs_recheck = $4,
                      recheck_reason = CASE WHEN $4 THEN 'problem:agreement' END
                  WHERE instance_id = $1 AND kind = $2";
    let update = sqlx::query(update).bind(id).bind(kind).bind(confirmed);
    update.bind(recheck).execute(pool).await.unwrap();
}

/// DB 의 단계들을 이렇게 바꾸면 단계의 상태와 진행 단계가 이렇게 나온다.
struct StateCase {
    saved: [&'static str; 6],
    states: [&'static str; 6],
    current: Option<&'static str>,
}

const DONE: &str = "confirmed";
const NOW: &str = "in_progress";
const AGAIN: &str = "recheck";
const WAIT: &str = "waiting";
const DONE_AGAIN: &str = "confirmed+recheck";

const STATE_CASES: [StateCase; 5] = [
    StateCase {
        saved: [DONE, DONE, "new", "new", "new", "new"],
        states: [DONE, DONE, NOW, WAIT, WAIT, WAIT],
        current: Some("prototype"),
    },
    // 진행 단계가 다시 확인이면 진행 중인 단계가 없다.
    StateCase {
        saved: [DONE, DONE_AGAIN, DONE_AGAIN, "new", "new", "new"],
        states: [DONE, AGAIN, AGAIN, WAIT, WAIT, WAIT],
        current: Some("definition"),
    },
    // 확정한 적이 없는 단계에도 다시 확인이 붙고, 진행 단계의 뒤에 있어도 그대로 보인다.
    StateCase {
        saved: ["new", AGAIN, DONE, "new", "new", "new"],
        states: [NOW, AGAIN, DONE, WAIT, WAIT, WAIT],
        current: Some("problem"),
    },
    StateCase {
        saved: [DONE; 6],
        states: [DONE; 6],
        current: None,
    },
    StateCase {
        saved: [DONE, DONE, DONE, DONE, DONE, DONE_AGAIN],
        states: [DONE, DONE, DONE, DONE, DONE, AGAIN],
        current: Some("design"),
    },
];

/// 연 인스턴스의 단계들의 상태.
fn states_in(opened: &Value) -> Vec<&str> {
    let stages = opened["stages"].as_array().unwrap().iter();
    stages
        .map(|stage| stage["state"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn works_out_the_states_and_the_current_stage_from_what_is_saved() {
    let pool = migrated_pool().await;
    let account = Account::new(&start(pool.clone()).await).await;
    let id = create(&account, "독서 모임").await["id"].as_i64().unwrap();
    for StateCase {
        saved,
        states,
        current,
    } in STATE_CASES
    {
        for (kind, change) in KINDS.into_iter().zip(saved) {
            put_stage(&pool, id, kind, change).await;
        }

        let opened: Value = open(&account, &id.to_string()).await.json().await.unwrap();

        assert_eq!(states_in(&opened), states);
        assert_eq!(opened["current"]["kind"].as_str(), current);
        assert_eq!(list(&account).await[0]["current"], opened["current"]);
    }
}
