use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User{
    pub id: i32,
    pub name: String,

    #[serde(skip_serializing)]
    pub password: String,
}