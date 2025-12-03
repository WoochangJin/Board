use serde::{Serialize, Deserialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};

use crate::models::users::UserEntity;     // publisher용

// =======================================================
// DB 레코드 전용 모델 (sqlx가 자동으로 매핑하는 타입)
// =======================================================
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct PostEntity {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub publisher_id: i64,
    pub post_time: DateTime<Utc>,
}

// =======================================================
// 클라이언트 응답용 구조체 (publisher까지 포함)
// =======================================================
#[derive(Debug, Clone, Serialize)]
pub struct PostResponse {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub publisher: UserEntity,
    pub post_time: DateTime<Utc>,
}

impl PostResponse {
    pub fn from_entity(entity: PostEntity, publisher: UserEntity) -> Self {
        Self {
            id: entity.id,
            title: entity.title,
            content: entity.content, publisher,
            post_time: entity.post_time,
        }
    }
}

// =======================================================
// 게시글 생성 요청 DTO
// =======================================================
#[derive(Debug, Clone, Deserialize)]
pub struct CreatePost {
    pub title: String,
    pub content: String,
}
