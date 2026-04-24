# 🦀 db_mongo — REST API для управления пользователями

REST API на **Rust (Actix-Web)** с подключением к **MongoDB** для CRUD-операций над пользователями.

## 📋 Содержание

- [Требования](#-требования)
- [Установка MongoDB](#-установка-mongodb)
- [Настройка проекта](#-настройка-проекта)
- [Сборка и запуск](#-сборка-и-запуск)
- [API Endpoints](#-api-endpoints)
- [Примеры запросов](#-примеры-запросов)
- [Структура проекта](#-структура-проекта)
- [Управление сервисом MongoDB](#-управление-сервисом-mongodb)

---

## 🔧 Требования

- **Rust** (1.70+) — [установка](https://rustup.rs/)
- **MongoDB** (6.0+) — инструкции ниже
- **curl** или **Postman** — для тестирования API

---

## 🍃 Установка MongoDB

### macOS (Homebrew)

```bash
# Добавляем tap MongoDB
brew tap mongodb/brew

# Устанавливаем MongoDB Community Edition
brew install mongodb-community@7.0

# Запускаем MongoDB как сервис
brew services start mongodb-community@7.0
```

### Ubuntu / Debian

```bash
# Импортируем публичный ключ
curl -fsSL https://www.mongodb.org/static/pgp/server-7.0.asc | \
  sudo gpg -o /usr/share/keyrings/mongodb-server-7.0.gpg --dearmor

# Добавляем репозиторий
echo "deb [ signed-by=/usr/share/keyrings/mongodb-server-7.0.gpg ] https://repo.mongodb.org/apt/ubuntu jammy/mongodb-org/7.0 multiverse" | \
  sudo tee /etc/apt/sources.list.d/mongodb-org-7.0.list

# Устанавливаем
sudo apt-get update
sudo apt-get install -y mongodb-org

# Запускаем
sudo systemctl start mongod
sudo systemctl enable mongod
```

### Windows

1. Скачайте установщик с [mongodb.com/try/download/community](https://www.mongodb.com/try/download/community)
2. Запустите `.msi` файл и следуйте инструкциям
3. Убедитесь, что выбрана опция «Install as a Service»

### Docker (любая ОС)

```bash
docker run -d --name mongodb -p 27017:27017 mongo:7.0
```

### Проверка подключения

```bash
# Подключаемся к MongoDB через mongosh
mongosh

# Должно появиться приглашение:
# test>
```

---

## ⚙️ Настройка проекта

### 1. Клонируйте репозиторий

```bash
git clone <url-репозитория>
cd db_mongo
```

### 2. Настройте переменные окружения

Файл `.env` в корне проекта:

```env
MONGODB_URI=mongodb://localhost:27017
DATABASE_NAME=users_db
```

| Переменная      | Описание                          | По умолчанию               |
|-----------------|-----------------------------------|----------------------------|
| `MONGODB_URI`   | URI подключения к MongoDB         | `mongodb://localhost:27017` |
| `DATABASE_NAME` | Имя базы данных                   | `users_db`                 |

> **Примечание:** Если MongoDB запущена с аутентификацией, используйте формат:
> ```
> MONGODB_URI=mongodb://username:password@localhost:27017
> ```

---

## 🚀 Сборка и запуск

```bash
# Сборка проекта
cargo build

# Запуск в режиме разработки
cargo run
```

При успешном запуске вы увидите:

```
[INFO  db_mongo] ✅ Успешное подключение к MongoDB
[INFO  db_mongo] 🚀 Сервер запускается на http://127.0.0.1:8080
```

Сервер будет доступен по адресу **http://127.0.0.1:8080**.

---

## 📡 API Endpoints

| Метод    | URL                | Описание                            |
|----------|--------------------|-------------------------------------|
| `POST`   | `/api/users`       | Создание нового пользователя        |
| `GET`    | `/api/users`       | Получение списка всех пользователей |
| `GET`    | `/api/users/{id}`  | Получение пользователя по ID        |
| `PATCH`  | `/api/users/{id}`  | Обновление информации пользователя  |
| `DELETE` | `/api/users/{id}`  | Удаление пользователя               |

### Модель пользователя

| Поле         | Тип       | Описание                             |
|--------------|-----------|--------------------------------------|
| `id`         | `string`  | Уникальный идентификатор (ObjectId)  |
| `first_name` | `string`  | Имя пользователя                    |
| `last_name`  | `string`  | Фамилия пользователя                |
| `age`        | `integer` | Возраст пользователя                |
| `created_at` | `integer` | Время создания (Unix timestamp)      |
| `updated_at` | `integer` | Время обновления (Unix timestamp)    |

---

## 💡 Примеры запросов

### Создание пользователя

```bash
curl -X POST http://127.0.0.1:8080/api/users \
  -H "Content-Type: application/json" \
  -d '{
    "first_name": "Иван",
    "last_name": "Петров",
    "age": 25
  }'
```

**Ответ** (201 Created):

```json
{
  "id": "6626a1f2e3b4c5d6f7890abc",
  "first_name": "Иван",
  "last_name": "Петров",
  "age": 25,
  "created_at": 1713945074,
  "updated_at": 1713945074
}
```

### Получение всех пользователей

```bash
curl http://127.0.0.1:8080/api/users
```

**Ответ** (200 OK):

```json
[
  {
    "id": "6626a1f2e3b4c5d6f7890abc",
    "first_name": "Иван",
    "last_name": "Петров",
    "age": 25,
    "created_at": 1713945074,
    "updated_at": 1713945074
  }
]
```

### Получение пользователя по ID

```bash
curl http://127.0.0.1:8080/api/users/6626a1f2e3b4c5d6f7890abc
```

### Обновление пользователя (частичное)

```bash
curl -X PATCH http://127.0.0.1:8080/api/users/6626a1f2e3b4c5d6f7890abc \
  -H "Content-Type: application/json" \
  -d '{
    "age": 26
  }'
```

> Можно передавать только те поля, которые нужно обновить. Поле `updated_at` обновится автоматически.

### Удаление пользователя

```bash
curl -X DELETE http://127.0.0.1:8080/api/users/6626a1f2e3b4c5d6f7890abc
```

**Ответ** (200 OK):

```json
{
  "message": "Пользователь с id 6626a1f2e3b4c5d6f7890abc удалён"
}
```

---

## 📁 Структура проекта

```
db_mongo/
├── Cargo.toml                     # Зависимости проекта
├── .env                           # Переменные окружения
└── src/
    ├── main.rs                    # Точка входа, настройка сервера и маршрутов
    ├── db/
    │   ├── mod.rs                 # Модуль базы данных
    │   └── init.rs                # Подключение к MongoDB
    ├── handlers/
    │   ├── mod.rs                 # Модуль обработчиков
    │   └── user_handlers.rs       # CRUD-обработчики для пользователей
    └── models/
        ├── mod.rs                 # Модуль моделей
        └── user.rs                # Модели User, CreateUser, UpdateUser, UserResponse
```

---

## 🔄 Управление сервисом MongoDB

### macOS (Homebrew)

```bash
# Запустить MongoDB
brew services start mongodb-community

# Остановить MongoDB
brew services stop mongodb-community

# Перезапустить MongoDB
brew services restart mongodb-community

# Проверить статус
brew services list
```

> **Примечание:** Хотя установка идёт с версией (`mongodb-community@7.0`), сервис регистрируется как `mongodb-community` без суффикса версии.

### Linux (systemd)

```bash
# Запустить MongoDB
sudo systemctl start mongod

# Остановить MongoDB
sudo systemctl stop mongod

# Перезапустить MongoDB
sudo systemctl restart mongod

# Проверить статус
sudo systemctl status mongod

# Включить автозапуск при загрузке системы
sudo systemctl enable mongod

# Отключить автозапуск
sudo systemctl disable mongod
```

### Windows (Службы)

```powershell
# Запустить MongoDB (от имени администратора)
net start MongoDB

# Остановить MongoDB
net stop MongoDB

# Или через sc:
sc start MongoDB
sc stop MongoDB
```

Также можно управлять через **Службы Windows** (`services.msc`) → найти «MongoDB Server».

### Docker

```bash
# Запустить контейнер
docker start mongodb

# Остановить контейнер
docker stop mongodb

# Перезапустить контейнер
docker restart mongodb

# Проверить статус
docker ps -a --filter name=mongodb
```

---

## 🛠 Возможные проблемы

### MongoDB не запускается

```bash
# Проверьте статус
brew services list          # macOS
sudo systemctl status mongod  # Linux
```

### Ошибка подключения к MongoDB

Убедитесь, что:
1. MongoDB запущена и слушает порт `27017`
2. URI в `.env` указан корректно
3. Если используете Docker: контейнер запущен (`docker ps`)

### Порт 8080 занят

Измените порт в `src/main.rs`:

```rust
.bind("127.0.0.1:3000")?  // замените на свободный порт
```
# frontend_and_backend_development_db_mongo
