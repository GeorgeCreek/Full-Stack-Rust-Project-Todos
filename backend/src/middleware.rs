use axum::{
    extract::{Request, State},
    http::{StatusCode},
    middleware::Next,
    response::Response,
    body::Body,
};
use jsonwebtoken::{decode, Validation, DecodingKey};
use std::sync::Arc;
use crate::{AppState, models::{Claims, UserRole}};
use futures::future::BoxFuture;
 
pub async fn auth_middleware(
    State(state): State<Arc<AppState>>,
    req: Request<Body>,
    next: Next,
) -> Result<Response, (StatusCode, String)> {
    // Extract the Authorization header
    let auth_header = match req.headers()
        .get(axum::http::header::AUTHORIZATION) {
        Some(header_value) => header_value.to_str().map_err(|_| {
            (
                StatusCode::BAD_REQUEST,
                "Invalid Authorization header".to_string(),
            )
        })?,
        None => {
            return Err((
                StatusCode::UNAUTHORIZED,
                "Missing Authorization header".to_string(),
            ))
        }
    };

    // Check if the header starts with "Bearer "
    if !auth_header.starts_with("Bearer ") {
        return Err((
            StatusCode::BAD_REQUEST,
            "Invalid Authorization scheme".to_string(),
        ));
    }

    let token = &auth_header[7..]; // Extract the token part

    // Verify the token
    let decoding_key = DecodingKey::from_secret(state.settings.jwt.secret.as_bytes());
    let validation = Validation::default();

    let token_data = decode::<Claims>(token, &decoding_key, &validation)
        .map_err(|err| {
            (
                StatusCode::UNAUTHORIZED,
                format!("Invalid token: {}", err),
            )
        })?;
    let claims = token_data.claims;
    // Attach the claims to the request extensions for later use
    let mut req = req;
    req.extensions_mut().insert(claims);
    // Proceed to the next middleware or handler
    Ok(next.run(req).await)
    
}

#[allow(dead_code)]
pub fn require_role(
    role: UserRole,
) -> impl Fn(State<Arc<AppState>>, Request<Body>, Next) -> BoxFuture<'static, Result<Response, (StatusCode, String)>> + Clone + Send + 'static {
    move |State(_state): State<Arc<AppState>>, req: Request<Body>, next: Next| {
        let claims = match req.extensions().get::<Claims>() {
            Some(claims) => claims,
            None => {
                return Box::pin(async {
                    Err((StatusCode::UNAUTHORIZED, "Missing claims".to_string()))
                });
            }
        };

        if claims.role != role {
            return Box::pin(async {
                Err((StatusCode::FORBIDDEN, "Insufficient permissions".to_string()))
            });
        }

        Box::pin(async move {
            Ok(next.run(req).await)
        })
    }
}