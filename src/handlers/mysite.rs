use actix_web::{web, HttpResponse};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set};

use crate::db::entities::my_site::{self, CreateSite, UpdateSite};
use crate::db::entities::MySite;
use crate::models::response::ApiResponse;
use crate::models::torrent::{SearchRequest, SearchResult};

/// List all sites
pub async fn list_sites(
    db: web::Data<sea_orm::DatabaseConnection>,
) -> HttpResponse {
    let sites = MySite::find()
        .order_by_asc(my_site::Column::SortId)
        .all(db.get_ref())
        .await;

    match sites {
        Ok(sites) => HttpResponse::Ok().json(ApiResponse::success(sites)),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Get a single site by ID
pub async fn get_site(
    db: web::Data<sea_orm::DatabaseConnection>,
    path: web::Path<i32>,
) -> HttpResponse {
    let site_id = path.into_inner();
    
    let site = MySite::find_by_id(site_id)
        .one(db.get_ref())
        .await;

    match site {
        Ok(Some(site)) => HttpResponse::Ok().json(ApiResponse::success(site)),
        Ok(None) => HttpResponse::NotFound().json(ApiResponse::<()>::err(404, "Site not found")),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Create a new site
pub async fn create_site(
    db: web::Data<sea_orm::DatabaseConnection>,
    body: web::Json<CreateSite>,
) -> HttpResponse {
    // Check if site already exists
    let existing = MySite::find()
        .filter(my_site::Column::Site.eq(&body.site))
        .one(db.get_ref())
        .await;

    match existing {
        Ok(Some(_)) => HttpResponse::BadRequest().json(ApiResponse::<()>::err(400, "Site already exists")),
        Ok(None) => {
            let new_site = my_site::ActiveModel {
                site: Set(body.site.clone()),
                nickname: Set(body.nickname.clone()),
                sort_id: Set(body.sort_id.unwrap_or(1)),
                tags: Set(body.tags.as_ref().map(|t| serde_json::to_value(t).unwrap())),
                user_id: Set(body.user_id.clone()),
                username: Set(body.username.clone()),
                email: Set(body.email.clone()),
                passkey: Set(body.passkey.clone()),
                authkey: Set(body.authkey.clone()),
                cookie: Set(body.cookie.clone()),
                user_agent: Set(body.user_agent.clone()),
                rss: Set(body.rss.clone()),
                torrents: Set(body.torrents.clone()),
                available: Set(body.available.unwrap_or(true)),
                sign_in: Set(body.sign_in.unwrap_or(true)),
                get_info: Set(body.get_info.unwrap_or(true)),
                repeat_torrents: Set(body.repeat_torrents.unwrap_or(true)),
                brush_free: Set(body.brush_free.unwrap_or(true)),
                brush_rss: Set(body.brush_rss.unwrap_or(false)),
                package_file: Set(body.package_file.unwrap_or(true)),
                hr_discern: Set(body.hr_discern.unwrap_or(false)),
                search_torrents: Set(body.search_torrents.unwrap_or(true)),
                show_in_dash: Set(body.show_in_dash.unwrap_or(true)),
                proxy: Set(body.proxy.clone()),
                remove_torrent_rules: Set(body.remove_torrent_rules.clone()),
                mirror: Set(body.mirror.clone()),
                ..Default::default()
            };

            match new_site.insert(db.get_ref()).await {
                Ok(site) => HttpResponse::Created().json(ApiResponse::success(site)),
                Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
            }
        }
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Update a site
pub async fn update_site(
    db: web::Data<sea_orm::DatabaseConnection>,
    path: web::Path<i32>,
    body: web::Json<UpdateSite>,
) -> HttpResponse {
    let site_id = path.into_inner();
    
    let site = MySite::find_by_id(site_id)
        .one(db.get_ref())
        .await;

    match site {
        Ok(Some(site)) => {
            let mut site: my_site::ActiveModel = site.into();
            
            if let Some(nickname) = &body.nickname {
                site.nickname = Set(nickname.clone());
            }
            if let Some(sort_id) = body.sort_id {
                site.sort_id = Set(sort_id);
            }
            if let Some(tags) = &body.tags {
                site.tags = Set(Some(serde_json::to_value(tags).unwrap()));
            }
            if let Some(user_id) = &body.user_id {
                site.user_id = Set(Some(user_id.clone()));
            }
            if let Some(username) = &body.username {
                site.username = Set(Some(username.clone()));
            }
            if let Some(email) = &body.email {
                site.email = Set(Some(email.clone()));
            }
            if let Some(passkey) = &body.passkey {
                site.passkey = Set(Some(passkey.clone()));
            }
            if let Some(authkey) = &body.authkey {
                site.authkey = Set(Some(authkey.clone()));
            }
            if let Some(cookie) = &body.cookie {
                site.cookie = Set(Some(cookie.clone()));
            }
            if let Some(user_agent) = &body.user_agent {
                site.user_agent = Set(Some(user_agent.clone()));
            }
            if let Some(rss) = &body.rss {
                site.rss = Set(Some(rss.clone()));
            }
            if let Some(torrents) = &body.torrents {
                site.torrents = Set(Some(torrents.clone()));
            }
            if let Some(available) = body.available {
                site.available = Set(available);
            }
            if let Some(sign_in) = body.sign_in {
                site.sign_in = Set(sign_in);
            }
            if let Some(get_info) = body.get_info {
                site.get_info = Set(get_info);
            }
            if let Some(repeat_torrents) = body.repeat_torrents {
                site.repeat_torrents = Set(repeat_torrents);
            }
            if let Some(brush_free) = body.brush_free {
                site.brush_free = Set(brush_free);
            }
            if let Some(brush_rss) = body.brush_rss {
                site.brush_rss = Set(brush_rss);
            }
            if let Some(package_file) = body.package_file {
                site.package_file = Set(package_file);
            }
            if let Some(hr_discern) = body.hr_discern {
                site.hr_discern = Set(hr_discern);
            }
            if let Some(search_torrents) = body.search_torrents {
                site.search_torrents = Set(search_torrents);
            }
            if let Some(show_in_dash) = body.show_in_dash {
                site.show_in_dash = Set(show_in_dash);
            }
            if let Some(proxy) = &body.proxy {
                site.proxy = Set(Some(proxy.clone()));
            }
            if let Some(remove_torrent_rules) = &body.remove_torrent_rules {
                site.remove_torrent_rules = Set(Some(remove_torrent_rules.clone()));
            }
            if let Some(mirror) = &body.mirror {
                site.mirror = Set(Some(mirror.clone()));
            }

            match site.update(db.get_ref()).await {
                Ok(site) => HttpResponse::Ok().json(ApiResponse::success(site)),
                Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
            }
        }
        Ok(None) => HttpResponse::NotFound().json(ApiResponse::<()>::err(404, "Site not found")),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Delete a site
pub async fn delete_site(
    db: web::Data<sea_orm::DatabaseConnection>,
    path: web::Path<i32>,
) -> HttpResponse {
    let site_id = path.into_inner();
    
    let site = MySite::find_by_id(site_id)
        .one(db.get_ref())
        .await;

    match site {
        Ok(Some(site)) => {
            match site.delete(db.get_ref()).await {
                Ok(_) => HttpResponse::Ok().json(ApiResponse::ok("Site deleted")),
                Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
            }
        }
        Ok(None) => HttpResponse::NotFound().json(ApiResponse::<()>::err(404, "Site not found")),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Sign in to a site
pub async fn sign_in(
    db: web::Data<sea_orm::DatabaseConnection>,
    path: web::Path<i32>,
) -> HttpResponse {
    let site_id = path.into_inner();
    
    // TODO: Implement actual sign-in logic using site spider
    // This should call the appropriate site spider based on the site type
    
    HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
        "success": true,
        "message": "Sign-in task scheduled",
        "site_id": site_id
    })))
}

/// Get site info (user stats, etc.)
pub async fn get_site_info(
    db: web::Data<sea_orm::DatabaseConnection>,
    path: web::Path<i32>,
) -> HttpResponse {
    let site_id = path.into_inner();
    
    // TODO: Implement actual info fetching logic using site spider
    
    HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
        "success": true,
        "message": "Info fetch task scheduled",
        "site_id": site_id
    })))
}

/// Search torrents across sites
pub async fn search_torrents(
    db: web::Data<sea_orm::DatabaseConnection>,
    body: web::Json<SearchRequest>,
) -> HttpResponse {
    // TODO: Implement actual search logic using site spiders
    
    let result = SearchResult {
        torrents: vec![],
        total: 0,
    };
    
    HttpResponse::Ok().json(ApiResponse::success(result))
}

/// Sort sites (update sort order)
pub async fn sort_sites(
    db: web::Data<sea_orm::DatabaseConnection>,
    body: web::Json<Vec<SortItem>>,
) -> HttpResponse {
    for item in body.iter() {
        let site = MySite::find_by_id(item.site_id)
            .one(db.get_ref())
            .await;

        if let Ok(Some(site)) = site {
            let mut site: my_site::ActiveModel = site.into();
            site.sort_id = Set(item.sort_id);
            if let Err(e) = site.update(db.get_ref()).await {
                return HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string()));
            }
        }
    }
    
    HttpResponse::Ok().json(ApiResponse::ok("Sort order updated"))
}

#[derive(Debug, Deserialize)]
struct SortItem {
    site_id: i32,
    sort_id: i32,
}

use serde::Deserialize;
