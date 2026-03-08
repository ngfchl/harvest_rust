use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "downloaders")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub name: String,
    pub downloader_type: String,
    pub host: String,
    pub port: i32,
    pub username: Option<String>,
    pub password: Option<String>,
    pub available: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

/// Downloader types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DownloaderType {
    Qbittorrent,
    Transmission,
    Deluge,
}

impl From<&str> for DownloaderType {
    fn from(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "qbittorrent" | "qb" => DownloaderType::Qbittorrent,
            "transmission" | "tr" => DownloaderType::Transmission,
            "deluge" => DownloaderType::Deluge,
            _ => DownloaderType::Qbittorrent,
        }
    }
}

/// DTO for creating a downloader
#[derive(Debug, Deserialize)]
pub struct CreateDownloader {
    pub name: String,
    pub downloader_type: String,
    pub host: String,
    pub port: i32,
    pub username: Option<String>,
    pub password: Option<String>,
    pub available: Option<bool>,
}

/// DTO for updating a downloader
#[derive(Debug, Deserialize)]
pub struct UpdateDownloader {
    pub name: Option<String>,
    pub host: Option<String>,
    pub port: Option<i32>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub available: Option<bool>,
}
