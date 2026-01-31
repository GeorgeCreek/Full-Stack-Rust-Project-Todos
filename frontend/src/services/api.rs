use gloo_net::http::Request;
use serde::{Deserialize, Serialize};

// API base URL - uses environment variable at compile time, defaults to localhost
const API_BASE: &str = match option_env!("API_BASE_URL") {
    Some(url) => url,
    None => "http://localhost:3000/api",
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub email: String,
    pub is_active: bool,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTodo {
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTodo {
    pub title: Option<String>,
    pub description: Option<String>,
    pub completed: Option<bool>,
}

pub struct ApiClient;

impl ApiClient {
    pub async fn register(data: RegisterRequest) -> Result<User, String> {
        web_sys::console::log_1(&"🔄 Attempting registration...".into());
        let url = format!("{}/auth/register", API_BASE);
        web_sys::console::log_1(&format!("📡 URL: {}", url).into());
        
        let response = Request::post(&url)
            .json(&data)
            .map_err(|e| {
                let err = format!("JSON serialization error: {}", e);
                web_sys::console::error_1(&err.clone().into());
                err
            })?
            .send()
            .await
            .map_err(|e| {
                let err = format!("Network error: {}", e);
                web_sys::console::error_1(&err.clone().into());
                err
            })?;

        web_sys::console::log_1(&format!("📊 Response status: {}", response.status()).into());
        
        if response.ok() {
            let result = response.json().await.map_err(|e| format!("JSON parse error: {}", e));
            if result.is_ok() {
                web_sys::console::log_1(&"✅ Registration successful!".into());
            }
            result
        } else {
            let status = response.status();
            let text = response.text().await.unwrap_or_else(|_| String::from("Unknown error"));
            let err = format!("Registration failed: {} - {}", status, text);
            web_sys::console::error_1(&err.clone().into());
            Err(err)
        }
    }

    pub async fn login(data: LoginRequest) -> Result<AuthResponse, String> {
        web_sys::console::log_1(&"🔄 Attempting login...".into());
        let url = format!("{}/auth/login", API_BASE);
        web_sys::console::log_1(&format!("📡 URL: {}", url).into());
        
        let response = Request::post(&url)
            .json(&data)
            .map_err(|e| {
                let err = format!("JSON serialization error: {}", e);
                web_sys::console::error_1(&err.clone().into());
                err
            })?
            .send()
            .await
            .map_err(|e| {
                let err = format!("Network error: {}", e);
                web_sys::console::error_1(&err.clone().into());
                err
            })?;

        web_sys::console::log_1(&format!("📊 Response status: {}", response.status()).into());

        if response.ok() {
            let result = response.json().await.map_err(|e| format!("JSON parse error: {}", e));
            if result.is_ok() {
                web_sys::console::log_1(&"✅ Login successful!".into());
            }
            result
        } else {
            let status = response.status();
            let text = response.text().await.unwrap_or_else(|_| String::from("Unknown error"));
            let err = format!("Login failed: {} - {}", status, text);
            web_sys::console::error_1(&err.clone().into());
            Err(err)
        }
    }

    pub async fn create_todo(data: CreateTodo, token: &str) -> Result<Todo, String> {
        web_sys::console::log_1(&"🔄 Creating todo...".into());
        let url = format!("{}/todos", API_BASE);
        web_sys::console::log_1(&format!("📡 URL: {}", url).into());
        
        let response = Request::post(&url)
            .header("Authorization", &format!("Bearer {}", token))
            .json(&data)
            .map_err(|e| {
                let err = format!("JSON serialization error: {}", e);
                web_sys::console::error_1(&err.clone().into());
                err
            })?
            .send()
            .await
            .map_err(|e| {
                let err = format!("Network error: {}", e);
                web_sys::console::error_1(&err.clone().into());
                err
            })?;

        web_sys::console::log_1(&format!("📊 Response status: {}", response.status()).into());

        if response.ok() {
            let result = response.json().await.map_err(|e| format!("JSON parse error: {}", e));
            if result.is_ok() {
                web_sys::console::log_1(&"✅ Todo created successfully!".into());
            }
            result
        } else {
            let status = response.status();
            let text = response.text().await.unwrap_or_else(|_| String::from("Unknown error"));
            let err = format!("Create todo failed: {} - {}", status, text);
            web_sys::console::error_1(&err.clone().into());
            Err(err)
        }
    }

    pub async fn get_todos(token: &str) -> Result<Vec<Todo>, String> {
        let url = format!("{}/todos", API_BASE);
        
        let response = Request::get(&url)
            .header("Authorization", &format!("Bearer {}", token))
            .send()
            .await
            .map_err(|e| format!("Network error: {}", e))?;

        if response.ok() {
            response.json().await.map_err(|e| format!("JSON parse error: {}", e))
        } else {
            let status = response.status();
            let text = response.text().await.unwrap_or_else(|_| String::from("Unknown error"));
            Err(format!("Get todos failed: {} - {}", status, text))
        }
    }

    pub async fn update_todo(id: i64, data: UpdateTodo, token: &str) -> Result<Todo, String> {
        web_sys::console::log_1(&format!("🔄 Updating todo {}...", id).into());
        let url = format!("{}/todos/{}", API_BASE, id);
        
        let response = Request::patch(&url)
            .header("Authorization", &format!("Bearer {}", token))
            .json(&data)
            .map_err(|e| {
                let err = format!("JSON serialization error: {}", e);
                web_sys::console::error_1(&err.clone().into());
                err
            })?
            .send()
            .await
            .map_err(|e| {
                let err = format!("Network error: {}", e);
                web_sys::console::error_1(&err.clone().into());
                err
            })?;

        if response.ok() {
            let result = response.json().await.map_err(|e| format!("JSON parse error: {}", e));
            if result.is_ok() {
                web_sys::console::log_1(&"✅ Todo updated successfully!".into());
            }
            result
        } else {
            let status = response.status();
            let text = response.text().await.unwrap_or_else(|_| String::from("Unknown error"));
            let err = format!("Update todo failed: {} - {}", status, text);
            web_sys::console::error_1(&err.clone().into());
            Err(err)
        }
    }

    pub async fn delete_todo(id: i64, token: &str) -> Result<(), String> {
        web_sys::console::log_1(&format!("🔄 Deleting todo {}...", id).into());
        let url = format!("{}/todos/{}", API_BASE, id);
        
        let response = Request::delete(&url)
            .header("Authorization", &format!("Bearer {}", token))
            .send()
            .await
            .map_err(|e| {
                let err = format!("Network error: {}", e);
                web_sys::console::error_1(&err.clone().into());
                err
            })?;

        if response.ok() {
            web_sys::console::log_1(&"✅ Todo deleted successfully!".into());
            Ok(())
        } else {
            let status = response.status();
            let text = response.text().await.unwrap_or_else(|_| String::from("Unknown error"));
            let err = format!("Delete todo failed: {} - {}", status, text);
            web_sys::console::error_1(&err.clone().into());
            Err(err)
        }
    }
}
