//! P2P offline: dua endpoint iroh di mesin yang sama, tanpa relay/DNS.
//! Server menyimpan satu pesan; klien mengambil riwayat lewat ticket.

#![cfg(feature = "p2p")]

use discordo_protocol::Author;
use discordo_server::{p2p, AppState, Db};
use std::time::Duration;

fn author() -> Author {
    Author { id: "u-me".into(), name: "Wildan".into() }
}

#[tokio::test]
async fn history_over_ticket_without_server() {
    let state = AppState::new(Db::open_memory().unwrap(), None);
    state.store("c-p2p", &author(), "halo lewat quic", None).unwrap();

    let server_ep = p2p::bind().await.expect("bind server");
    let ticket = p2p::ticket(&server_ep);
    let _router = p2p::serve(server_ep, state);

    let client_ep = p2p::bind().await.expect("bind client");
    let messages = tokio::time::timeout(
        Duration::from_secs(20),
        p2p::fetch_with(&client_ep, &ticket, "c-p2p", 0),
    )
    .await
    .expect("timeout p2p")
    .expect("fetch p2p");

    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].content, "halo lewat quic");
    assert_eq!(messages[0].channel_id, "c-p2p");
}

#[tokio::test]
async fn ticket_parses_back_to_an_endpoint_addr() {
    let ep = p2p::bind().await.expect("bind");
    let ticket = p2p::ticket(&ep);
    let (id, addr) = ticket.split_once('@').expect("format id@ip:port");
    assert_eq!(id, ep.id().to_string());
    assert!(addr.parse::<std::net::SocketAddr>().is_ok(), "alamat tidak valid: {addr}");
}

/// Ticket memakai IP LAN mesin ini (bukan loopback) · jalur yang dipakai
/// mesin lain di jaringan yang sama.
#[tokio::test]
async fn history_over_lan_ticket() {
    let Some(ip) = lan_ip() else {
        eprintln!("lewati: tidak ada IP LAN");
        return;
    };
    let state = AppState::new(Db::open_memory().unwrap(), None);
    state.store("c-lan", &author(), "halo lan", None).unwrap();

    let server_ep = p2p::bind().await.expect("bind server");
    let ticket = p2p::ticket_with(&server_ep, ip);
    assert!(ticket.ends_with(&format!(":{ip}")) || ticket.contains(&ip.to_string()));
    let _router = p2p::serve(server_ep, state);

    let client_ep = p2p::bind().await.expect("bind client");
    let messages = tokio::time::timeout(
        Duration::from_secs(20),
        p2p::fetch_with(&client_ep, &ticket, "c-lan", 0),
    )
    .await
    .expect("timeout p2p lan")
    .expect("fetch p2p lan");
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].content, "halo lan");
}

fn lan_ip() -> Option<std::net::IpAddr> {
    let sock = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    let ip = sock.local_addr().ok()?.ip();
    if ip.is_loopback() {
        None
    } else {
        Some(ip)
    }
}
