use qara_server::ai::{AiOptions, ConnectionList, ListedConnection, Method, Provider};
use reqwest::Method as Http;
use serde_json::json;

use crate::account::Account;
use crate::ai_levels::first_levels;
use crate::client::assert_refused;
use crate::server::{migrated_pool, start, start_with_ai};

#[tokio::test]
async fn a_new_account_starts_with_claude_and_only_the_listed_connections() {
    let base = start(migrated_pool().await).await;
    let account = Account::new(&base).await;

    let settings = account.ai_settings().await;

    let method = |name| json!({ "method": name, "supports_level": true });
    let subscription = [method("subscription")];
    let expected = json!({
        "provider": "claude",
        "available": [
            { "provider": "claude", "methods": [method("subscription"), method("api")] },
            { "provider": "openai", "methods": subscription },
            { "provider": "gemini", "methods": subscription },
        ],
        "connections": [],
        "levels": first_levels(),
    });
    assert_eq!(settings, expected);
}

/// 연결 부품이 없는 줄 하나.
pub fn listed(provider: Provider, method: Method) -> ListedConnection {
    ListedConnection {
        provider,
        method,
        supports_level: false,
        adapter: None,
        cli: None,
    }
}

/// 이 줄들이 연결 목록에 있는 서버의 설정.
pub fn listing(connections: Vec<ListedConnection>) -> AiOptions {
    AiOptions {
        connections: ConnectionList::new(connections),
        ..AiOptions::default()
    }
}

#[tokio::test]
async fn choosing_an_ai_lasts_for_that_account_only() {
    let claude = listed(Provider::Claude, Method::Api);
    let openai = listed(Provider::Openai, Method::Api);
    let options = listing(vec![claude, openai]);
    let base = start_with_ai(migrated_pool().await, options).await;
    let account = Account::new(&base).await;

    for provider in ["openai", "claude", "openai"] {
        let body = json!({ "provider": provider });
        let response = account.send(Http::PUT, "/ai/settings", body).await;
        assert_eq!(response.status(), 204);
        assert_eq!(account.ai_settings().await["provider"], provider);
    }
    let other = Account::new(&base).await;
    assert_eq!(other.ai_settings().await["provider"], "claude");
}

#[tokio::test]
async fn refuses_to_choose_an_ai_that_is_not_listed() {
    let base = start(migrated_pool().await).await;
    let account = Account::new(&base).await;

    let body = json!({ "provider": "local" });
    let response = account.send(Http::PUT, "/ai/settings", body).await;

    assert_refused(response, 422, "connection_not_listed").await;
    assert_eq!(account.ai_settings().await["provider"], "claude");
}

#[tokio::test]
async fn subscription_comes_first_when_it_is_listed() {
    let methods = [Method::Api, Method::Subscription];
    let lines = methods.map(|method| listed(Provider::Claude, method));
    let base = start_with_ai(migrated_pool().await, listing(lines.into())).await;

    let settings = Account::new(&base).await.ai_settings().await;

    let methods = &settings["available"][0]["methods"];
    assert_eq!(methods[0]["method"], "subscription");
    assert_eq!(methods[1]["method"], "api");
}
