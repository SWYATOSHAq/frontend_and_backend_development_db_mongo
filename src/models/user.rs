use bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

/// Сущность «Пользователь» — полная модель из MongoDB
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub first_name: String,
    pub last_name: String,
    pub age: i32,
    pub created_at: i64,
    pub updated_at: i64,
}

/// DTO для создания нового пользователя (POST /api/users)
#[derive(Debug, Deserialize)]
pub struct CreateUser {
    pub first_name: String,
    pub last_name: String,
    pub age: i32,
}

/// DTO для обновления пользователя (PUT /api/users/{id})
#[derive(Debug, Deserialize)]
pub struct UpdateUser {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub age: Option<i32>,
}

/// Модель для JSON-ответа (с id в виде строки)
#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub age: i32,
    pub created_at: i64,
    pub updated_at: i64,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        UserResponse {
            id: user.id.map(|oid| oid.to_hex()).unwrap_or_default(),
            first_name: user.first_name,
            last_name: user.last_name,
            age: user.age,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}
