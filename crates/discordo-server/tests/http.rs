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
