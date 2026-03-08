use actix_web::{web, HttpResponse};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{Duration, Utc};
use jsonwebtoken::{encode, EncodingKey, Header};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};

use crate::config::AppConfig;
use crate::db::entities::user::{self, Claims, LoginRequest, RegisterRequest};
use crate::db::entities::User;
use crate::models::response::ApiResponse;

/// User login
pub async fn login(
    db: web::Data<sea_orm::DatabaseConnection>,
    config: web::Data<AppConfig>,
    body: web::Json<LoginRequest>,
) -> HttpResponse {
    let user = User::find()
        .filter(user::Column::Username.eq(&body.username))
        .one(db.get_ref())
        .await;

    match user {
        Ok(Some(user)) => {
            if verify(&body.password, &user.password_hash).unwrap_or(false) {
                let now = Utc::now();
                let exp = now + Duration::seconds(config.jwt_expiration);
                
                let claims = Claims {
                    sub: user.id,
                    username: user.username,
                    exp: exp.timestamp(),
                    iat: now.timestamp(),
                };

                let token = encode(
                    &Header::default(),
                    &claims,
                    &EncodingKey::from_secret(config.secret_key.as_bytes()),
                );

                match token {
                    Ok(token) => HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
                        "token": token,
                        "expires_at": exp.to_rfc3339(),
                        "user": {
                            "id": user.id,
                            "username": user.username,
                            "email": user.email,
                        }
                    }))),
                    Err(_) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, "Failed to generate token")),
                }
            } else {
                HttpResponse::Unauthorized().json(ApiResponse::<()>::err(401, "Invalid credentials"))
            }
        }
        Ok(None) => HttpResponse::Unauthorized().json(ApiResponse::<()>::err(401, "User not found")),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// User registration
pub async fn register(
    db: web::Data<sea_orm::DatabaseConnection>,
    body: web::Json<RegisterRequest>,
) -> HttpResponse {
    // Check if username exists
    let existing = User::find()
        .filter(user::Column::Username.eq(&body.username))
        .one(db.get_ref())
        .await;

    match existing {
        Ok(Some(_)) => HttpResponse::BadRequest().json(ApiResponse::<()>::err(400, "Username already exists")),
        Ok(None) => {
            // Hash password
            let password_hash = match hash(&body.password, DEFAULT_COST) {
                Ok(h) => h,
                Err(_) => return HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, "Failed to hash password")),
            };

            // Create user
            let new_user = user::ActiveModel {
                username: Set(body.username.clone()),
                email: Set(body.email.clone()),
                password_hash: Set(password_hash),
                ..Default::default()
            };

            match new_user.insert(db.get_ref()).await {
                Ok(user) => HttpResponse::Created().json(ApiResponse::success(serde_json::json!({
                    "id": user.id,
                    "username": user.username,
                    "email": user.email,
                }))),
                Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
            }
        }
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Refresh token
pub async fn refresh_token(
    config: web::Data<AppConfig>,
    claims: web::ReqData<Claims>,
) -> HttpResponse {
    let now = Utc::now();
    let exp = now + Duration::seconds(config.jwt_expiration);
    
    let new_claims = Claims {
        sub: claims.sub,
        username: claims.username.clone(),
        exp: exp.timestamp(),
        iat: now.timestamp(),
    };

    let token = encode(
        &Header::default(),
        &new_claims,
        &EncodingKey::from_secret(config.secret_key.as_bytes()),
    );

    match token {
        Ok(token) => HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
            "token": token,
            "expires_at": exp.to_rfc3339(),
        }))),
        Err(_) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, "Failed to generate token")),
    }
}
