use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "my_sites")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub site: String,
    pub nickname: String,
    pub sort_id: i32,
    pub tags: Option<Json>,
    pub user_id: Option<String>,
    pub username: Option<String>,
    pub email: Option<String>,
    pub passkey: Option<String>,
    pub authkey: Option<String>,
    pub cookie: Option<String>,
    pub user_agent: Option<String>,
    pub rss: Option<String>,
    pub torrents: Option<String>,
    pub available: bool,
    pub sign_in: bool,
    pub get_info: bool,
    pub repeat_torrents: bool,
    pub brush_free: bool,
    pub brush_rss: bool,
    pub package_file: bool,
    pub hr_discern: bool,
    pub search_torrents: bool,
    pub show_in_dash: bool,
    pub proxy: Option<String>,
    pub remove_torrent_rules: Option<Json>,
    pub mirror: Option<String>,
    pub time_join: DateTime<Utc>,
    pub latest_active: Option<DateTime<Utc>>,
    pub mail: i32,
    pub notice: i32,
    pub sign_info: Option<Json>,
    pub status: Option<Json>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// Check if site has signed in today
    pub fn has_today_sign(&self) -> bool {
        if let Some(sign_info) = &self.sign_info {
            let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
            if let Some(obj) = sign_info.as_object() {
                return obj.contains_key(&today);
            }
        }
        false
    }

    /// Check if site has status for today
    pub fn has_today_state(&self) -> bool {
        if let Some(status) = &self.status {
            let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
            if let Some(obj) = status.as_object() {
                return obj.contains_key(&today);
            }
        }
        false
    }

    /// Get latest status
    pub fn latest_state(&self) -> Option<&serde_json::Value> {
        self.status.as_ref()?.as_object()?.iter().last().map(|(_, v)| v)
    }
}

/// DTO for creating a new site
#[derive(Debug, Deserialize)]
pub struct CreateSite {
    pub site: String,
    pub nickname: String,
    pub sort_id: Option<i32>,
    pub tags: Option<Vec<String>>,
    pub user_id: Option<String>,
    pub username: Option<String>,
    pub email: Option<String>,
    pub passkey: Option<String>,
    pub authkey: Option<String>,
    pub cookie: Option<String>,
    pub user_agent: Option<String>,
    pub rss: Option<String>,
    pub torrents: Option<String>,
    pub available: Option<bool>,
    pub sign_in: Option<bool>,
    pub get_info: Option<bool>,
    pub repeat_torrents: Option<bool>,
    pub brush_free: Option<bool>,
    pub brush_rss: Option<bool>,
    pub package_file: Option<bool>,
    pub hr_discern: Option<bool>,
    pub search_torrents: Option<bool>,
    pub show_in_dash: Option<bool>,
    pub proxy: Option<String>,
    pub remove_torrent_rules: Option<Json>,
    pub mirror: Option<String>,
}

/// DTO for updating a site
#[derive(Debug, Deserialize)]
pub struct UpdateSite {
    pub nickname: Option<String>,
    pub sort_id: Option<i32>,
    pub tags: Option<Vec<String>>,
    pub user_id: Option<String>,
    pub username: Option<String>,
    pub email: Option<String>,
    pub passkey: Option<String>,
    pub authkey: Option<String>,
    pub cookie: Option<String>,
    pub user_agent: Option<String>,
    pub rss: Option<String>,
    pub torrents: Option<String>,
    pub available: Option<bool>,
    pub sign_in: Option<bool>,
    pub get_info: Option<bool>,
    pub repeat_torrents: Option<bool>,
    pub brush_free: Option<bool>,
    pub brush_rss: Option<bool>,
    pub package_file: Option<bool>,
    pub hr_discern: Option<bool>,
    pub search_torrents: Option<bool>,
    pub show_in_dash: Option<bool>,
    pub proxy: Option<String>,
    pub remove_torrent_rules: Option<Json>,
    pub mirror: Option<String>,
}
