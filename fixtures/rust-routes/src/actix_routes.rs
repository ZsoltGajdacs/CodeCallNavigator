use actix_web::{App, HttpServer, web};

async fn create_item() -> &'static str {
    "created"
}

fn main() {
    let _server = HttpServer::new(|| App::new().route("/items", web::post().to(create_item)));
}
