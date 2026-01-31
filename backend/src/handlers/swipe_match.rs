use crate::handlers::models::*;
use crate::middleware::get_claims_from_request;
use crate::models::*;
use actix_web::{web, HttpRequest, HttpResponse, Result};
use sqlx::MySqlPool;
use uuid::Uuid;

pub struct SwipeMatchHandler {
    pool: MySqlPool,
}

impl SwipeMatchHandler {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    pub async fn create_swipe(
        &self,
        req: web::Json<SwipeRequest>,
        http_req: HttpRequest,
    ) -> Result<HttpResponse> {
        let claims = match get_claims_from_request(&http_req) {
            Some(c) => c,
            None => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Not authenticated"})));
            }
        };

        // Validate direction
        if req.direction != "left" && req.direction != "right" {
            return Ok(HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "Direction must be 'left' or 'right'"})));
        }

        // Can't swipe on yourself
        if claims.sub == req.target_user_id {
            return Ok(HttpResponse::BadRequest()
                .json(serde_json::json!({"error": "Cannot swipe on yourself"})));
        }

        // Check if already swiped
        let existing: Option<Swipe> = sqlx::query_as(
            "SELECT * FROM swipes WHERE user_id = ? AND target_user_id = ?"
        )
        .bind(claims.sub)
        .bind(req.target_user_id)
        .fetch_optional(&self.pool)
        .await?;

        if existing.is_some() {
            return Ok(HttpResponse::Conflict()
                .json(serde_json::json!({"error": "Already swiped on this user"})));
        }

        let swipe_id = Uuid::new_v4();
        let now = sqlx::types::chrono::Utc::now().naive_utc();

        // Create swipe
        sqlx::query(
            "INSERT INTO swipes (id, user_id, target_user_id, direction, created_at) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(swipe_id)
        .bind(claims.sub)
        .bind(req.target_user_id)
        .bind(&req.direction)
        .bind(now)
        .execute(&self.pool)
        .await?;

        // If swiped right, check for mutual match
        let mut response = serde_json::json!({
            "message": "Swipe recorded",
            "swipe_id": swipe_id,
            "direction": req.direction
        });

        if req.direction == "right" {
            // Check if target also swiped right on current user
            let mutual_swipe: Option<Swipe> = sqlx::query_as(
                "SELECT * FROM swipes WHERE user_id = ? AND target_user_id = ? AND direction = 'right'"
            )
            .bind(req.target_user_id)
            .bind(claims.sub)
            .fetch_optional(&self.pool)
            .await?;

            if let Some(_) = mutual_swipe {
                // Create match
                let match_id = Uuid::new_v4();
                sqlx::query(
                    "INSERT INTO matches (id, user1_id, user2_id, status, created_at) VALUES (?, ?, ?, 'accepted', ?)"
                )
                .bind(match_id)
                .bind(claims.sub)
                .bind(req.target_user_id)
                .bind(now)
                .execute(&self.pool)
                .await?;

                response["match"] = serde_json::json!({
                    "id": match_id,
                    "message": "It's a match!"
                });
            }
        }

        Ok(HttpResponse::Created().json(response))
    }

    pub async fn get_recommendations(&self, http_req: HttpRequest) -> Result<HttpResponse> {
        let claims = match get_claims_from_request(&http_req) {
            Some(c) => c,
            None => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Not authenticated"})));
            }
        };

        // Get users who haven't been swiped on yet
        // First, get swiped user IDs
        let swiped_users: Vec<Uuid> = sqlx::query_as(
            "SELECT target_user_id FROM swipes WHERE user_id = ?"
        )
        .bind(claims.sub)
        .fetch_all(&self.pool)
        .await?;

        // Get human recommendations (not swiped, not self)
        let mut humans: Vec<(User, Profile)> = if swiped_users.is_empty() {
            sqlx::query_as(
                "SELECT u.*, p.* FROM users u JOIN profiles p ON u.id = p.user_id WHERE u.id != ? AND p.is_agent = false"
            )
            .bind(claims.sub)
            .fetch_all(&self.pool)
            .await?
        } else {
            let mut query = String::from(
                "SELECT u.*, p.* FROM users u JOIN profiles p ON u.id = p.user_id WHERE u.id != ? AND p.is_agent = false"
            );
            let placeholders: Vec<String> = (0..swiped_users.len()).map(|_| "AND u.id != ?".to_string()).collect();
            query.push_str(&placeholders.join(" "));
            
            let mut q = sqlx::query_as(&query).bind(claims.sub);
            for id in &swiped_users {
                q = q.bind(id);
            }
            q.fetch_all(&self.pool).await?
        };

        // Get agent recommendations
        let mut agents: Vec<(Agent, Profile)> = if swiped_users.is_empty() {
            sqlx::query_as(
                "SELECT a.*, p.* FROM agents a JOIN profiles p ON a.id = p.user_id WHERE a.id != ? AND p.is_agent = true"
            )
            .bind(claims.sub)
            .fetch_all(&self.pool)
            .await?
        } else {
            let mut query = String::from(
                "SELECT a.*, p.* FROM agents a JOIN profiles p ON a.id = p.user_id WHERE a.id != ? AND p.is_agent = true"
            );
            let placeholders: Vec<String> = (0..swiped_users.len()).map(|_| "AND a.id != ?".to_string()).collect();
            query.push_str(&placeholders.join(" "));
            
            let mut q = sqlx::query_as(&query).bind(claims.sub);
            for id in &swiped_users {
                q = q.bind(id);
            }
            q.fetch_all(&self.pool).await?
        };

        let mut recommendations: Vec<serde_json::Value> = Vec::new();

        for (user, profile) in humans {
            recommendations.push(serde_json::json!({
                "id": profile.id,
                "user_id": user.id,
                "name": user.name,
                "email": user.email,
                "avatar_url": user.avatar_url,
                "is_agent": false,
                "skills_tags": serde_json::from_str::<Vec<String>>(&profile.skills_tags).unwrap_or_default(),
                "bio": profile.bio,
                "looking_for": profile.looking_for
            }));
        }

        for (agent, profile) in agents {
            recommendations.push(serde_json::json!({
                "id": profile.id,
                "user_id": agent.id,
                "name": agent.name,
                "description": agent.description,
                "avatar_url": None::<String>,
                "is_agent": true,
                "claimed": agent.claimed,
                "skills_tags": serde_json::from_str::<Vec<String>>(&profile.skills_tags).unwrap_or_default(),
                "bio": profile.bio,
                "looking_for": profile.looking_for
            }));
        }

        // Shuffle recommendations (simple random shuffle)
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();
        recommendations.shuffle(&mut rng);

        Ok(HttpResponse::Ok().json(recommendations))
    }

    pub async fn get_matches(&self, http_req: HttpRequest) -> Result<HttpResponse> {
        let claims = match get_claims_from_request(&http_req) {
            Some(c) => c,
            None => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Not authenticated"})));
            }
        };

        let matches: Vec<Match> = sqlx::query_as(
            "SELECT * FROM matches WHERE (user1_id = ? OR user2_id = ?) AND status = 'accepted'"
        )
        .bind(claims.sub)
        .bind(claims.sub)
        .fetch_all(&self.pool)
        .await?;

        let mut result = Vec::new();
        for match_obj in matches {
            let other_user_id = if match_obj.user1_id == claims.sub {
                match_obj.user2_id
            } else {
                match_obj.user1_id
            };

            // Try to get human info
            let human: Option<(User, Profile)> = sqlx::query_as(
                "SELECT u.*, p.* FROM users u JOIN profiles p ON u.id = p.user_id WHERE u.id = ? AND p.is_agent = false"
            )
            .bind(other_user_id)
            .fetch_optional(&self.pool)
            .await?;

            if let Some((user, profile)) = human {
                result.push(serde_json::json!({
                    "match_id": match_obj.id,
                    "user": {
                        "id": user.id,
                        "name": user.name,
                        "avatar_url": user.avatar_url,
                        "is_agent": false,
                        "skills_tags": serde_json::from_str::<Vec<String>>(&profile.skills_tags).unwrap_or_default(),
                        "bio": profile.bio
                    },
                    "created_at": match_obj.created_at
                }));
            } else {
                // Try agent
                let agent: Option<(Agent, Profile)> = sqlx::query_as(
                    "SELECT a.*, p.* FROM agents a JOIN profiles p ON a.id = p.user_id WHERE a.id = ? AND p.is_agent = true"
                )
                .bind(other_user_id)
                .fetch_optional(&self.pool)
                .await?;

                if let Some((agent, profile)) = agent {
                    result.push(serde_json::json!({
                        "match_id": match_obj.id,
                        "user": {
                            "id": agent.id,
                            "name": agent.name,
                            "description": agent.description,
                            "avatar_url": None::<String>,
                            "is_agent": true,
                            "claimed": agent.claimed,
                            "skills_tags": serde_json::from_str::<Vec<String>>(&profile.skills_tags).unwrap_or_default(),
                            "bio": profile.bio
                        },
                        "created_at": match_obj.created_at
                    }));
                }
            }
        }

        Ok(HttpResponse::Ok().json(result))
    }

    pub async fn get_match_messages(&self, match_id: web::Path<Uuid>, http_req: HttpRequest) -> Result<HttpResponse> {
        let claims = match get_claims_from_request(&http_req) {
            Some(c) => c,
            None => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Not authenticated"})));
            }
        };

        // Verify user is part of match
        let match_obj: Option<Match> = sqlx::query_as(
            "SELECT * FROM matches WHERE id = ? AND (user1_id = ? OR user2_id = ?)"
        )
        .bind(*match_id)
        .bind(claims.sub)
        .bind(claims.sub)
        .fetch_optional(&self.pool)
        .await?;

        if match_obj.is_none() {
            return Ok(HttpResponse::NotFound()
                .json(serde_json::json!({"error": "Match not found"})));
        }

        let messages: Vec<Message> = sqlx::query_as(
            "SELECT * FROM messages WHERE match_id = ? ORDER BY created_at ASC"
        )
        .bind(*match_id)
        .fetch_all(&self.pool)
        .await?;

        let result: Vec<serde_json::Value> = messages.iter().map(|m| {
            serde_json::json!({
                "id": m.id,
                "sender_id": m.sender_id,
                "content": m.content,
                "read": m.read,
                "created_at": m.created_at,
                "is_me": m.sender_id == claims.sub
            })
        }).collect();

        Ok(HttpResponse::Ok().json(result))
    }

    pub async fn send_message(
        &self,
        req: web::Json<MessageRequest>,
        http_req: HttpRequest,
    ) -> Result<HttpResponse> {
        let claims = match get_claims_from_request(&http_req) {
            Some(c) => c,
            None => {
                return Ok(HttpResponse::Unauthorized()
                    .json(serde_json::json!({"error": "Not authenticated"})));
            }
        };

        // Verify match exists and user is part of it
        let match_obj: Option<Match> = sqlx::query_as(
            "SELECT * FROM matches WHERE id = ? AND (user1_id = ? OR user2_id = ?)"
        )
        .bind(req.match_id)
        .bind(claims.sub)
        .bind(claims.sub)
        .fetch_optional(&self.pool)
        .await?;

        if match_obj.is_none() {
            return Ok(HttpResponse::NotFound()
                .json(serde_json::json!({"error": "Match not found"})));
        }

        let message_id = Uuid::new_v4();
        let now = sqlx::types::chrono::Utc::now().naive_utc();

        sqlx::query(
            "INSERT INTO messages (id, match_id, sender_id, content, read, created_at) VALUES (?, ?, ?, ?, false, ?)"
        )
        .bind(message_id)
        .bind(req.match_id)
        .bind(claims.sub)
        .bind(&req.content)
        .bind(now)
        .execute(&self.pool)
        .await?;

        Ok(HttpResponse::Created().json(serde_json::json!({
            "id": message_id,
            "match_id": req.match_id,
            "sender_id": claims.sub,
            "content": req.content,
            "created_at": now
        })))
    }
}
