use serde::Deserialize;

/// Application configuration loaded from `Config` file (optional) and environment variables.
/// Environment variables use the `APP_` prefix; nested keys use `__` as separator.
/// Examples:
///   APP_HOST=127.0.0.1
///   APP_PORT=8000
///   APP_DATABASE_URL=postgres://user:pass@localhost/db
///   APP_JWT_SECRET=secret
///   APP_LOG_LEVEL=info
///   APP_ALLOWED_ORIGINS=http://localhost:3000,http://example.com
#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    pub app: AppSettings,
    pub database: DatabaseSettings,
    pub jwt: JwtSettings,
    #[serde(default)]
    pub logging: Option<LoggingSettings>,
    #[serde(default)]
    pub cors: Option<CorsSettings>,
}

#[allow(dead_code)]
fn default_log_level() -> String {
    "info".to_string()
}
#[derive(Debug, Clone, Deserialize)]
pub struct AppSettings {
    pub name: String,
    pub env: String,
    pub host: String,
    pub port: u16,
    pub base_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseSettings {
    pub driver: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub user: Option<String>,
    pub password: Option<String>,
    pub name: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JwtSettings {
    pub secret: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingSettings {
    pub level: Option<String>,
    pub file: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CorsSettings {
    #[serde(default)]
    pub allowed_origins: Vec<String>,
}
use config::{ConfigError, Environment, File};

impl Settings {
    /// Load configuration from optional `Config` file and environment variables.
    /// Environment variables override file values.
    pub fn load() -> Result<Self, ConfigError> {
        // Load .env if present (silent on failure)
        // let _ = dotenv::dotenv();

        // Try to locate a `config/default.toml` file by searching the current
        // directory and up to a few parent directories. This allows running the
        // binary from `backend/` while the `config/` folder may live at the
        // workspace root.
        let mut builder = config::Config::builder();
        if let Ok(mut cwd) = std::env::current_dir() {
            for _ in 0..6 {
                let candidate = cwd.join("config").join("default.toml");
                if candidate.exists() {
                    builder = builder.add_source(File::from(candidate));
                    break;
                }
                if !cwd.pop() {
                    break;
                }
            }
        }

        // Environment variables prefixed with `APP__` override file values.
        builder = builder.add_source(Environment::with_prefix("APP").separator("__"));

        let config = builder.build()?;
        config.try_deserialize::<Settings>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_settings() {
        let settings = Settings::load().expect("Failed to load settings");
        assert_eq!(settings.app.host, "127.0.0.1");
        assert_eq!(settings.app.port, 8000);
        // Database URL is optional in the sample config; check jwt and logging
        assert_eq!(settings.jwt.secret, "CHANGE_ME_GENERATE_A_STRONG_SECRET");
        assert_eq!(settings.logging.as_ref().unwrap().level.as_deref().unwrap(), "debug");
        assert_eq!(settings.cors.as_ref().unwrap().allowed_origins.len(), 1);
    }
}