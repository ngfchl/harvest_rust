use actix_web::{dev::Payload, Error, FromRequest, HttpMessage, HttpRequest};
use futures::future::{ready, Ready};
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use std::future::Future;
use std::pin::Pin;

use crate::config::AppConfig;
use crate::db::entities::user::Claims;

/// Authentication middleware
pub struct AuthMiddleware;

impl<S> actix_web::dev::Transform<S, actix_web::dev::ServiceRequest> for AuthMiddleware
where
    S: actix_web::dev::Service<
        actix_web::dev::ServiceRequest,
        Response = actix_web::dev::ServiceResponse,
        Error = actix_web::Error,
    >,
    S::Future: 'static,
{
    type Response = actix_web::dev::ServiceResponse;
    type Error = actix_web::Error;
    type InitError = ();
    type Transform = AuthMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AuthMiddlewareService { service }))
    }
}

pub struct AuthMiddlewareService<S> {
    service: S,
}

impl<S> actix_web::dev::Service<actix_web::dev::ServiceRequest> for AuthMiddlewareService<S>
where
    S: actix_web::dev::Service<
        actix_web::dev::ServiceRequest,
        Response = actix_web::dev::ServiceResponse,
        Error = actix_web::Error,
    >,
    S::Future: 'static,
{
    type Response = actix_web::dev::ServiceResponse;
    type Error = actix_web::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>>>>;

    fn poll_ready(
        &self,
        ctx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, mut req: actix_web::dev::ServiceRequest) -> Self::Future {
        // Get token from Authorization header
        let auth_header = req.headers().get("Authorization");
        
        if let Some(auth_header) = auth_header {
            if let Ok(auth_str) = auth_header.to_str() {
                if auth_str.starts_with("Bearer ") {
                    let token = &auth_str[7..];
                    
                    // Get config from app data
                    if let Some(config) = req.app_data::<actix_web::web::Data<AppConfig>>() {
                        // Validate token
                        match decode::<Claims>(
                            token,
                            &DecodingKey::from_secret(config.secret_key.as_bytes()),
                            &Validation::new(Algorithm::HS256),
                        ) {
                            Ok(token_data) => {
                                // Add claims to request extensions
                                req.extensions_mut().insert(token_data.claims);
                                let fut = self.service.call(req);
                                return Box::pin(async move {
                                    fut.await
                                });
                            }
                            Err(e) => {
                                return Box::pin(async move {
                                    Ok(req.into_response(
                                        actix_web::HttpResponse::Unauthorized()
                                            .json(serde_json::json!({
                                                "code": 401,
                                                "msg": format!("Invalid token: {}", e)
                                            }))
                                    ))
                                });
                            }
                        }
                    }
                }
            }
        }

        // Check for Monkey token (browser extension)
        if let Some(auth_header) = auth_header {
            if let Ok(auth_str) = auth_header.to_str() {
                if auth_str.starts_with("Monkey.") {
                    let token = &auth_str[7..];
                    // TODO: Validate monkey token from database
                    // For now, just pass through
                    let fut = self.service.call(req);
                    return Box::pin(async move {
                        fut.await
                    });
                }
            }
        }

        Box::pin(async move {
            Ok(req.into_response(
                actix_web::HttpResponse::Unauthorized()
                    .json(serde_json::json!({
                        "code": 401,
                        "msg": "Missing or invalid Authorization header"
                    }))
            ))
        })
    }
}
