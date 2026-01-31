use axum::{extract::State, http::StatusCode, Json, response::IntoResponse};
use crate::AppState;
use crate::models::{CreateUser, LoginUser, AuthResponse, User, Claims, UserRole};
use pwhash;
use jsonwebtoken::{encode, Header, EncodingKey};
use chrono::{Utc, Duration};
use std::sync::Arc;
use tracing::error;

pub async fn register_user(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateUser>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    // Basic validation
    if payload.username.is_empty() || payload.email.is_empty() || payload.password.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "All fields are required".to_string()));
    }
    if payload.password.len() < 8 {
        return Err((StatusCode::BAD_REQUEST, "Password must be at least 8 characters long".to_string()));
    }
    let password_hash = pwhash::bcrypt::hash(&payload.password).map_err(|err| {
        error!("Password hashing failed: {}", err);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Password hashing failed: {}", err),
        )
    })?;
    // Insert user into database
    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (username, email, password_hash, is_active, role, created_at) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id, username, email, password_hash, is_active, role, created_at",
    )
    .bind(&payload.username)
    .bind(&payload.email)
    .bind(&password_hash)
    .bind(true)
    .bind(UserRole::User)
    .bind(Utc::now())
    .fetch_one(&state.db_pool)
    .await
    .map_err(|err| {
        error!("Failed to create user: {}", err);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to create user: {}", err),
        )
    })?;

    Ok(Json(user))
}

pub async fn login_user(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginUser>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    // Fetch user from database
    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, email, password_hash, is_active, role, created_at FROM users WHERE username = $1",
    )
    .bind(&payload.username)
    .fetch_optional(&state.db_pool)
    .await
    .map_err(|err| {
        error!("Failed to fetch user: {}", err);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to fetch user: {}", err),
        )
    })?;

    let user = match user {
        Some(user) => user,
        None => {
            return Err((
                StatusCode::UNAUTHORIZED,
                "Invalid username or password".to_string(),
            ))
        }
    };

    // Verify password
    if !pwhash::bcrypt::verify(&payload.password, &user.password_hash) {
        return Err((
            StatusCode::UNAUTHORIZED,
            "Invalid username or password".to_string(),
        ));
    }

    // Create JWT token
    let expiration = Utc::now() + Duration::hours(24);
    let claims = Claims {
        sub: user.id,
        username: user.username.clone(),
        role: user.role.clone(),
        exp: expiration.timestamp() as usize,
        iat: Utc::now().timestamp() as usize,
    };

    let secret = state.settings.jwt.secret.as_bytes();
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret),
    )
    .map_err(|err| {
        error!("Token generation failed: {}", err);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Token generation failed: {}", err),
        )
    })?;

    Ok(Json(AuthResponse { token }))
}