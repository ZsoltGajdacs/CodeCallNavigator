use axum::{Router, routing::get};

async fn read_item() -> &'static str {
    "item"
}

async fn start(listener: tokio::net::TcpListener) -> std::io::Result<()> {
    axum::serve(listener, Router::new().route("/items", get(read_item))).await
}

fn main() {
    // Retain a server entry point without opening a socket.
    let _ = start;
}
