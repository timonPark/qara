use std::ffi::OsString;
use std::time::Duration;

use reqwest::Method as Http;
use serde_json::{Value, json};
use tokio::time::timeout;

use crate::account::Account;
use crate::client::assert_refused;
use crate::server::{migrated_pool, start_with_ai};
use crate::test_cli::{LOGGED_IN, LOGGED_OUT, TestCli, chosen_program, server_with};

/// 환경 변수가 이것인 서버의 새 계정.
async fn account_on(env: Vec<(String, OsString)>) -> Account {
    let base = start_with_ai(migrated_pool().await, server_with(env)).await;
    Account::new(&base).await
}

/// `GET /ai/cli/claude` 의 답.
async fn status(account: &Account) -> Value {
    let response = account.send(Http::GET, "/ai/cli/claude", Value::Null).await;
    assert_eq!(response.status(), 200);
    response.json().await.unwrap()
}

#[tokio::test]
async fn finds_the_cli_at_the_chosen_path_or_on_the_path() {
    let cli = TestCli::new();
    for (env, installed) in [
        (chosen_program(&cli.program()), true),
        (cli.on_path(), true),
        (chosen_program(&cli.program().with_file_name("none")), false),
        (vec![], false),
    ] {
        let account = account_on(env).await;
        assert_eq!(status(&account).await["installed"], installed);
    }
}

#[tokio::test]
async fn notices_a_cli_that_is_installed_or_removed_while_running() {
    let cli = TestCli::new();
    cli.uninstall();
    let account = account_on(cli.on_path()).await;
    assert_eq!(status(&account).await["installed"], false);

    cli.install();
    assert_eq!(status(&account).await["installed"], true);
    cli.uninstall();
    assert_eq!(status(&account).await["installed"], false);
}

#[tokio::test]
async fn a_cli_that_does_not_run_is_not_installed() {
    let cli = TestCli::new();
    cli.set("version-exit", "1");
    let account = account_on(cli.on_path()).await;

    assert_eq!(status(&account).await["installed"], false);
}

/// 구독이 아니라 API 요금이 나오는 로그인.
const API_LOGIN: &str = r#"{"loggedIn":true,"authMethod":"api_key"}"#;

#[tokio::test]
async fn tells_whether_the_subscription_is_logged_in() {
    let cli = TestCli::new();
    let account = account_on(cli.on_path()).await;
    for (login, exit, logged_in) in [
        (LOGGED_IN, "0", json!(true)),
        (LOGGED_OUT, "1", json!(false)),
        (API_LOGIN, "0", json!(false)),
        ("알 수 없는 출력", "0", json!(null)),
        // 로그인하지 않은 것은 1 이다. 다른 오류로 끝난 것은 알 수 없다.
        ("", "2", json!(null)),
    ] {
        cli.set("login", login);
        cli.set("login-exit", exit);
        let expected = json!({ "installed": true, "logged_in": logged_in });
        assert_eq!(status(&account).await, expected);
    }
}

#[tokio::test]
async fn does_not_guess_the_login_of_a_missing_cli() {
    let account = account_on(vec![]).await;

    let expected = json!({ "installed": false, "logged_in": null });
    assert_eq!(status(&account).await, expected);
}

#[tokio::test]
async fn refuses_strangers_and_an_ai_without_a_cli() {
    let cli = TestCli::new();
    let base = start_with_ai(migrated_pool().await, server_with(cli.on_path())).await;

    let stranger = Account::logged_out(&base);
    let response = stranger.send(Http::GET, "/ai/cli/claude", Value::Null);
    assert_refused(response.await, 401, "not_logged_in").await;

    let account = Account::new(&base).await;
    let response = account.send(Http::GET, "/ai/cli/openai", Value::Null);
    assert_refused(response.await, 422, "connection_not_listed").await;
}

#[tokio::test]
async fn does_not_wait_forever_for_a_cli_that_hangs() {
    let cli = TestCli::new();
    cli.set("version-hang", "");
    let account = account_on(cli.on_path()).await;

    let answer = timeout(Duration::from_secs(10), status(&account)).await;

    assert_eq!(answer.unwrap()["installed"], false);
}
