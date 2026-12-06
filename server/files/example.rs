// Pompei brain — example file
// Stream this from the UI to see word-by-word highlighting in action.

use actix_web::{get, web, App, HttpServer};

/// The leader brain greets a request and streams a reply.
async fn brain(message: &str) -> String {
    format!("You asked: {} — here is my answer.", message)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Pompei leader brain starting on 0.0.0.0:8080");
    HttpServer::new(|| App::new())
        .bind("0.0.0.0:8080")?
        .run()
        .await
}
