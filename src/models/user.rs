use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub fullname: String,
    pub email: String,         // decrypted String
    pub password_hash: String,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUser {
    pub email: Option<String>,
    pub fullname: Option<String>,
    pub password: Option<String>,
}

#[derive(sqlx::FromRow, Debug)]
pub struct UserDb {
    pub id: Uuid,
    pub fullname: Vec<u8>,
    pub email: Vec<u8>,        // encrypted bytea
    pub password_hash: String,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginUser {
    pub email: String,
    pub password: String,
}

// Add this new struct for response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: Option<String>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub struct CreateUserResponse {
    pub id: Uuid,
    pub email: String,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

// Helper struct for decrypted email operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecryptedUser {
    pub id: Uuid,
    pub email: String,  // Decrypted email
    pub password_hash: String,
    pub fullname: String,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl TryFrom<User> for DecryptedUser {
    type Error = crate::utils::error::AppError;
    
    fn try_from(user: User) -> Result<Self, Self::Error> {
        // You'll need to implement decryption here
        // For now, we'll assume email is stored as plain text in bytes (not recommended)
        let email = String::from_utf8(user.email.into_bytes())
            .map_err(|e| crate::utils::error::AppError::new(
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to decrypt email: {}", e),
            ))?;
            
        Ok(Self {
            id: user.id,
            email,
            password_hash: user.password_hash,
            fullname: user.fullname,
            created_at: user.created_at,
            updated_at: user.updated_at,
        })
    }
}