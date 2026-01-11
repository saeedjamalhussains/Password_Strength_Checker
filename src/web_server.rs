use actix_files::Files;
use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use password_strength_checker::{check_strength, Strength};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct CheckRequest {
    password: String,
}

#[derive(Serialize)]
struct CheckResponse {
    strength: Strength,
    score: u8,
}

async fn check_password_strength(req: web::Json<CheckRequest>) -> impl Responder {
    let (strength, score) = check_strength(&req.password);
    HttpResponse::Ok().json(CheckResponse { strength, score })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Starting server at http://127.0.0.1:8081");
    HttpServer::new(|| {
        App::new()
            .route("/api/check", web::post().to(check_password_strength))
            .service(Files::new("/", "./static").index_file("index.html"))
    })
    .bind(("127.0.0.1", 8081))?
    .run()
    .await
}
