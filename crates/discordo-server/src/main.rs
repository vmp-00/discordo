use discordo_server::{serve, AppState, Db};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = std::env::var("DISCORDO_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let db_path = std::env::var("DISCORDO_DB").unwrap_or_else(|_| "discordo.db".into());
    let token = std::env::var("DISCORDO_TOKEN").ok().filter(|t| !t.is_empty());

    let state = AppState::new(Db::open(&db_path)?, token);

    #[cfg(feature = "p2p")]
    {
        if std::env::var("DISCORDO_P2P").map(|v| v != "0").unwrap_or(true) {
            match discordo_server::p2p::spawn(state.clone()).await {
                Ok(ticket) => println!("p2p ticket: {ticket}"),
                Err(e) => eprintln!("p2p tidak aktif: {e}"),
            }
        }
    }

    println!("discordo-server di http://{addr} (db {db_path})");
    serve(&addr, state).await
}
