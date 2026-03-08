use actix_web::{web, HttpResponse};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set};

use crate::db::entities::downloader::{self, CreateDownloader, UpdateDownloader};
use crate::db::entities::scheduled_task::{self, CreateScheduledTask};
use crate::db::entities::{Downloader, ScheduledTask};
use crate::models::response::ApiResponse;

/// List all downloaders
pub async fn list_downloaders(
    db: web::Data<sea_orm::DatabaseConnection>,
) -> HttpResponse {
    let downloaders = Downloader::find()
        .order_by_asc(downloader::Column::Id)
        .all(db.get_ref())
        .await;

    match downloaders {
        Ok(downloaders) => HttpResponse::Ok().json(ApiResponse::success(downloaders)),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Create a new downloader
pub async fn create_downloader(
    db: web::Data<sea_orm::DatabaseConnection>,
    body: web::Json<CreateDownloader>,
) -> HttpResponse {
    let new_downloader = downloader::ActiveModel {
        name: Set(body.name.clone()),
        downloader_type: Set(body.downloader_type.clone()),
        host: Set(body.host.clone()),
        port: Set(body.port),
        username: Set(body.username.clone()),
        password: Set(body.password.clone()),
        available: Set(body.available.unwrap_or(true)),
        ..Default::default()
    };

    match new_downloader.insert(db.get_ref()).await {
        Ok(downloader) => HttpResponse::Created().json(ApiResponse::success(downloader)),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Update a downloader
pub async fn update_downloader(
    db: web::Data<sea_orm::DatabaseConnection>,
    path: web::Path<i32>,
    body: web::Json<UpdateDownloader>,
) -> HttpResponse {
    let downloader_id = path.into_inner();
    
    let downloader = Downloader::find_by_id(downloader_id)
        .one(db.get_ref())
        .await;

    match downloader {
        Ok(Some(downloader)) => {
            let mut downloader: downloader::ActiveModel = downloader.into();
            
            if let Some(name) = &body.name {
                downloader.name = Set(name.clone());
            }
            if let Some(host) = &body.host {
                downloader.host = Set(host.clone());
            }
            if let Some(port) = body.port {
                downloader.port = Set(port);
            }
            if let Some(username) = &body.username {
                downloader.username = Set(Some(username.clone()));
            }
            if let Some(password) = &body.password {
                downloader.password = Set(Some(password.clone()));
            }
            if let Some(available) = body.available {
                downloader.available = Set(available);
            }

            match downloader.update(db.get_ref()).await {
                Ok(downloader) => HttpResponse::Ok().json(ApiResponse::success(downloader)),
                Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
            }
        }
        Ok(None) => HttpResponse::NotFound().json(ApiResponse::<()>::err(404, "Downloader not found")),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Delete a downloader
pub async fn delete_downloader(
    db: web::Data<sea_orm::DatabaseConnection>,
    path: web::Path<i32>,
) -> HttpResponse {
    let downloader_id = path.into_inner();
    
    let downloader = Downloader::find_by_id(downloader_id)
        .one(db.get_ref())
        .await;

    match downloader {
        Ok(Some(downloader)) => {
            match downloader.delete(db.get_ref()).await {
                Ok(_) => HttpResponse::Ok().json(ApiResponse::ok("Downloader deleted")),
                Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
            }
        }
        Ok(None) => HttpResponse::NotFound().json(ApiResponse::<()>::err(404, "Downloader not found")),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// List all scheduled tasks
pub async fn list_tasks(
    db: web::Data<sea_orm::DatabaseConnection>,
) -> HttpResponse {
    let tasks = ScheduledTask::find()
        .order_by_asc(scheduled_task::Column::Id)
        .all(db.get_ref())
        .await;

    match tasks {
        Ok(tasks) => HttpResponse::Ok().json(ApiResponse::success(tasks)),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Create a new scheduled task
pub async fn create_task(
    db: web::Data<sea_orm::DatabaseConnection>,
    body: web::Json<CreateScheduledTask>,
) -> HttpResponse {
    let new_task = scheduled_task::ActiveModel {
        name: Set(body.name.clone()),
        task_type: Set(body.task_type.clone()),
        cron_expr: Set(body.cron_expr.clone()),
        enabled: Set(body.enabled.unwrap_or(true)),
        site_id: Set(body.site_id),
        config: Set(body.config.clone()),
        ..Default::default()
    };

    match new_task.insert(db.get_ref()).await {
        Ok(task) => HttpResponse::Created().json(ApiResponse::success(task)),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}

/// Delete a scheduled task
pub async fn delete_task(
    db: web::Data<sea_orm::DatabaseConnection>,
    path: web::Path<i32>,
) -> HttpResponse {
    let task_id = path.into_inner();
    
    let task = ScheduledTask::find_by_id(task_id)
        .one(db.get_ref())
        .await;

    match task {
        Ok(Some(task)) => {
            match task.delete(db.get_ref()).await {
                Ok(_) => HttpResponse::Ok().json(ApiResponse::ok("Task deleted")),
                Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
            }
        }
        Ok(None) => HttpResponse::NotFound().json(ApiResponse::<()>::err(404, "Task not found")),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::err(500, &e.to_string())),
    }
}
