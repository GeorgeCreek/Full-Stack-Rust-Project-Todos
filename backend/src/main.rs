mod config;
mod models;
mod errors;
mod handlers;
mod auth_handlers;
mod user_handler;
mod middleware;

use axum::{
    http::{header, HeaderValue, Method, StatusCode, Uri},
    routing::{get, post, patch, delete},
    Router,
    response::{Response, IntoResponse},
    body::Body,
    middleware as axum_middleware,
    extract::State,
    Json,
};
use std::path::PathBuf;

use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::signal;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use config::Settings;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::prelude::*;
use serde_json::json;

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
        .route("/health", get(health_check))
        .route("/health/ready", get(health_ready))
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

// Health check endpoint - basic liveness probe
async fn health_check() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "service": "rust-todo-api",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

// Health ready endpoint - includes database connectivity check
async fn health_ready(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    // Check database connectivity
    let db_status = match sqlx::query("SELECT 1")
        .fetch_one(&state.db_pool)
        .await
    {
        Ok(_) => "connected",
        Err(_) => "disconnected",
    };

    let is_healthy = db_status == "connected";
    let status_code = if is_healthy {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    (
        status_code,
        Json(json!({
            "status": if is_healthy { "ready" } else { "not_ready" },
            "service": "rust-todo-api",
            "version": env!("CARGO_PKG_VERSION"),
            "database": {
                "status": db_status
            }
        }))
    )
}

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