//! Dua klien nyata (kode yang sama dengan GUI) lewat HTTP + WS asli:
//! E2EE DM ter-decrypt, typing sampai ke klien lain, izin role ditegakkan.

use discordo_core::crypto::Identity;
use discordo_core::services::{ApiAuthor, ApiEvent, ServerApi};
use discordo_server::{router, AppState, Db};
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn hex(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(hex: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).expect("hex");
    }
    out
}

async fn start() -> String {
    let state = AppState::new(Db::open_memory().unwrap(), None);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, router(state)).await.unwrap();
    });
    format!("http://{addr}")
}

/// Daftar user, simpan public key, kembalikan (api ber-token, identitas).
async fn join(base: &str, name: &str) -> (ServerApi, Identity) {
    let anon = ServerApi::new(base, None).unwrap();
    let session = anon.register(name, "rahasia123").await.unwrap();
    let api = ServerApi::new(base, Some(session.token)).unwrap();
    let id = Identity::generate().unwrap();
    api.publish_key(&hex(&id.public_key())).await.unwrap();
    (api, id)
}

#[tokio::test]
async fn two_clients_dm_typing_and_roles() {
    let base = start().await;
    let (alice_api, alice_id) = join(&base, "alice").await;
    let (bob_api, bob_id) = join(&base, "bob").await;

    // --- DM: seal di klien alice, buka di klien bob.
    let dm = alice_api.open_dm("bob").await.unwrap();
    let peer = unhex(&alice_api.user_key("bob").await.unwrap());
    let sender = unhex(&bob_api.user_key("alice").await.unwrap());
    let sealed = alice_id.seal(&peer, "halo rahasia").unwrap();
    alice_api.send_message(&dm.id, &format!("e2ee:{sealed}"), None).await.unwrap();

    let inbox = bob_api.messages(&dm.id, 0).await.unwrap();
    let last = inbox.last().unwrap();
    let cipher = last.content.strip_prefix("e2ee:").unwrap();
    assert_eq!(bob_id.open(&sender, cipher).unwrap(), "halo rahasia");

    // --- Typing dari alice sampai ke klien bob lewat WS.
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = seen.clone();
    let author = ApiAuthor { id: "bob".into(), name: "bob".into() };
    let bob_reader = bob_api.clone();
    let reader = tokio::spawn(async move {
        let _ = tokio::time::timeout(
            Duration::from_secs(3),
            bob_reader.subscribe(author, move |ev| {
                if let ApiEvent::Typing { author, .. } = ev {
                    sink.lock().unwrap().push(author);
                }
            }),
        )
        .await;
    });
    tokio::time::sleep(Duration::from_millis(400)).await;
    alice_api.send_typing(&dm.id).await.unwrap();
    reader.await.unwrap();
    assert_eq!(seen.lock().unwrap().as_slice(), ["alice".to_string()]);

    // --- Role: server dibuat alice, bob anggota biasa.
    let server = alice_api.create_server("Tim").await.unwrap();
    assert!(bob_api.create_channel(&server.id, "rahasia").await.is_err());

    let owner_api = ServerApi::new(&base, None).unwrap();
    let bob_login = owner_api.login("bob", "rahasia123").await.unwrap();
    let bob = ServerApi::new(&base, Some(bob_login.token)).unwrap();
    assert!(bob.create_channel(&server.id, "rahasia").await.is_err());

    let members = alice_api.members(&server.id).await.unwrap();
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].role, "owner");

    let added = alice_api.add_member(&server.id, "bob", "admin").await.unwrap();
    assert_eq!(added.role, "admin");
    assert!(bob.create_channel(&server.id, "rahasia").await.is_ok());

    // Admin tak bisa mengangkat admin lain, owner bisa.
    let carol_api = ServerApi::new(&base, None).unwrap();
    carol_api.register("carol", "rahasia123").await.unwrap();
    assert!(bob.add_member(&server.id, "carol", "admin").await.is_err());
    assert!(alice_api.add_member(&server.id, "carol", "member").await.is_ok());

    // Pesan orang lain hanya bisa dihapus admin/owner.
    let channel = alice_api.create_channel(&server.id, "umum").await.unwrap();
    let msg = bob
        .send_message(&channel.id, "halo tim", None)
        .await
        .unwrap();
    assert!(alice_api.delete_message(&channel.id, &msg.id).await.is_ok());

    // Bob dikeluarkan -> kehilangan akses channel server itu.
    assert!(alice_api.remove_member(&server.id, "bob").await.is_ok());
    assert!(bob.create_channel(&server.id, "lagi").await.is_err());
}
