mod db;
mod handlers;
mod models;

use actix_web::{web, App, HttpServer, middleware};
use dotenv::dotenv;
use std::env;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Загружаем переменные окружения из .env
    dotenv().ok();
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));

    // Читаем настройки подключения
    let mongodb_uri = env::var("MONGODB_URI")
        .unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let db_name = env::var("DATABASE_NAME")
        .unwrap_or_else(|_| "users_db".to_string());

    // Инициализация подключения к MongoDB
    let database = db::init::init_db(&mongodb_uri, &db_name).await;

    log::info!("🚀 Сервер запускается на http://127.0.0.1:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(database.clone()))
            .wrap(middleware::Logger::default())
            // Маршруты для управления пользователями
            .route("/api/users", web::post().to(handlers::user_handlers::create_user))
            .route("/api/users", web::get().to(handlers::user_handlers::get_all_users))
            .route("/api/users/{id}", web::get().to(handlers::user_handlers::get_user_by_id))
            .route("/api/users/{id}", web::patch().to(handlers::user_handlers::update_user))
            .route("/api/users/{id}", web::delete().to(handlers::user_handlers::delete_user))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
