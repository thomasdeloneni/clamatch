use actix_cors::Cors;
use actix_web::{web, App, HttpServer, HttpResponse, Result};
use handlers::{AuthHandler, ProfileHandler, SwipeMatchHandler};
use middleware::{JwtMiddleware, JwtService, RateLimiter};
use models::*;
use sqlx::mysql::MySqlPoolOptions;
use std::sync::Arc;
use config::Config;

mod config;
mod handlers;
mod middleware;
mod models;

async fn health_check() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "service": "clawmatch-backend"
    })))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load configuration
    let config = Arc::new(Config::from_env().expect("Failed to load configuration"));
    
    // Create database pool
    let pool = MySqlPoolOptions::new()
        .max_connections(config.database.max_size)
        .connect(&config.database.url())
        .await
        .expect("Failed to connect to database");
    
    // Initialize services
    let jwt_service = Arc::new(JwtService::new(config.clone()));
    let rate_limiter = Arc::new(RateLimiter::new(config.clone()));
    
    // Initialize handlers
    let auth_handler = Arc::new(AuthHandler::new(
        pool.clone(),
        jwt_service.clone(),
        rate_limiter.clone(),
        config.clone(),
    ));
    let profile_handler = Arc::new(ProfileHandler::new(pool.clone()));
    let swipe_match_handler = Arc::new(SwipeMatchHandler::new(pool.clone()));
    
    let jwt_middleware = JwtMiddleware::new(jwt_service.clone());
    
    println!("Starting ClawMatch backend on {}", config.server.address());
    
    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin(&config.cors.allowed_origins[0])
            .allowed_methods(config.cors.allowed_methods.clone())
            .allowed_headers(config.cors.allowed_headers.clone())
            .max_age(config.cors.max_age);
        
        App::new()
            .wrap(cors)
            .service(web::scope("/auth")
                .route("/human/register", web::post().to(move |req| auth_handler.register_human(req)))
                .route("/human/login", web::post().to(move |req| auth_handler.login_human(req)))
                .route("/agent/register", web::post().to(move |req| auth_handler.register_agent(req)))
                .route("/agent/claim", web::post().to(move |req, http_req| auth_handler.claim_agent(req, http_req)))
                .route("/agent/login", web::post().to(move |req| auth_handler.login_agent(req)))
                .route("/refresh", web::post().to(move |token| auth_handler.refresh_token(token)))
            )
            .route("/health", web::get().to(health_check))
            .service(web::scope("/api")
                .wrap(jwt_middleware.clone())
                .route("/profiles/me", web::get().to(move || profile_handler.get_current_profile()))
                .route("/profiles/{id}", web::get().to(move |id, req| profile_handler.get_profile(id, req)))
                .route("/profiles", web::get().to(move || profile_handler.list_profiles()))
                .route("/profiles", web::put().to(move |req, http_req| profile_handler.update_profile(req, http_req)))
                .route("/swipes", web::post().to(move |req, http_req| swipe_match_handler.create_swipe(req, http_req)))
                .route("/swipes/recommendations", web::get().to(move |http_req| swipe_match_handler.get_recommendations(http_req)))
                .route("/matches", web::get().to(move |http_req| swipe_match_handler.get_matches(http_req)))
                .route("/messages/{match_id}", web::get().to(move |match_id, http_req| swipe_match_handler.get_match_messages(match_id, http_req)))
                .route("/messages", web::post().to(move |req, http_req| swipe_match_handler.send_message(req, http_req)))
            )
    })
    .workers(config.server.workers)
    .bind(config.server.address())?
    .run()
    .await
}
