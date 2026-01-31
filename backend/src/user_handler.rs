use axum::{
    extract::State,
    http::StatusCode,
    Extension,
    Json,
};
use std::sync::Arc;
use crate::{AppState, models::{Claims, User}};

pub async fn get_user_profile(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<User>, StatusCode> {
    let user = sqlx::query_as::<_, User>("SELECT id, username, email, password_hash, is_active, role, created_at FROM users WHERE id = $1")
        .bind(claims.sub)
        .fetch_one(&state.db_pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(user))
}