// src/models.rs
// This file defines the data models used in the application.
// For example, we can define a Task struct here.

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
// Additional models can be defined here as needed.
#[derive(Deserialize, Debug)]
pub struct CreateTodo {
    pub title: String,
    pub description: Option<String>,
}
#[allow(dead_code)]
#[derive(Deserialize, Debug)]
pub struct UpdateTodo {
    pub title: Option<String>,
    pub description: Option<String>,
    pub completed: Option<bool>,
}
#[derive(Serialize, Deserialize, Debug, Clone, Type, PartialEq)]
#[sqlx(type_name = "user_role", rename_all = "lowercase")]
pub enum UserRole {
    Admin,
    User,
    Guest,
}
// In Claims struct, we use UserRole enum
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Claims {
    pub sub: i32, // Subject (user ID) - changed from i64 to match SERIAL
    pub username: String, // Username
    pub role: UserRole, // User role
    pub exp: usize, // Expiration time
    pub iat: usize, // Issued at
}
#[derive(Serialize, Deserialize, Debug, FromRow)]
pub struct User {
    pub id: i32, // Changed from i64 to match SERIAL (INT4)
    pub username: String,
    pub email: String,
    #[serde(skip_serializing)] // Do not serialize password hash
    pub password_hash: String,
    pub is_active: bool,
    pub role: UserRole, // add role field
    pub created_at: DateTime<Utc>,
}
#[derive(Deserialize, Debug)]
pub struct CreateUser {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[allow(dead_code)]
#[derive(Deserialize, Debug)]
pub struct UpdateUser {
    pub email: Option<String>,
    pub password: Option<String>,
    pub is_active: Option<bool>,
    pub role: Option<String>,
}
#[derive(Deserialize, Debug)]
pub struct LoginUser {
    pub username: String,
    pub password: String,
}
#[allow(dead_code)]
#[derive(Serialize, Deserialize, Debug)]
pub struct AuthResponse {
    pub token: String,
}
#[allow(dead_code)]
#[derive(Deserialize, Debug)]
pub struct ChangePassword {
    pub old_password: String,
    pub new_password: String,
}
#[allow(dead_code)]
#[derive(Deserialize, Debug)]
pub struct ResetPassword {
    pub email: String,
}
#[allow(dead_code)]
#[derive(Deserialize, Debug)]
pub struct ConfirmResetPassword {
    pub token: String,
    pub new_password: String,
}
#[allow(dead_code)]
#[derive(Deserialize, Debug)]
pub struct Pagination {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}