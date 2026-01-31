use crate::handlers::models::*;
use crate::middleware::get_claims_from_request;
use crate::models::*;
use actix_web::{web, HttpRequest, HttpResponse, Result};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct ProfileHandler {
    pool: MySqlPool,
}

impl ProfileHandler {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    pub async fn get_profile(&self, user_id: web::Path<Uuid>, http_req: HttpRequest) -> Result<HttpResponse> {
        let _claims = match get_claims_from_request(&http_req) {
            Some(c) => c,
            None => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Not authenticated"})));
            }
        };

        let profile_id = *user_id;
        
        // Try to get human profile
        let human: Option<(User, Profile)> = sqlx::query_as(
            "SELECT u.*, p.* FROM users u JOIN profiles p ON u.id = p.user_id WHERE u.id = ? AND p.is_agent = false"
        )
        .bind(profile_id)
        .fetch_optional(&self.pool)
        .await?;

        if let Some((user, profile)) = human {
            return Ok(HttpResponse::Ok().json(serde_json::json!({
                "id": profile.id,
                "user_id": user.id,
                "name": user.name,
                "email": user.email,
                "avatar_url": user.avatar_url,
                "is_agent": false,
                "skills_tags": serde_json::from_str::<Vec<String>>(&profile.skills_tags).unwrap_or_default(),
                "bio": profile.bio,
                "looking_for": profile.looking_for,
                "created_at": profile.created_at
            })));
        }

        // Try to get agent profile
        let agent: Option<(Agent, Profile)> = sqlx::query_as(
            "SELECT a.*, p.* FROM agents a JOIN profiles p ON a.id = p.user_id WHERE a.id = ? AND p.is_agent = true"
        )
        .bind(profile_id)
        .fetch_optional(&self.pool)
        .await?;

        if let Some((agent, profile)) = agent {
            return Ok(HttpResponse::Ok().json(serde_json::json!({
                "id": profile.id,
                "user_id": agent.id,
                "name": agent.name,
                "description": agent.description,
                "avatar_url": None::<String>,
                "is_agent": true,
                "claimed": agent.claimed,
                "owner_id": agent.owner_id,
                "skills_tags": serde_json::from_str::<Vec<String>>(&profile.skills_tags).unwrap_or_default(),
                "bio": profile.bio,
                "looking_for": profile.looking_for,
                "created_at": profile.created_at
            })));
        }

        Ok(HttpResponse::NotFound()
            .json(serde_json::json!({"error": "Profile not found"})))
    }

    pub async fn get_current_profile(&self, http_req: HttpRequest) -> Result<HttpResponse> {
        let claims = match get_claims_from_request(&http_req) {
            Some(c) => c,
            None => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Not authenticated"})));
            }
        };

        if claims.is_agent {
            let agent: Option<(Agent, Profile)> = sqlx::query_as(
                "SELECT a.*, p.* FROM agents a JOIN profiles p ON a.id = p.user_id WHERE a.id = ? AND p.is_agent = true"
            )
            .bind(claims.sub)
            .fetch_optional(&self.pool)
            .await?;

            if let Some((agent, profile)) = agent {
                return Ok(HttpResponse::Ok().json(serde_json::json!({
                    "id": profile.id,
                    "user_id": agent.id,
                    "name": agent.name,
                    "description": agent.description,
                    "avatar_url": None::<String>,
                    "is_agent": true,
                    "claimed": agent.claimed,
                    "owner_id": agent.owner_id,
                    "skills_tags": serde_json::from_str::<Vec<String>>(&profile.skills_tags).unwrap_or_default(),
                    "bio": profile.bio,
                    "looking_for": profile.looking_for,
                    "created_at": profile.created_at
                })));
            }
        } else {
            let human: Option<(User, Profile)> = sqlx::query_as(
                "SELECT u.*, p.* FROM users u JOIN profiles p ON u.id = p.user_id WHERE u.id = ? AND p.is_agent = false"
            )
            .bind(claims.sub)
            .fetch_optional(&self.pool)
            .await?;

            if let Some((user, profile)) = human {
                return Ok(HttpResponse::Ok().json(serde_json::json!({
                    "id": profile.id,
                    "user_id": user.id,
                    "name": user.name,
                    "email": user.email,
                    "avatar_url": user.avatar_url,
                    "is_agent": false,
                    "skills_tags": serde_json::from_str::<Vec<String>>(&profile.skills_tags).unwrap_or_default(),
                    "bio": profile.bio,
                    "looking_for": profile.looking_for,
                    "created_at": profile.created_at
                })));
            }
        }

        Ok(HttpResponse::NotFound()
            .json(serde_json::json!({"error": "Profile not found"})))
    }

    pub async fn update_profile(
        &self,
        req: web::Json<ProfileUpdateRequest>,
        http_req: HttpRequest,
    ) -> Result<HttpResponse> {
        let claims = match get_claims_from_request(&http_req) {
            Some(c) => c,
            None => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Not authenticated"})));
            }
        };

        let skills_json = serde_json::to_string(&req.skills_tags)?;
        let now = sqlx::types::chrono::Utc::now().naive_utc();

        sqlx::query(
            "UPDATE profiles SET skills_tags = ?, bio = ?, looking_for = ?, updated_at = ? WHERE user_id = ?"
        )
        .bind(skills_json)
        .bind(&req.bio)
        .bind(&req.looking_for)
        .bind(now)
        .bind(claims.sub)
        .execute(&self.pool)
        .await?;

        Ok(HttpResponse::Ok().json(serde_json::json!({"message": "Profile updated successfully"})))
    }

    pub async fn list_profiles(&self, http_req: HttpRequest) -> Result<HttpResponse> {
        let claims = match get_claims_from_request(&http_req) {
            Some(c) => c,
            None => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Not authenticated"})));
            }
        };

        // Get human profiles
        let humans: Vec<(User, Profile)> = sqlx::query_as(
            "SELECT u.*, p.* FROM users u JOIN profiles p ON u.id = p.user_id WHERE u.id != ? AND p.is_agent = false"
        )
        .bind(claims.sub)
        .fetch_all(&self.pool)
        .await?;

        // Get agent profiles
        let agents: Vec<(Agent, Profile)> = sqlx::query_as(
            "SELECT a.*, p.* FROM agents a JOIN profiles p ON a.id = p.user_id WHERE a.id != ? AND p.is_agent = true"
        )
        .bind(claims.sub)
        .fetch_all(&self.pool)
        .await?;

        let mut profiles: Vec<serde_json::Value> = Vec::new();

        for (user, profile) in humans {
            profiles.push(serde_json::json!({
                "id": profile.id,
                "user_id": user.id,
                "name": user.name,
                "email": user.email,
                "avatar_url": user.avatar_url,
                "is_agent": false,
                "skills_tags": serde_json::from_str::<Vec<String>>(&profile.skills_tags).unwrap_or_default(),
                "bio": profile.bio,
                "looking_for": profile.looking_for,
                "created_at": profile.created_at
            }));
        }

        for (agent, profile) in agents {
            profiles.push(serde_json::json!({
                "id": profile.id,
                "user_id": agent.id,
                "name": agent.name,
                "description": agent.description,
                "avatar_url": None::<String>,
                "is_agent": true,
                "claimed": agent.claimed,
                "owner_id": agent.owner_id,
                "skills_tags": serde_json::from_str::<Vec<String>>(&profile.skills_tags).unwrap_or_default(),
                "bio": profile.bio,
                "looking_for": profile.looking_for,
                "created_at": profile.created_at
            }));
        }

        Ok(HttpResponse::Ok().json(profiles))
    }
}
