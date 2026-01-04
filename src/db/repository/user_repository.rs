use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;
use std::sync::Arc;
use sqlx::FromRow;

use crate::models::user::{User, CreateUser};

#[async_trait]
pub trait UserRepo: Send + Sync {
    async fn find_by_email(&self, email: &str) -> Result<Option<UserRow>, sqlx::Error>;
    async fn create_user(&self, payload: CreateUser, password_hash: &str)
        -> Result<UserRow, sqlx::Error>;
}

pub struct UserRepository {
    pub pool: Arc<PgPool>,
    pub secret_key: Arc<String>,
}

#[derive(FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub fullname: Option<String>, // decrypted result
    pub email: Option<String>, // decrypted result
    pub password_hash: String,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl UserRepository {
    pub fn new(pool: Arc<PgPool>, secret_key: Arc<String>) -> Self {
        Self { pool, secret_key }
    }
}

#[async_trait]
impl UserRepo for UserRepository {
    async fn find_by_email(&self, email: &str) -> Result<Option<UserRow>, sqlx::Error> {
        sqlx::query_as!(
            UserRow,
            r#"
            SELECT 
                id,
                COALESCE(
                    encode(decrypt(fullname, convert_to($2, 'UTF8'), 'aes'), 'escape'), 
                    ''
                ) AS fullname,
                COALESCE(
                    encode(decrypt(email, convert_to($2, 'UTF8'), 'aes'), 'escape'), 
                    ''
                ) AS email,
                password_hash,
                created_at,
                updated_at
            FROM users
            WHERE email = encrypt(convert_to($1, 'UTF8'), convert_to($2, 'UTF8'), 'aes')
            "#,
            email,
            &*self.secret_key  // Fixed: convert to bytes
        )
        .fetch_optional(&*self.pool)
        .await
    }

    async fn create_user(
        &self,
        payload: CreateUser,
        password_hash: &str
    ) -> Result<UserRow, sqlx::Error> {
        sqlx::query_as!(UserRow,
            r#"
            INSERT INTO users (fullname, email, password_hash)
            VALUES (
                encrypt(convert_to($1, 'UTF8'), convert_to($4, 'UTF8'), 'aes'),
                encrypt(convert_to($2, 'UTF8'), convert_to($4, 'UTF8'), 'aes'),
                $3
            )
            RETURNING
                id,
                COALESCE(
                    encode(decrypt(fullname, convert_to($4, 'UTF8'), 'aes'), 'escape'), 
                    ''
                ) AS fullname,
                COALESCE(
                    encode(decrypt(email, convert_to($4, 'UTF8'), 'aes'), 'escape'), 
                    ''
                ) AS email,
                password_hash,
                created_at,
                updated_at
            "#,
            payload.fullname,
            payload.email,
            password_hash,
            &*self.secret_key)
        .fetch_one(&*self.pool)
        .await
    }
}