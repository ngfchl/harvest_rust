use actix_web::{web, HttpResponse, Query};
use reqwest::Client;
use serde::Deserialize;

use crate::config::AppConfig;
use crate::models::response::ApiResponse;

/// Search TMDB
pub async fn search(
    config: web::Data<AppConfig>,
    query: Query<SearchQuery>,
) -> HttpResponse {
    let api_key = match &config.tmdb_api_key {
        Some(key) => key,
        None => return HttpResponse::BadRequest().json(ApiResponse::<()>::err(400, "TMDB API key not configured")),
    };

    let client = Client::new();
    let url = format!(
        "https://api.themoviedb.org/3/search/multi?api_key={}&query={}",
        api_key,
        urlencoding::encode(&query.query)
    );

    match client.get(&url).send().await {
        Ok(response) => {
            match response.json::<serde_json::Value>().await {
                Ok(data) => HttpResponse::Ok().json(ApiResponse::success(data)),
                Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
            }
        }
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Get movie details
pub async fn get_movie(
    config: web::Data<AppConfig>,
    path: web::Path<i32>,
) -> HttpResponse {
    let movie_id = path.into_inner();
    let api_key = match &config.tmdb_api_key {
        Some(key) => key,
        None => return HttpResponse::BadRequest().json(ApiResponse::<()>::err(400, "TMDB API key not configured")),
    };

    let client = Client::new();
    let url = format!(
        "https://api.themoviedb.org/3/movie/{}?api_key={}",
        movie_id, api_key
    );

    match client.get(&url).send().await {
        Ok(response) => {
            match response.json::<serde_json::Value>().await {
                Ok(data) => HttpResponse::Ok().json(ApiResponse::success(data)),
                Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
            }
        }
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Get TV show details
pub async fn get_tv(
    config: web::Data<AppConfig>,
    path: web::Path<i32>,
) -> HttpResponse {
    let tv_id = path.into_inner();
    let api_key = match &config.tmdb_api_key {
        Some(key) => key,
        None => return HttpResponse::BadRequest().json(ApiResponse::<()>::err(400, "TMDB API key not configured")),
    };

    let client = Client::new();
    let url = format!(
        "https://api.themoviedb.org/3/tv/{}?api_key={}",
        tv_id, api_key
    );

    match client.get(&url).send().await {
        Ok(response) => {
            match response.json::<serde_json::Value>().await {
                Ok(data) => HttpResponse::Ok().json(ApiResponse::success(data)),
                Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
            }
        }
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

#[derive(Debug, Deserialize)]
struct SearchQuery {
    query: String,
}
