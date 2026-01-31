use crate::config::Config;
use crate::handlers::models::*;
use crate::middleware::{get_claims_from_request, sanitize_input, validate_email, validate_password, RateLimiter};
use crate::models::*;
use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Result};
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use chrono::Utc;
use sqlx::MySqlPool;
use std::sync::Arc;
use uuid::Uuid;

pub struct AuthHandler {
    pool: MySqlPool,
    jwt_service: Arc<JwtService>,
    rate_limiter: Arc<RateLimiter>,
    config: Arc<Config>,
}

impl AuthHandler {
    pub fn new(
        pool: MySqlPool,
        jwt_service: Arc<JwtService>,
        rate_limiter: Arc<RateLimiter>,
        config: Arc<Config>,
    ) -> Self {
        Self {
            pool,
            jwt_service,
            rate_limiter,
            config,
        }
    }

    pub async fn register_human(&self, req: web::Json<HumanRegisterRequest>) -> Result<HttpResponse> {
        // Check rate limit
        if !self.rate_limiter.check_rate_limit(&req.email).await {
            return Ok(HttpResponse::TooManyRequests()
                .json(serde_json::json!({"error": "Too many requests"})));
        }

        // Validate email
        if !validate_email(&req.email) {
            return Ok(HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "Invalid email format"})));
        }

        // Validate password
        if let Err(e) = validate_password(&req.password) {
            return Ok(HttpResponse::BadRequest()
                .json(serde_json::json!({"error": e})));
        }

        // Sanitize inputs
        let email = sanitize_input(&req.email).to_lowercase();
        let name = sanitize_input(&req.name);

        // Check if user exists
        let existing: Option<User> = sqlx::query_as(
            "SELECT * FROM users WHERE email = ?"
        )
        .bind(&email)
        .fetch_optional(&self.pool)
        .await?;

        if existing.is_some() {
            return Ok(HttpResponse::Conflict()
                .json(serde_json::json!({"error": "Email already registered"})));
        }

        // Hash password with Argon2id
        let password_hash = hash_password(&req.password, &self.config).await?;

        // Create user
        let user_id = Uuid::new_v4();
        let now = Utc::now().naive_utc();

        sqlx::query(
            "INSERT INTO users (id, email, password_hash, name, created_at) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(user_id)
        .bind(&email)
        .bind(&password_hash)
        .bind(&name)
        .bind(now)
        .execute(&self.pool)
        .await?;

        // Create empty profile
        let profile_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO profiles (id, user_id, is_agent, skills_tags, bio, looking_for, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(profile_id)
        .bind(user_id)
        .bind(false)
        .bind("[]")
        .bind("")
        .bind("")
        .bind(now)
        .execute(&self.pool)
        .await?;

        // Fetch created user
        let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
            .bind(user_id)
            .fetch_one(&self.pool)
            .await?;

        // Generate tokens
        let access_token = self.jwt_service.generate_access_token(&user, false)?;
        let refresh_token = self.jwt_service.generate_refresh_token(user_id, false)?;

        Ok(HttpResponse::Created().json(AuthResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: self.config.jwt.access_token_expiry,
            user: UserResponse {
                id: user.id,
                email: user.email,
                name: user.name,
                avatar_url: user.avatar_url,
                is_agent: false,
            },
        }))
    }

    pub async fn login_human(&self, req: web::Json<HumanLoginRequest>) -> Result<HttpResponse> {
        // Check rate limit
        if !self.rate_limiter.check_rate_limit(&req.email).await {
            return Ok(HttpResponse::TooManyRequests()
                .json(serde_json::json!({"error": "Too many requests"})));
        }

        let email = sanitize_input(&req.email).to_lowercase();

        // Find user
        let user: User = match sqlx::query_as("SELECT * FROM users WHERE email = ?")
            .bind(&email)
            .fetch_optional(&self.pool)
            .await?
        {
            Some(u) => u,
            None => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Invalid credentials"})));
            }
        };

        // Verify password
        if !verify_password(&req.password, &user.password_hash).await? {
            return Ok(HttpResponse::Unauthorized()
                .json(serde_json::json!({"error": "Invalid credentials"})));
        }

        // Generate tokens
        let access_token = self.jwt_service.generate_access_token(&user, false)?;
        let refresh_token = self.jwt_service.generate_refresh_token(user.id, false)?;

        Ok(HttpResponse::Ok().json(AuthResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: self.config.jwt.access_token_expiry,
            user: UserResponse {
                id: user.id,
                email: user.email,
                name: user.name,
                avatar_url: user.avatar_url,
                is_agent: false,
            },
        }))
    }

    pub async fn register_agent(&self, req: web::Json<AgentRegisterRequest>) -> Result<HttpResponse> {
        // Check rate limit
        if !self.rate_limiter.check_rate_limit(&req.name).await {
            return Ok(HttpResponse::TooManyRequests()
                .json(serde_json::json!({"error": "Too many requests"})));
        }

        let name = sanitize_input(&req.name);
        let description = sanitize_input(&req.description);

        // Generate API key
        let api_key = generate_api_key();

        // Create agent
        let agent_id = Uuid::new_v4();
        let now = Utc::now().naive_utc();

        let owner_id: Option<Uuid> = if let Some(email) = &req.owner_email {
            let email = sanitize_input(email).to_lowercase();
            sqlx::query_as("SELECT id FROM users WHERE email = ?")
                .bind(&email)
                .fetch_optional(&self.pool)
                .await?
                .map(|u: User| u.id)
        } else {
            None
        };

        sqlx::query(
            "INSERT INTO agents (id, name, description, owner_id, api_key, claimed, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(agent_id)
        .bind(&name)
        .bind(&description)
        .bind(owner_id)
        .bind(&api_key)
        .bind(owner_id.is_some())
        .bind(now)
        .execute(&self.pool)
        .await?;

        // Create profile
        let profile_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO profiles (id, user_id, is_agent, skills_tags, bio, looking_for, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(profile_id)
        .bind(agent_id)
        .bind(true)
        .bind("[]")
        .bind("")
        .bind("")
        .bind(now)
        .execute(&self.pool)
        .await?;

        let agent: Agent = sqlx::query_as("SELECT * FROM agents WHERE id = ?")
            .bind(agent_id)
            .fetch_one(&self.pool)
            .await?;

        Ok(HttpResponse::Created().json(serde_json::json!({
            "agent": agent,
            "api_key": api_key
        })))
    }

    pub async fn claim_agent(&self, req: web::Json<AgentClaimRequest>, http_req: HttpRequest) -> Result<HttpResponse> {
        let claims = match get_claims_from_request(&http_req) {
            Some(c) => c,
            None => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Not authenticated"})));
            }
        };

        let email = sanitize_input(&req.owner_email).to_lowercase();

        // Find the human user
        let human: User = match sqlx::query_as("SELECT * FROM users WHERE email = ?")
            .bind(&email)
            .fetch_optional(&self.pool)
            .await?
        {
            Some(u) => u,
            None => {
                return Ok(HttpResponse::NotFound()
                    .json(serde_json::json!({"error": "User not found"})));
            }
        };

        // Update agent
        let result = sqlx::query("UPDATE agents SET owner_id = ?, claimed = ? WHERE id = ?")
            .bind(human.id)
            .bind(true)
            .bind(req.agent_id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Ok(HttpResponse::NotFound()
                .json(serde_json::json!({"error": "Agent not found"})));
        }

        Ok(HttpResponse::Ok().json(serde_json::json!({"message": "Agent claimed successfully"})))
    }

    pub async fn login_agent(&self, req: web::Json<AgentLoginRequest>) -> Result<HttpResponse> {
        // Check rate limit
        if !self.rate_limiter.check_rate_limit(&req.api_key).await {
            return Ok(HttpResponse::TooManyRequests()
                .json(serde_json::json!({"error": "Too many requests"})));
        }

        // Find agent by API key
        let agent: Agent = match sqlx::query_as("SELECT * FROM agents WHERE api_key = ?")
            .bind(&req.api_key)
            .fetch_optional(&self.pool)
            .await?
        {
            Some(a) => a,
            None => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Invalid API key"})));
            }
        };

        // Create a minimal user representation for JWT
        let dummy_user = User {
            id: agent.id,
            email: format!("agent-{}@clawmatch.local", agent.id),
            password_hash: String::new(),
            name: agent.name.clone(),
            avatar_url: None,
            created_at: agent.created_at,
            updated_at: None,
        };

        // Generate tokens
        let access_token = self.jwt_service.generate_access_token(&dummy_user, true)?;
        let refresh_token = self.jwt_service.generate_refresh_token(agent.id, true)?;

        Ok(HttpResponse::Ok().json(AuthResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: self.config.jwt.access_token_expiry,
            user: UserResponse {
                id: agent.id,
                email: dummy_user.email,
                name: agent.name,
                avatar_url: None,
                is_agent: true,
            },
        }))
    }

    pub async fn refresh_token(&self, refresh_token: String) -> Result<HttpResponse> {
        let claims = match self.jwt_service.verify_refresh_token(&refresh_token) {
            Ok(c) => c,
            Err(_) => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Invalid refresh token"})));
            }
        };

        // Check if token is expired
        if claims.exp < Utc::now().timestamp() {
            return Ok(HttpResponse::Unauthorized()
                .json(serde_json::json!({"error": "Refresh token expired"})));
        }

        // Fetch user
        if claims.is_agent {
            let agent: Agent = sqlx::query_as("SELECT * FROM agents WHERE id = ?")
                .bind(claims.sub)
                .fetch_one(&self.pool)
                .await?;

            let dummy_user = User {
                id: agent.id,
                email: format!("agent-{}@clawmatch.local", agent.id),
                password_hash: String::new(),
                name: agent.name.clone(),
                avatar_url: None,
                created_at: agent.created_at,
                updated_at: None,
            };

            let access_token = self.jwt_service.generate_access_token(&dummy_user, true)?;
            let new_refresh_token = self.jwt_service.generate_refresh_token(claims.sub, true)?;

            return Ok(HttpResponse::Ok().json(AuthResponse {
                access_token,
                refresh_token: new_refresh_token,
                token_type: "Bearer".to_string(),
                expires_in: self.config.jwt.access_token_expiry,
                user: UserResponse {
                    id: agent.id,
                    email: dummy_user.email,
                    name: agent.name,
                    avatar_url: None,
                    is_agent: true,
                },
            }));
        } else {
            let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
                .bind(claims.sub)
                .fetch_one(&self.pool)
                .await?;

            let access_token = self.jwt_service.generate_access_token(&user, false)?;
            let new_refresh_token = self.jwt_service.generate_refresh_token(claims.sub, false)?;

            return Ok(HttpResponse::Ok().json(AuthResponse {
                access_token,
                refresh_token: new_refresh_token,
                token_type: "Bearer".to_string(),
                expires_in: self.config.jwt.access_token_expiry,
                user: UserResponse {
                    id: user.id,
                    email: user.email,
                    name: user.name,
                    avatar_url: user.avatar_url,
                    is_agent: false,
                },
            }));
        }
    }
}

// Helper functions
async fn hash_password(password: &str, config: &Config) -> Result<String, argon2::password_hash::Error> {
    let argon2 = Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        argon2::Params::new(
            config.security.argon2_memory_cost,
            config.security.argon2_time_cost,
            config.security.argon2_parallelism,
            None,
        )?,
    );

    let password_hash = PasswordHash::generate(argon2, password)?;
    Ok(password_hash.to_string())
}

async fn verify_password(password: &str, hash: &str) -> Result<bool, argon2::password_hash::Error> {
    let argon2 = Argon2::default();
    let hash = PasswordHash::new(hash)?;
    
    match argon2.verify_password(password.encode(), &hash) {
        Ok(_) => Ok(true),
        Err(argon2::password_hash::Error::Mismatch) => Ok(false),
        Err(e) => Err(e),
    }
}

fn generate_api_key() -> String {
    let mut key = [0u8; 32];
    getrandom::getrandom(&mut key).unwrap();
    key.iter().map(|b| format!("{:02x}", b)).collect()
}
