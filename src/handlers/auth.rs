use axum::{http::StatusCode, Json, extract::State};
use bcrypt::{hash, DEFAULT_COST};
use std::sync::Arc;

use crate::{
    models::user::{CreateUser, UserResponse}, 
    utils::error::AppError,
    state::AppState,
    db::repository::user_repository::{UserRepository, UserRepo}  
};

pub async fn sign_up(
    State(state): State<AppState>,
    Json(payload): Json<CreateUser>,
) -> Result<Json<UserResponse>, AppError> {
    // Validate input
    // if payload.email.is_empty() || payload.fullname.is_empty() || payload.password.is_empty() {
    //     return Err(AppError::new(
    //         axum::http::StatusCode::BAD_REQUEST,
    //         "Email, fullname, and password are required",
    //     ));
    // }

    // if payload.password.len() < 8 {
    //     return Err(AppError::new(
    //         axum::http::StatusCode::BAD_REQUEST,
    //         "Password must be at least 8 characters",
    //     ));
    // }

    let email = payload.email.ok_or_else(|| AppError::new(
        StatusCode::BAD_REQUEST,
        "email is required",
    ))?;

    let fullname = payload.fullname.ok_or_else(|| AppError::new(
        StatusCode::BAD_REQUEST,
        "fullname is required",
    ))?;

    let password = payload.password.ok_or_else(|| AppError::new(
        StatusCode::BAD_REQUEST,
        "password is required",
    ))?;

    // Create UserRepository instance
    let user_repo = UserRepository::new(
        state.pool.clone(), 
        state.secret_key.clone()
    );

    // Check if user already exists USING REPOSITORY
    if user_repo.find_by_email(&email).await?.is_some() {
        return Err(AppError::new(
            StatusCode::CONFLICT,
            "User with this email already exists",
        ));
    }

    // // Check if user already exists
    // let existing_user = sqlx::query!(
    //     "SELECT id FROM users WHERE email = $1",
    //     payload.email
    // )
    // .fetch_optional(&state.pool)
    // .await
    // .map_err(|e| AppError::new(
    //     axum::http::StatusCode::INTERNAL_SERVER_ERROR,
    //     format!("Database error: {}", e),
    // ))?;

    // if existing_user.is_some() {
    //     return Err(AppError::new(
    //         axum::http::StatusCode::CONFLICT,
    //         "User with this email already exists",
    //     ));
    // }

    // Hash password
    let password_hash = hash(&password, DEFAULT_COST)
        .map_err(|_| AppError::new(
            StatusCode::INTERNAL_SERVER_ERROR, 
            "Failed to hash password"
        ))?;
    
    // Create user USING REPOSITORY
    let user = user_repo.create_user(CreateUser {
        email: Some(email),
        fullname: Some(fullname),
        password: Some(password),
    }, &password_hash)
        .await
        .map_err(|e| AppError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to create user: {}", e),
        ))?;

    // // Create user
    // let user = sqlx::query_as::<_, User>(
    //     "INSERT INTO users (email, password_hash) VALUES ($1, $2) RETURNING *",
    // )
    // .bind(payload.email)
    // .bind(password_hash)
    // .fetch_one(&state.pool)
    // .await
    // .map_err(|e| AppError::new(
    //     axum::http::StatusCode::INTERNAL_SERVER_ERROR,
    //     format!("Failed to create user: {}", e),
    // ))?;

    // Return response without password hash
    Ok(Json(UserResponse {
        id: user.id,
        email: user.email,
        created_at: user.created_at,
    }))
}