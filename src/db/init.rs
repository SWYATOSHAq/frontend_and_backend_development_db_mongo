use mongodb::{Client, Collection, Database};
use crate::models::user::User;

/// Подключение к MongoDB и получение базы данных
pub async fn init_db(uri: &str, db_name: &str) -> Database {
    let client = Client::with_uri_str(uri)
        .await
        .expect("Ошибка подключения к MongoDB");

    // Проверяем подключение
    client
        .database("admin")
        .run_command(bson::doc! { "ping": 1 }, None)
        .await
        .expect("Не удалось подключиться к MongoDB (ping failed)");

    log::info!("✅ Успешное подключение к MongoDB");

    client.database(db_name)
}

/// Получить коллекцию пользователей
pub fn get_users_collection(db: &Database) -> Collection<User> {
    db.collection::<User>("users")
}
