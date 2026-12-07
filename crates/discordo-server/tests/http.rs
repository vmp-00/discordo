//! Tes end-to-end transport: REST, auth, dan WebSocket broadcast.

use discordo_server::{router, AppState, Db};
use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message as Ws;

async fn start(token: Option<&str>) -> String {
    let state = AppState::new(Db::open_memory().unwrap(), token.map(str::to_string));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, router(state)).await.unwrap();
    });
    format!("{addr}")
}

#[tokio::test]
async fn post_then_list_roundtrip() {
    let addr = start(None).await;
    let client = reqwest::Client::new();

    let posted: serde_json::Value = client
        .post(format!("http://{addr}/channels/c-hq-general/messages"))
        .json(&serde_json::json!({ "content": "halo dari tes", "author": { "id": "u-me", "name": "Wildan" } }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(posted["message"]["content"], "halo dari tes");

    let list: Vec<serde_json::Value> = client
        .get(format!("http://{addr}/channels/c-hq-general/messages"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["author"]["name"], "Wildan");
}

#[tokio::test]
async fn empty_content_rejected() {
    let addr = start(None).await;
    let res = reqwest::Client::new()
        .post(format!("http://{addr}/channels/c-1/messages"))
        .json(&serde_json::json!({ "content": "   " }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 400);
}

#[tokio::test]
async fn token_is_enforced() {
    let addr = start(Some("rahasia")).await;
    let client = reqwest::Client::new();
    let url = format!("http://{addr}/channels/c-1/messages");

    assert_eq!(client.get(&url).send().await.unwrap().status(), 401);
    let ok = client.get(&url).bearer_auth("rahasia").send().await.unwrap();
    assert_eq!(ok.status(), 200);
}

#[tokio::test]
async fn ws_welcomes_and_broadcasts() {
    let addr = start(None).await;
    let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws")).await.unwrap();

    let hello = serde_json::json!({ "t": "hello", "version": 1, "author": { "id": "u-me", "name": "Wildan" } });
    socket.send(Ws::Text(hello.to_string().into())).await.unwrap();

    let welcome = next_json(&mut socket).await;
    assert_eq!(welcome["t"], "welcome");

    // Hello juga memicu siaran presence (user ini online).
    let presence = next_json(&mut socket).await;
    assert_eq!(presence["t"], "presence");
    assert_eq!(presence["online"], true);

    reqwest::Client::new()
        .post(format!("http://{addr}/channels/c-1/messages"))
        .json(&serde_json::json!({ "content": "siaran" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    let event = next_json(&mut socket).await;
    assert_eq!(event["t"], "message");
    assert_eq!(event["message"]["content"], "siaran");
}

#[tokio::test]
async fn ws_broadcasts_typing() {
    let addr = start(None).await;
    let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws")).await.unwrap();
    let hello = serde_json::json!({ "t": "hello", "version": 1, "author": { "id": "u-me", "name": "Wildan" } });
    socket.send(Ws::Text(hello.to_string().into())).await.unwrap();
    assert_eq!(next_json(&mut socket).await["t"], "welcome");
    assert_eq!(next_json(&mut socket).await["t"], "presence");

    reqwest::Client::new()
        .post(format!("http://{addr}/channels/c-1/typing"))
        .json(&serde_json::json!({}))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();

    let event = next_json(&mut socket).await;
    assert_eq!(event["t"], "typing");
    assert_eq!(event["channel_id"], "c-1");
    assert_eq!(event["author"]["name"], "Anonim");
}

#[tokio::test]
async fn presence_clears_after_socket_closes() {
    let addr = start(None).await;
    let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws")).await.unwrap();
    let hello = serde_json::json!({ "t": "hello", "version": 1, "author": { "id": "u-me", "name": "Wildan" } });
    socket.send(Ws::Text(hello.to_string().into())).await.unwrap();
    assert_eq!(next_json(&mut socket).await["t"], "welcome");
    assert_eq!(next_json(&mut socket).await["t"], "presence");

    let online: serde_json::Value = reqwest::get(format!("http://{addr}/presence")).await.unwrap().json().await.unwrap();
    assert_eq!(online[0]["name"], "Wildan");

    drop(socket);
    tokio::time::sleep(Duration::from_millis(400)).await;

    let after: serde_json::Value = reqwest::get(format!("http://{addr}/presence")).await.unwrap().json().await.unwrap();
    assert!(after.as_array().unwrap().is_empty(), "presence harus kosong: {after}");
}

#[tokio::test]
async fn voice_token_needs_livekit_config() {
    let addr = start(None).await;
    let client = reqwest::Client::new();
    let auth: serde_json::Value = client
        .post(format!("http://{addr}/auth/register"))
        .json(&serde_json::json!({ "username": "dave", "password": "rahasia123" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let token = auth["token"].as_str().unwrap().to_string();

    let anon = client
        .get(format!("http://{addr}/voice/token?channel=c-1"))
        .send()
        .await
        .unwrap();
    assert_eq!(anon.status(), 401);

    // Tanpa env DISCORDO_LIVEKIT_* server menjawab 503, bukan URL palsu.
    std::env::remove_var("DISCORDO_LIVEKIT_URL");
    std::env::remove_var("DISCORDO_LIVEKIT_KEY");
    std::env::remove_var("DISCORDO_LIVEKIT_SECRET");
    let no_config = client
        .get(format!("http://{addr}/voice/token?channel=c-1"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(no_config.status(), 503);
}

#[tokio::test]
async fn pins_and_delete_flow() {
    let addr = start(None).await;
    let client = reqwest::Client::new();

    let mut tokens = Vec::new();
    for name in ["alice", "bob"] {
        let auth: serde_json::Value = client
            .post(format!("http://{addr}/auth/register"))
            .json(&serde_json::json!({ "username": name, "password": "rahasia123" }))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
            .json()
            .await
            .unwrap();
        tokens.push(auth["token"].as_str().unwrap().to_string());
    }
    let (alice, bob) = (tokens[0].clone(), tokens[1].clone());

    let posted: serde_json::Value = client
        .post(format!("http://{addr}/channels/c-1/messages"))
        .bearer_auth(&alice)
        .json(&serde_json::json!({ "content": "pin aku" }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let id = posted["message"]["id"].as_str().unwrap().to_string();

    let pin = client
        .post(format!("http://{addr}/channels/c-1/pins/{id}"))
        .bearer_auth(&alice)
        .json(&serde_json::json!({ "pinned": true }))
        .send()
        .await
        .unwrap();
    assert_eq!(pin.status(), 204);

    let pins: Vec<String> = client
        .get(format!("http://{addr}/channels/c-1/pins"))
        .bearer_auth(&bob)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(pins, vec![id.clone()]);

    let foreign = client
        .delete(format!("http://{addr}/channels/c-1/messages/{id}"))
        .bearer_auth(&bob)
        .send()
        .await
        .unwrap();
    assert_eq!(foreign.status(), 403);

    let own = client
        .delete(format!("http://{addr}/channels/c-1/messages/{id}"))
        .bearer_auth(&alice)
        .send()
        .await
        .unwrap();
    assert_eq!(own.status(), 204);

    let left: Vec<String> = client
        .get(format!("http://{addr}/channels/c-1/pins"))
        .bearer_auth(&alice)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(left.is_empty());

    let missing = client
        .post(format!("http://{addr}/channels/c-1/pins/tidak-ada"))
        .bearer_auth(&alice)
        .json(&serde_json::json!({ "pinned": true }))
        .send()
        .await
        .unwrap();
    assert_eq!(missing.status(), 404);
}

#[tokio::test]
async fn search_finds_message_content() {
    let addr = start(None).await;
    let client = reqwest::Client::new();
    for text in ["halo dunia", "tidak cocok"] {
        client
            .post(format!("http://{addr}/channels/c-1/messages"))
            .json(&serde_json::json!({ "content": text }))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap();
    }

    let hits: serde_json::Value = client
        .get(format!("http://{addr}/search?q=halo"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(hits.as_array().unwrap().len(), 1);
    assert_eq!(hits[0]["content"], "halo dunia");

    let short: serde_json::Value = client
        .get(format!("http://{addr}/search?q=h"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(short.as_array().unwrap().is_empty());
}

async fn next_json(
    socket: &mut tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
) -> serde_json::Value {
    let frame = tokio::time::timeout(Duration::from_secs(5), socket.next())
        .await
        .expect("ws timeout")
        .expect("ws closed")
        .expect("ws error");
    let text = frame.into_text().unwrap();
    serde_json::from_str(&text).unwrap()
}
