use crate::config::Config;
use crate::models::User;
use actix_web::body::MessageBody;
use actix_web::dev::{Service, ServiceRequest, ServiceResponse, Transform};
use actix_web::{web, Error, HttpMessage, HttpResponse};
use chrono::Utc;
use futures::future::LocalBoxFuture;
use hmac::{Hmac, Mac};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::future::ready;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use uuid::Uuid;

// HMAC key for token signing
type HmacKey = Hmac<Sha256>;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub email: String,
    pub is_agent: bool,
    pub exp: i64,
    pub iat: i64,
    pub jti: Uuid, // JWT ID for refresh token tracking
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RefreshClaims {
    pub sub: Uuid,
    pub is_agent: bool,
    pub exp: i64,
    pub iat: i64,
}

#[derive(Clone)]
pub struct JwtService {
    access_secret: Arc<EncodingKey>,
    refresh_secret: Arc<EncodingKey>,
    decoding_secret: Arc<DecodingKey>,
    config: Arc<Config>,
}

impl JwtService {
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            access_secret: Arc::new(EncodingKey::from_secret(config.jwt.secret.as_bytes())),
            refresh_secret: Arc::new(EncodingKey::from_secret(
                format!("{}_refresh", config.jwt.secret).as_bytes(),
            )),
            decoding_secret: Arc::new(DecodingKey::from_secret(config.jwt.secret.as_bytes())),
            config,
        }
    }

    pub fn generate_access_token(&self, user: &User, is_agent: bool) -> Result<String, jsonwebtoken::errors::Error> {
        let now = Utc::now().timestamp();
        let claims = Claims {
            sub: user.id,
            email: user.email.clone(),
            is_agent,
            exp: now + self.config.jwt.access_token_expiry,
            iat: now,
            jti: Uuid::new_v4(),
        };

        encode(&Header::default(), &claims, self.access_secret.as_ref())
    }

    pub fn generate_refresh_token(&self, user_id: Uuid, is_agent: bool) -> Result<String, jsonwebtoken::errors::Error> {
        let now = Utc::now().timestamp();
        let claims = RefreshClaims {
            sub: user_id,
            is_agent,
            exp: now + self.config.jwt.refresh_token_expiry,
            iat: now,
        };

        encode(&Header::default(), &claims, self.refresh_secret.as_ref())
    }

    pub fn verify_access_token(&self, token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
        let validation = Validation::default();
        decode::<Claims>(token, self.decoding_secret.as_ref(), &validation).map(|d| d.claims)
    }

    pub fn verify_refresh_token(&self, token: &str) -> Result<RefreshClaims, jsonwebtoken::errors::Error> {
        let validation = Validation::default();
        decode::<RefreshClaims>(token, self.decoding_secret.as_ref(), &validation).map(|d| d.claims)
    }
}

pub struct JwtMiddleware {
    jwt_service: Arc<JwtService>,
}

impl JwtMiddleware {
    pub fn new(jwt_service: Arc<JwtService>) -> Self {
        Self { jwt_service }
    }
}

impl<S, B> Transform<S, ServiceRequest> for JwtMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: MessageBody + 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = JwtMiddlewareService<S>;
    type InitError = ();
    type Future = LocalBoxFuture<'static, Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        Box::pin(ready(Ok(JwtMiddlewareService {
            service,
            jwt_service: self.jwt_service.clone(),
        })))
    }
}

pub struct JwtMiddlewareService<S> {
    service: S,
    jwt_service: Arc<JwtService>,
}

impl<S, B> Service<ServiceRequest> for JwtMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: MessageBody + 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn call(&self, req: ServiceRequest) -> Self::Future {
        // Skip auth for certain paths
        let path = req.path();
        if path.starts_with("/auth/") || path.starts_with("/health") {
            return self.service.call(req);
        }

        let auth_header = req.headers().get("Authorization");
        
        if let Some(header) = auth_header {
            if let Ok(token) = header.to_str() {
                if token.starts_with("Bearer ") {
                    let token = &token[7..];
                    
                    if let Ok(claims) = self.jwt_service.verify_access_token(token) {
                        // Check if token is expired
                        if claims.exp > Utc::now().timestamp() {
                            // Store claims in request extensions
                            req.extensions_mut().insert(Arc::new(claims));
                            return self.service.call(req);
                        }
                    }
                }
            }
        }

        Box::pin(async {
            Ok(req.into_response(
                HttpResponse::Unauthorized()
                    .json(serde_json::json!({
                        "error": "Unauthorized",
                        "message": "Invalid or expired token"
                    }))
                    .into_body(),
            ))
        })
    }
}

pub fn get_claims_from_request(req: &ServiceRequest) -> Option<Arc<Claims>> {
    req.extensions().get::<Arc<Claims>>().cloned()
}

// Input sanitization utilities
pub fn sanitize_input(input: &str) -> String {
    let re = Regex::new(r"[<>\"'&]").unwrap();
    re.replace_all(input, "").to_string()
}

pub fn validate_email(email: &str) -> bool {
    let email_regex = Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap();
    email_regex.is_match(email)
}

pub fn validate_password(password: &str) -> Result<(), String> {
    if password.len() < 8 {
        return Err("Password must be at least 8 characters".to_string());
    }
    if !password.chars().any(|c| c.is_uppercase()) {
        return Err("Password must contain at least one uppercase letter".to_string());
    }
    if !password.chars().any(|c| c.is_lowercase()) {
        return Err("Password must contain at least one lowercase letter".to_string());
    }
    if !password.chars().any(|c| c.is_digit(10)) {
        return Err("Password must contain at least one digit".to_string());
    }
    Ok(())
}

// Rate limiter using sliding window algorithm
#[derive(Clone)]
pub struct RateLimiter {
    requests: Arc<RwLock<Vec<(Instant, String)>>>,
    config: Arc<Config>,
}

impl RateLimiter {
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            requests: Arc::new(RwLock::new(Vec::new())),
            config,
        }
    }

    pub async fn check_rate_limit(&self, identifier: &str) -> bool {
        let now = Instant::now();
        let window = Duration::from_secs(self.config.security.rate_limit_window);
        
        let mut requests = self.requests.write().await;
        
        // Remove old entries outside the window
        requests.retain(|(time, _)| now.duration_since(*time) < window);
        
        // Count requests for this identifier
        let count = requests.iter()
            .filter(|(_, id)| id == &identifier)
            .count() as u32;
        
        if count >= self.config.security.rate_limit_requests {
            return false;
        }
        
        requests.push((now, identifier.to_string()));
        true
    }
}

// CSRF protection
pub struct CsrfToken {
    token: String,
}

impl CsrfToken {
    pub fn generate() -> Self {
        let token = Uuid::new_v4().to_string();
        Self { token }
    }

    pub fn verify(&self, token: &str) -> bool {
        self.token == token
    }

    pub fn as_str(&self) -> &str {
        &self.token
    }
}
