mod config;
mod models;
mod errors;
mod handlers;
mod auth_handlers;
mod user_handler;
mod middleware;

use axum::{
    http::{header, Request, HeaderValue, Method, StatusCode, Uri},
    routing::{get, post, patch, delete},
    Router,
    middleware::Next,
    response::{Response, IntoResponse},
    body::Body,
    middleware as axum_middleware,
};
use tower_http::services::ServeDir;
use std::path::PathBuf;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::signal;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tower_governor::GovernorLayer;
use tower_governor::governor::GovernorConfigBuilder;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use config::Settings;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::prelude::*;

// A struct to hold our application's configuration
#[derive(Clone)]
pub struct AppConfig {
    pub server_url: String,
}
// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    // Add other fields as needed
    pub db_pool: PgPool,
    pub settings: Arc<Settings>, // use arc as settings are read only
    // pub config: AppConfig,
}
impl AppState {
    pub fn new(db_pool: PgPool, settings: Arc<Settings>) -> Self {
        AppState {
            db_pool,
            settings,
        }
    }
}

#[tokio::main]
async fn main() {
    let cors_layer = CorsLayer::new()
        .allow_origin([
            "http://localhost:8080".parse::<HeaderValue>().unwrap(),
            "http://127.0.0.1:8080".parse::<HeaderValue>().unwrap(),
        ])
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::ACCEPT,
        ])
        .allow_credentials(true);
    // let governor_conf = GovernorConfigBuilder::default()
    //     .per_second(5) // Allow 5 requests per second
    //     .burst_size(10) // Allow bursts of up to 10 requests
    //     .finish()
    //     .unwrap();
    // let rate_limiter_layer = GovernorLayer::new(governor_conf);
    // Initialize tracing for logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| "backend=debug,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer().pretty())
        .init();
    
    tracing::info!("Starting the application");
    
    // Load settings first to get database configuration
    let settings = Arc::new(Settings::load().expect("Failed to load configuration"));
    
    // Initialize database connection pool
    tracing::info!("Connecting to database");
    let database_url = std::env::var("APP_DATABASE_URL").unwrap_or_else(|_| {
        // Build URL from config settings if env var not set
        if let Some(ref db_url) = settings.database.url {
            db_url.clone()
        } else {
            let db = &settings.database;
            format!(
                "postgres://{}:{}@{}:{}/{}",
                db.user.as_ref().unwrap_or(&"postgres".to_string()),
                db.password.as_ref().unwrap_or(&"password".to_string()),
                db.host.as_ref().unwrap_or(&"127.0.0.1".to_string()),
                db.port.unwrap_or(5432),
                db.name.as_ref().unwrap_or(&"fsr_db".to_string())
            )
        }
    });
    
    // Try to connect, fall back to lazy connection if it fails
    let db_pool = match PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
    {
        Ok(pool) => {
            tracing::info!("Database connection established");
            
            // Run migrations
            tracing::info!("Running database migrations");
            match sqlx::migrate!("./migrations").run(&pool).await {
                Ok(_) => tracing::info!("Migrations completed successfully"),
                Err(e) => tracing::error!("Migration error: {}", e),
            }
            
            pool
        }
        Err(e) => {
            tracing::warn!("Failed to connect to database: {}. Using lazy connection.", e);
            PgPoolOptions::new()
                .max_connections(5)
                .connect_lazy(&database_url)
                .expect("Failed to create lazy database connection")
        }
    };
    
    // Initialize the application state with pre-loaded settings
    let app_state = Arc::new(AppState::new(db_pool, settings));
    
    // Build our application with routes
    // Public routes (no auth required)
    let public_routes = Router::new()
        .route("/api/test", get(|| async { "Test endpoint works!" }))
        .route("/api/auth/register", post(auth_handlers::register_user))
        .route("/api/auth/login", post(auth_handlers::login_user));
    
    // Protected routes (auth required)
    let protected_routes = Router::new()
        .route("/api/auth/profile", get(user_handler::get_user_profile))
        .route("/api/todos", post(handlers::create_todo))
        .route("/api/todos", get(handlers::list_todos))
        .route("/api/todos/{id}", get(handlers::get_todo))
        .route("/api/todos/{id}", patch(handlers::update_todo))
        .route("/api/todos/{id}", delete(handlers::delete_todo))
        .route_layer(axum_middleware::from_fn_with_state(
            app_state.clone(),
            middleware::auth_middleware
        ));
    
    // Serve static files (frontend) from the static directory
    let serve_dir = ServeDir::new("static");
    
    let app = public_routes
        .merge(protected_routes)
        .with_state(app_state)
        .layer(cors_layer) // Enable CORS for frontend
        .layer(TraceLayer::new_for_http()) // Add middleware for all routes
        .fallback(spa_fallback); // SPA fallback for client-side routes
    // Define the address to run our server on
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));

    tracing::info!("Listening on {}", addr);
    // Start the server
    let listener = TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
        tracing::info!("Server has shut down gracefully");
}

// ...(Additional handler functions would go here)...
// SPA fallback handler - serves static files or index.html for client-side routes
async fn spa_fallback(uri: Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches('/');
    
    // Try to serve the requested file from static directory
    let file_path = PathBuf::from("static").join(path);
    
    if file_path.exists() && file_path.is_file() {
        // File exists, serve it
        match tokio::fs::read(&file_path).await {
            Ok(contents) => {
                let mime_type = mime_guess::from_path(&file_path)
                    .first_or_octet_stream()
                    .to_string();
                return Response::builder()
                    .status(StatusCode::OK)
                    .header("Content-Type", mime_type)
                    .body(Body::from(contents))
                    .unwrap();
            }
            Err(_) => {}
        }
    }
    
    // File doesn't exist or error reading, serve index.html for SPA routing
    match tokio::fs::read("static/index.html").await {
        Ok(contents) => Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", "text/html")
            .body(Body::from(contents))
            .unwrap(),
        Err(_) => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Body::from("404 Not Found"))
            .unwrap(),
    }
}

// Basic handler that responds with a static string
async fn handler_root() -> String {
    // Simulate some processing time
    tokio::time::sleep(Duration::from_secs(5)).await;
    // Access the application state
    println!("A request was made to the root endpoint");
    // Return a simple greeting without referencing a non-existent `config` field
    "Hello, World!".to_string()
}

async fn add_custom_header(
    mut request: Request<Body>,
    next: Next,
) -> Response {
    // Add a custom header to the request
    request.headers_mut().insert(
        "X-Custom-Header",
        HeaderValue::from_static("my-app-v1.0"),
    );
    // Call the next middleware/handler in the chain
    let response = next.run(request).await;
    // Optionally, you can modify the response here if needed
    response
}
async fn shutdown_signal() {
    // Wait for the CTRL+C signal
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install CTRL+C signal handler");
    };
    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("Received CTRL+C, starting graceful shutdown");
        },
        _ = terminate => {
            tracing::info!("Received SIGTERM, starting graceful shutdown");
        },
    }
    println!("Starting graceful shutdown...");
}
// Duplicate main removed; the earlier #[tokio::main] async fn main() is used.

#[cfg(test)]

mod tests {
    use super::*;
    use super::models::Todo;
    use axum::{
        body::Body,
        http::{self, Request, StatusCode},
    };
    use tower::ServiceExt; // for `oneshot` method
    use serde_json::json;
    use axum::body::to_bytes;

    fn app_routes() -> Router {
            let database_url = std::env::var("APP_DATABASE_URL")
                .unwrap_or_else(|_| "postgres://user:password@localhost/dbname".to_string());
            let db_pool = PgPoolOptions::new()
                .max_connections(5)
                .connect_lazy(&database_url)
                .expect("Failed to create database pool");
            let settings = Arc::new(Settings::load().expect("Failed to load settings"));
            let state = Arc::new(AppState::new(db_pool, settings));
            Router::new()
                .route("/", get(handler_root))
                // Additional routes can be added here
                // .route("/tasks", post(create_task)) // POST /tasks
                // .route("/tasks", get(list_tasks))   // GET /tasks
                // .route("/tasks/:id", get(get_task)) // GET /tasks/:id
                // .route("/tasks/:id", patch(update_task)) // PATCH /tasks/:id
                // .route("/tasks/:id", delete(delete_task)) // DELETE /tasks/:id
                .with_state(state)
        }
    #[tokio::test]

    async fn test_handler_root() {
        let app = app_routes();
        let response = app
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body_bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body_str = String::from_utf8(body_bytes.to_vec()).unwrap();
        assert_eq!(body_str, "Hello, World!");
    }
    #[tokio::test]
    async fn test_create_todo() {
        let app = app_routes();
        let new_todo = json!({
            "title": "Test Todo",
            "description": "This is a test todo"
        });
        let request = Request::builder()
            .method(http::Method::POST)
            .uri("/todos")
            .header("Content-Type", "application/json")
            .body(Body::from(new_todo.to_string()))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        let body_bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let created_todo: Todo = serde_json::from_slice(&body_bytes).unwrap();
        assert_eq!(created_todo.title, "Test Todo");
        assert_eq!(created_todo.description.unwrap(), "This is a test todo");
        assert!(!created_todo.completed);
    }
}
// Handler for API v1
async fn api_v1_handler() -> &'static str {
    "This is API version 1 response"
}
// Handler for API v2
async fn api_v2_handler() -> &'static str {
    "This is API version 2 response"
}
fn create_api_v1_router() -> Router<Arc<AppState>> {
    Router::new().route("/resource", get(api_v1_handler))
}
fn create_api_v2_router() -> Router<Arc<AppState>> {
    Router::new().route("/resource", get(api_v2_handler))
}