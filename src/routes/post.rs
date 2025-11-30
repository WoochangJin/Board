use axum::{Router, routing::get, routing::post, };
use crate::handlers::post_handler;

pub fn post_routes() -> Router {
    Router::new()
        .route("/test", get(post_handler::test))
}