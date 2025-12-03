use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use crate::models::posts::{PostResponse};

//DB
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserEntity{
    pub id: i32,
    pub name: String,

    #[serde(skip_serializing)]
    pub password: String,
}

//Client
#[derive(Debug, Clone, Serialize)]
pub struct UserResponse {
    pub id: i32,
    pub name: String,
    pub posts: Vec<PostResponse>,
}

impl UserResponse {
    pub fn new(user: UserEntity, posts: Vec<PostResponse>) -> Self {
        Self {
            id: user.id,
            name: user.name,
            posts,
        }
    }
}