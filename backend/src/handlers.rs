use axum::{extract::{State, Path}, Json};
use std::sync::Arc;
use crate::AppState;
use crate::models::{Todo, CreateTodo, UpdateTodo};
use crate::errors::{ApiResponse, ApiError};
use sqlx;

pub async fn list_todos(
    State(state): State<Arc<AppState>>) -> Result<ApiResponse<Vec<Todo>>, ApiError> {
    let todos = sqlx::query_as::<_, Todo>("SELECT id, title, description, completed, created_at, updated_at FROM todos")
        .fetch_all(&state.db_pool)
        .await
        .map_err(|err| ApiError::DatabaseError(format!("Failed to fetch todos: {}", err)))?;
    Ok(ApiResponse::Ok(todos))
}

pub async fn get_todo(
        Path(id): Path<i32>,
        State(state): State<Arc<AppState>>) -> Result<ApiResponse<Todo>, ApiError> {
    let todo = sqlx::query_as::<_, Todo>("SELECT id, title, description, completed, created_at, updated_at FROM todos WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db_pool)
        .await
        .map_err(|e| ApiError::DatabaseError(format!("Failed to fetch todo: {}", e)))?;
    match todo {
        Some(t) => Ok(ApiResponse::Ok(t)),
        None => Err(ApiError::NotFound(format!("Todo with id {} not found", id))),
    }
}

pub async fn create_todo(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateTodo>,
) -> Result<ApiResponse<Todo>, ApiError> {
    let todo = sqlx::query_as::<_, Todo>(
        "INSERT INTO todos (title, description) VALUES ($1, $2) RETURNING id, title, description, completed, created_at, updated_at",
    )
    .bind(payload.title)
    .bind(payload.description)
    .fetch_one(&state.db_pool)
    .await
    .map_err(|err| ApiError::DatabaseError(format!("Failed to create todo: {}", err)))?;
    Ok(ApiResponse::Created(todo))
}

pub async fn update_todo(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateTodo>,
) -> Result<ApiResponse<Todo>, ApiError> {
    // Build dynamic SQL query based on provided fields
    let mut query = String::from("UPDATE todos SET ");
    let mut updates = Vec::new();
    let mut param_count = 1;
    
    if payload.title.is_some() {
        updates.push(format!("title = ${}", param_count));
        param_count += 1;
    }
    if payload.description.is_some() {
        updates.push(format!("description = ${}", param_count));
        param_count += 1;
    }
    if payload.completed.is_some() {
        updates.push(format!("completed = ${}", param_count));
        param_count += 1;
    }
    
    if updates.is_empty() {
        return Err(ApiError::BadRequest("No fields to update".to_string()));
    }
    
    query.push_str(&updates.join(", "));
    query.push_str(&format!(", updated_at = NOW() WHERE id = ${} RETURNING id, title, description, completed, created_at, updated_at", param_count));
    
    let mut query_builder = sqlx::query_as::<_, Todo>(&query);
    
    if let Some(title) = payload.title {
        query_builder = query_builder.bind(title);
    }
    if let Some(description) = payload.description {
        query_builder = query_builder.bind(description);
    }
    if let Some(completed) = payload.completed {
        query_builder = query_builder.bind(completed);
    }
    query_builder = query_builder.bind(id);
    
    let todo = query_builder
        .fetch_optional(&state.db_pool)
        .await
        .map_err(|e| ApiError::DatabaseError(format!("Failed to update todo: {}", e)))?;
        
    match todo {
        Some(t) => Ok(ApiResponse::Ok(t)),
        None => Err(ApiError::NotFound(format!("Todo with id {} not found", id))),
    }
}
pub async fn delete_todo(
    Path(id): Path<i32>,
    State(state): State<Arc<AppState>>,
) -> Result<ApiResponse<()>, ApiError> {
    let result = sqlx::query("DELETE FROM todos WHERE id = $1")
        .bind(id)
        .execute(&state.db_pool)
        .await
        .map_err(|e| ApiError::DatabaseError(format!("Failed to delete todo: {}", e)))?;
    if result.rows_affected() == 0 {
        Err(ApiError::NotFound(format!("Todo with id {} not found", id)))
    } else {
        Ok(ApiResponse::NoContent)
    }
}
