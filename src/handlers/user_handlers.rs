use actix_web::{web, HttpResponse, Responder};
use bson::{doc, oid::ObjectId};
use chrono::Utc;
use futures::TryStreamExt;
use mongodb::Database;

use crate::db::init::get_users_collection;
use crate::models::user::{CreateUser, UpdateUser, User, UserResponse};

/// POST /api/users — Создание нового пользователя
pub async fn create_user(
    db: web::Data<Database>,
    body: web::Json<CreateUser>,
) -> impl Responder {
    let collection = get_users_collection(db.get_ref());

    let now = Utc::now().timestamp();

    let new_user = User {
        id: None,
        first_name: body.first_name.clone(),
        last_name: body.last_name.clone(),
        age: body.age,
        created_at: now,
        updated_at: now,
    };

    match collection.insert_one(&new_user, None).await {
        Ok(result) => {
            let mut user = new_user;
            user.id = result.inserted_id.as_object_id();
            let response: UserResponse = user.into();
            log::info!("Создан пользователь: {}", response.id);
            HttpResponse::Created().json(response)
        }
        Err(e) => {
            log::error!("Ошибка создания пользователя: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Ошибка создания: {}", e)
            }))
        }
    }
}

/// GET /api/users — Получение списка всех пользователей
pub async fn get_all_users(db: web::Data<Database>) -> impl Responder {
    let collection = get_users_collection(db.get_ref());

    match collection.find(None, None).await {
        Ok(cursor) => {
            let users: Vec<User> = cursor.try_collect().await.unwrap_or_default();
            let response: Vec<UserResponse> = users.into_iter().map(|u| u.into()).collect();
            HttpResponse::Ok().json(response)
        }
        Err(e) => {
            log::error!("Ошибка получения пользователей: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Ошибка: {}", e)
            }))
        }
    }
}

/// GET /api/users/{id} — Получение пользователя по ID
pub async fn get_user_by_id(
    db: web::Data<Database>,
    path: web::Path<String>,
) -> impl Responder {
    let collection = get_users_collection(db.get_ref());
    let id_str = path.into_inner();

    let object_id = match ObjectId::parse_str(&id_str) {
        Ok(oid) => oid,
        Err(_) => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Некорректный формат ID"
            }));
        }
    };

    match collection.find_one(doc! { "_id": object_id }, None).await {
        Ok(Some(user)) => {
            let response: UserResponse = user.into();
            HttpResponse::Ok().json(response)
        }
        Ok(None) => {
            HttpResponse::NotFound().json(serde_json::json!({
                "error": format!("Пользователь с id {} не найден", id_str)
            }))
        }
        Err(e) => {
            log::error!("Ошибка поиска пользователя: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Ошибка: {}", e)
            }))
        }
    }
}

/// PUT /api/users/{id} — Обновление пользователя
pub async fn update_user(
    db: web::Data<Database>,
    path: web::Path<String>,
    body: web::Json<UpdateUser>,
) -> impl Responder {
    let collection = get_users_collection(db.get_ref());
    let id_str = path.into_inner();

    let object_id = match ObjectId::parse_str(&id_str) {
        Ok(oid) => oid,
        Err(_) => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Некорректный формат ID"
            }));
        }
    };

    let now = Utc::now().timestamp();

    // Собираем только переданные поля для обновления
    let mut update_doc = bson::Document::new();
    if let Some(ref first_name) = body.first_name {
        update_doc.insert("first_name", first_name.clone());
    }
    if let Some(ref last_name) = body.last_name {
        update_doc.insert("last_name", last_name.clone());
    }
    if let Some(age) = body.age {
        update_doc.insert("age", age);
    }
    update_doc.insert("updated_at", now);

    if update_doc.len() <= 1 {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Нет полей для обновления"
        }));
    }

    let update = doc! { "$set": update_doc };

    match collection
        .find_one_and_update(doc! { "_id": object_id }, update, None)
        .await
    {
        Ok(Some(_)) => {
            // Возвращаем обновлённый документ
            match collection.find_one(doc! { "_id": object_id }, None).await {
                Ok(Some(updated_user)) => {
                    let response: UserResponse = updated_user.into();
                    log::info!("Обновлён пользователь: {}", id_str);
                    HttpResponse::Ok().json(response)
                }
                _ => HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Ошибка получения обновлённого пользователя"
                })),
            }
        }
        Ok(None) => {
            HttpResponse::NotFound().json(serde_json::json!({
                "error": format!("Пользователь с id {} не найден", id_str)
            }))
        }
        Err(e) => {
            log::error!("Ошибка обновления пользователя: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Ошибка: {}", e)
            }))
        }
    }
}

/// DELETE /api/users/{id} — Удаление пользователя
pub async fn delete_user(
    db: web::Data<Database>,
    path: web::Path<String>,
) -> impl Responder {
    let collection = get_users_collection(db.get_ref());
    let id_str = path.into_inner();

    let object_id = match ObjectId::parse_str(&id_str) {
        Ok(oid) => oid,
        Err(_) => {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "Некорректный формат ID"
            }));
        }
    };

    match collection.delete_one(doc! { "_id": object_id }, None).await {
        Ok(result) => {
            if result.deleted_count == 1 {
                log::info!("Удалён пользователь: {}", id_str);
                HttpResponse::Ok().json(serde_json::json!({
                    "message": format!("Пользователь с id {} удалён", id_str)
                }))
            } else {
                HttpResponse::NotFound().json(serde_json::json!({
                    "error": format!("Пользователь с id {} не найден", id_str)
                }))
            }
        }
        Err(e) => {
            log::error!("Ошибка удаления пользователя: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Ошибка: {}", e)
            }))
        }
    }
}
