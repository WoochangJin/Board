// 최상위 모듈들 선언
mod db;
mod handlers;
mod middleware;
mod models;
mod repositories;
mod routes;
mod services;
mod utils;

use axum::serve;
use routes::create_router;
use tokio::net::TcpListener;
use tower_http::cors::{CorsLayer, Any};

#[tokio::main]
async fn main() {
    // 라우터 + CORS
    let app = create_router()
        .layer(
            CorsLayer::new()
                .allow_origin(Any)     // 프론트 접근 허용
                .allow_methods(Any)
                .allow_headers(Any),
        );

    // 서버 포트 열기
    let listener = TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("Failed to bind port");

    println!("🚀 Server running at http://localhost:8080");

    // 서버 실행 (Axum 최신 방식)
    if let Err(e) = serve(listener, app).await {
        eprintln!("server error: {e}");
    }
}
