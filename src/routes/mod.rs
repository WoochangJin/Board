pub mod post;

use axum::{Router, routing::get, };

pub fn create_router() -> Router {
    Router::new()
        .nest("/api/posts", post::post_routes())
}